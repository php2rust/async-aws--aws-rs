//! Rust port of `async-aws/core`: the configuration, credentials,
//! request signing, response and result types that every `AsyncAws`
//! service client uses, and the STS client the credential providers
//! need.
//!
//! Upstream: none

pub mod abstract_api;
pub mod aws_error;
pub mod configuration;
pub mod credentials;
pub mod env_var;
pub mod exception;
pub mod http_client;
pub mod ini;
pub mod input;
pub mod json;
pub mod pagination;
pub mod payload;
pub mod php;
pub mod request;
pub mod request_context;
pub mod response;
pub mod result;
pub mod signer;
pub mod stream;
pub mod sts;
pub mod test;
pub mod waiter;
pub mod xml;

use std::sync;

use psr_log::LoggerInterface;
use symfony_http_client::contracts::HttpClientInterface;
use symfony_http_client::http_client::HttpClient;
use symfony_http_client::retryable_http_client::RetryableHttpClient;
use symfony_http_client::shared::DynClient;

use crate::aws_error::AwsErrorFactoryInterface;
pub use crate::configuration::Configuration;
pub use crate::exception::{Error, Result};
use crate::http_client::{AwsRetryStrategy, DEFAULT_RETRY_STATUS_CODES};

/// A shared, reference-counted value: PHP passes objects by handle.
#[expect(
    clippy::disallowed_types,
    reason = "the one place where the crate names Arc"
)]
pub type Shared<T> = sync::Arc<T>;

/// The HTTP client that clients, responses and providers share.
pub type SharedHttpClient = Shared<dyn HttpClientInterface>;

/// The logger that clients, responses and providers share.
pub type SharedLogger = Shared<dyn LoggerInterface>;

/// Wraps a logger in a [`SharedLogger`].
pub fn shared_logger(logger: impl LoggerInterface + 'static) -> SharedLogger {
    Shared::new(logger)
}

/// `HttpClient::create()`.
///
/// # Errors
///
/// What the HTTP client's constructor throws.
pub fn default_http_client() -> Result<SharedHttpClient> {
    let client = HttpClient::create(php_value::PhpArray::new(), 6, 50).map_err(Error::network)?;
    Ok(Shared::new(client))
}

/// The client `AbstractApi` builds when it gets none: `HttpClient::create()`
/// in a `RetryableHttpClient` with an `AwsRetryStrategy` and 3 retries.
///
/// # Errors
///
/// What the HTTP client's constructor throws.
pub fn retrying_http_client(
    logger: &SharedLogger,
    aws_error_factory: &Shared<dyn AwsErrorFactoryInterface>,
) -> Result<SharedHttpClient> {
    let strategy = AwsRetryStrategy::new(
        &DEFAULT_RETRY_STATUS_CODES,
        1000,
        2.0,
        0,
        0.1,
        Some(aws_error_factory.clone()),
    )
    .map_err(Error::network)?;
    let client = RetryableHttpClient::new(
        DynClient(default_http_client()?),
        Some(Shared::new(strategy)),
        3,
        Some(logger.clone()),
    );
    Ok(Shared::new(client))
}
