//! `AwsRetryStrategy`: Symfony's generic retry strategy, with the AWS
//! status codes and the throttling error codes of a 400 or 403.
//!
//! Upstream: async-aws/core src/HttpClient/AwsRetryStrategy.php src/HttpClient/AwsHttpClientFactory.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_http_client::Exception as HttpClientException;
use symfony_http_client::response::AsyncContext;
use symfony_http_client::retry::generic_retry_strategy::GenericRetryStrategy;
use symfony_http_client::retry::retry_strategy_interface::RetryStrategyInterface;
use symfony_http_client::retryable_http_client::RetryableHttpClient;
use symfony_http_client::shared::DynClient;

use crate::aws_error::{AwsErrorFactoryInterface, ChainAwsErrorFactory};
use crate::exception::{Error, Result};
use crate::{Shared, SharedHttpClient, SharedLogger};

/// `AwsRetryStrategy::DEFAULT_RETRY_STATUS_CODES`.
pub const DEFAULT_RETRY_STATUS_CODES: [i64; 10] = [0, 423, 425, 429, 500, 502, 503, 504, 507, 510];

/// The AWS error codes that mean "retry later".
const THROTTLING_CODES: [&str; 16] = [
    "RequestLimitExceeded",
    "Throttling",
    "ThrottlingException",
    "ThrottledException",
    "LimitExceededException",
    "PriorRequestNotComplete",
    "ProvisionedThroughputExceededException",
    "RequestThrottled",
    "SlowDown",
    "BandwidthLimitExceeded",
    "RequestThrottledException",
    "RetryableThrottlingException",
    "TooManyRequestsException",
    "IDPCommunicationError",
    "EC2ThrottledException",
    "TransactionInProgressException",
];

/// `AwsRetryStrategy`.
pub struct AwsRetryStrategy {
    generic: GenericRetryStrategy,
    aws_error_factory: Shared<dyn AwsErrorFactoryInterface>,
}

impl AwsRetryStrategy {
    /// `new AwsRetryStrategy($statusCodes, $delayMs, $multiplier,
    /// $maxDelayMs, $jitter, $awsErrorFactory)`.
    pub fn new(
        status_codes: &[i64],
        delay_ms: i64,
        multiplier: f64,
        max_delay_ms: i64,
        jitter: f64,
        aws_error_factory: Option<Shared<dyn AwsErrorFactoryInterface>>,
    ) -> symfony_http_client::Result<Self> {
        let codes = PhpArray::list(status_codes.iter().map(|code| Value::Int(*code)));
        Ok(Self {
            generic: GenericRetryStrategy::new(codes, delay_ms, multiplier, max_delay_ms, jitter)?,
            aws_error_factory: aws_error_factory
                .unwrap_or_else(|| Shared::new(ChainAwsErrorFactory::default())),
        })
    }
}

impl RetryStrategyInterface for AwsRetryStrategy {
    fn should_retry(
        &self,
        context: &AsyncContext,
        response_content: Option<&[u8]>,
        exception: Option<&HttpClientException>,
    ) -> symfony_http_client::Result<Option<bool>> {
        if self
            .generic
            .should_retry(context, response_content, exception)?
            == Some(true)
        {
            return Ok(Some(true));
        }
        if !matches!(context.get_status_code(), 400 | 403) {
            return Ok(Some(false));
        }
        let Some(body) = response_content else {
            return Ok(None);
        };
        let Ok(error) = self
            .aws_error_factory
            .create_from_content(body, &context.get_headers())
        else {
            return Ok(Some(false));
        };
        Ok(Some(
            error
                .get_code()
                .is_some_and(|code| THROTTLING_CODES.contains(&code)),
        ))
    }

    fn get_delay(
        &self,
        context: &AsyncContext,
        response_content: Option<&[u8]>,
        exception: Option<&HttpClientException>,
    ) -> symfony_http_client::Result<i64> {
        self.generic.get_delay(context, response_content, exception)
    }

    fn class(&self) -> &'static str {
        "AsyncAws\\Core\\HttpClient\\AwsRetryStrategy"
    }
}

/// `AwsHttpClientFactory::createRetryableClient($httpClient, $logger)`: a
/// client that sends a request again after the errors of
/// [`AwsRetryStrategy`], 3 times at most.
///
/// # Errors
///
/// What the constructor of the HTTP client throws.
pub fn create_retryable_client(
    http_client: Option<SharedHttpClient>,
    logger: Option<SharedLogger>,
) -> Result<SharedHttpClient> {
    retryable_client(http_client, logger, None)
}

pub(crate) fn retryable_client(
    http_client: Option<SharedHttpClient>,
    logger: Option<SharedLogger>,
    aws_error_factory: Option<Shared<dyn AwsErrorFactoryInterface>>,
) -> Result<SharedHttpClient> {
    let http_client = match http_client {
        Some(client) => client,
        None => crate::default_http_client()?,
    };
    let strategy = AwsRetryStrategy::new(
        &DEFAULT_RETRY_STATUS_CODES,
        1000,
        2.0,
        0,
        0.1,
        aws_error_factory,
    )
    .map_err(Error::network)?;
    let client = RetryableHttpClient::new(
        DynClient(http_client),
        Some(Shared::new(strategy)),
        3,
        logger,
    );
    Ok(Shared::new(client))
}
