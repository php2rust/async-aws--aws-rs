//! `SnsClient`: the Amazon SNS `Publish` operation Symfony's Amazon SNS
//! notifier uses.
//!
//! Upstream: async-aws/sns src/SnsClient.php

use php2rs_async_aws_core::abstract_api::{AbstractApi, ApiDefinition, EndpointMetadata};
use php2rs_async_aws_core::aws_client_factory::ServiceClient;
use php2rs_async_aws_core::aws_error::{AwsErrorFactoryInterface, XmlAwsErrorFactory};
use php2rs_async_aws_core::configuration::{Configuration, DEFAULT_REGION};
use php2rs_async_aws_core::credentials::CredentialProvider;
use php2rs_async_aws_core::exception::{HttpExceptionClass, Result};
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::request_context::RequestContext;
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::{LazyResult, MockableResult as _, ResultBase};
use php2rs_async_aws_core::{Shared, SharedHttpClient, SharedLogger};

use crate::exception::{
    AUTHORIZATION_ERROR, BATCH_ENTRY_IDS_NOT_DISTINCT, BATCH_REQUEST_TOO_LONG, CONCURRENT_ACCESS,
    EMPTY_BATCH_REQUEST, ENDPOINT_DISABLED, FILTER_POLICY_LIMIT_EXCEEDED, INTERNAL_ERROR,
    INVALID_BATCH_ENTRY_ID, INVALID_PARAMETER, INVALID_PARAMETER_VALUE, INVALID_SECURITY,
    INVALID_STATE, KMS_ACCESS_DENIED, KMS_DISABLED, KMS_INVALID_STATE, KMS_NOT_FOUND,
    KMS_OPT_IN_REQUIRED, KMS_THROTTLING, NOT_FOUND, PLATFORM_APPLICATION_DISABLED,
    REPLAY_LIMIT_EXCEEDED, STALE_TAG, SUBSCRIPTION_LIMIT_EXCEEDED, TAG_LIMIT_EXCEEDED, TAG_POLICY,
    TOO_MANY_ENTRIES_IN_BATCH_REQUEST, TOPIC_LIMIT_EXCEEDED, VALIDATION,
};
use crate::input::{
    CreatePlatformEndpointInput, CreateTopicInput, DeleteEndpointInput, DeleteTopicInput,
    ListSubscriptionsByTopicInput, ListTopicsInput, PublishBatchInput, PublishInput,
    SubscribeInput, UnsubscribeInput,
};
use crate::result::{
    CreateEndpointResponse, CreateTopicResponse, ListSubscriptionsByTopicResponse,
    ListTopicsResponse, PublishBatchResponse, PublishResponse, SubscribeResponse,
};

/// An operation's exception mapping: AWS error code => class.
type Mapping = Vec<(&'static str, HttpExceptionClass)>;

/// The SNS endpoints and error format (`getEndpointMetadata()`,
/// `getAwsErrorFactory()`).
#[derive(Debug, Clone, Copy, Default)]
pub struct SnsDefinition;

impl ApiDefinition for SnsDefinition {
    fn class(&self) -> &'static str {
        "AsyncAws\\Sns\\SnsClient"
    }

    fn service_code(&self) -> &'static str {
        "sns"
    }

    fn get_aws_error_factory(&self) -> Shared<dyn AwsErrorFactoryInterface> {
        Shared::new(XmlAwsErrorFactory)
    }

    fn get_endpoint_metadata(&self, region: Option<&str>) -> Result<EndpointMetadata> {
        let region = region.unwrap_or(DEFAULT_REGION);
        let (endpoint, sign_region) = match region {
            "cn-north-1" | "cn-northwest-1" => {
                (format!("https://sns.{region}.amazonaws.com.cn"), region)
            }
            "eusc-de-east-1" => ("https://sns.eusc-de-east-1.amazonaws.eu".to_owned(), region),
            "fips-ca-west-1" => (
                "https://sns-fips.ca-west-1.amazonaws.com".to_owned(),
                "ca-west-1",
            ),
            "fips-us-east-1" => (
                "https://sns-fips.us-east-1.amazonaws.com".to_owned(),
                "us-east-1",
            ),
            "fips-us-east-2" => (
                "https://sns-fips.us-east-2.amazonaws.com".to_owned(),
                "us-east-2",
            ),
            "fips-us-west-1" => (
                "https://sns-fips.us-west-1.amazonaws.com".to_owned(),
                "us-west-1",
            ),
            "fips-us-west-2" => (
                "https://sns-fips.us-west-2.amazonaws.com".to_owned(),
                "us-west-2",
            ),
            "fips-us-gov-east-1" => (
                "https://sns.us-gov-east-1.amazonaws.com".to_owned(),
                "us-gov-east-1",
            ),
            "fips-us-gov-west-1" => (
                "https://sns.us-gov-west-1.amazonaws.com".to_owned(),
                "us-gov-west-1",
            ),
            "eu-isoe-west-1" => (
                "https://sns.eu-isoe-west-1.cloud.adc-e.uk".to_owned(),
                region,
            ),
            "us-iso-east-1" | "us-iso-west-1" => {
                (format!("https://sns.{region}.c2s.ic.gov"), region)
            }
            "us-isob-east-1" | "us-isob-west-1" => {
                (format!("https://sns.{region}.sc2s.sgov.gov"), region)
            }
            "us-isof-east-1" | "us-isof-south-1" => {
                (format!("https://sns.{region}.csp.hci.ic.gov"), region)
            }
            _ => (format!("https://sns.{region}.amazonaws.com"), region),
        };
        Ok(EndpointMetadata {
            endpoint,
            sign_region: sign_region.to_owned(),
            sign_service: "sns".to_owned(),
            sign_versions: vec!["v4".to_owned()],
        })
    }
}

/// `SnsClient`. Clones share the client, as PHP passes it by handle.
#[derive(Clone)]
pub struct SnsClient {
    api: Shared<AbstractApi>,
}

impl ServiceClient for SnsClient {
    fn create(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        Self::new(configuration, credential_provider, http_client, logger)
    }
}

impl SnsClient {
    /// `new SnsClient($configuration, $credentialProvider, $httpClient,
    /// $logger)`.
    ///
    /// # Errors
    ///
    /// What `AbstractApi`'s constructor throws.
    pub fn new(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        Ok(Self {
            api: Shared::new(AbstractApi::new(
                configuration,
                credential_provider,
                http_client,
                logger,
                Box::new(SnsDefinition),
            )?),
        })
    }

    /// The `AbstractApi` part.
    #[must_use]
    pub fn api(&self) -> &AbstractApi {
        &self.api
    }

    /// `getConfiguration()`.
    #[must_use]
    pub fn get_configuration(&self) -> &Configuration {
        self.api.get_configuration()
    }

    fn send(&self, input: &dyn Input, operation: &str, mapping: Mapping) -> Result<Response> {
        self.api.get_response(
            input.request()?,
            Some(RequestContext {
                operation: Some(operation.to_owned()),
                region: input.get_region().map(str::to_owned),
                exception_mapping: mapping,
                ..RequestContext::default()
            }),
        )
    }

    /// `publish($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn publish(&self, input: &PublishInput) -> Result<PublishResponse> {
        let response = self.send(
            input,
            "Publish",
            vec![
                ("AuthorizationError", AUTHORIZATION_ERROR),
                ("EndpointDisabled", ENDPOINT_DISABLED),
                ("InternalError", INTERNAL_ERROR),
                ("InvalidParameter", INVALID_PARAMETER),
                ("ParameterValueInvalid", INVALID_PARAMETER_VALUE),
                ("InvalidSecurity", INVALID_SECURITY),
                ("KMSAccessDenied", KMS_ACCESS_DENIED),
                ("KMSDisabled", KMS_DISABLED),
                ("KMSInvalidState", KMS_INVALID_STATE),
                ("KMSNotFound", KMS_NOT_FOUND),
                ("KMSOptInRequired", KMS_OPT_IN_REQUIRED),
                ("KMSThrottling", KMS_THROTTLING),
                ("NotFound", NOT_FOUND),
                ("PlatformApplicationDisabled", PLATFORM_APPLICATION_DISABLED),
                ("ValidationException", VALIDATION),
            ],
        )?;
        Ok(PublishResponse::from_lazy(LazyResult::new(response)))
    }

    /// `createPlatformEndpoint($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn create_platform_endpoint(
        &self,
        input: &CreatePlatformEndpointInput,
    ) -> Result<CreateEndpointResponse> {
        let response = self.send(
            input,
            "CreatePlatformEndpoint",
            vec![
                ("AuthorizationError", AUTHORIZATION_ERROR),
                ("InternalError", INTERNAL_ERROR),
                ("InvalidParameter", INVALID_PARAMETER),
                ("NotFound", NOT_FOUND),
            ],
        )?;
        Ok(CreateEndpointResponse::from_response(response))
    }

    /// `createTopic($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn create_topic(&self, input: &CreateTopicInput) -> Result<CreateTopicResponse> {
        let response = self.send(
            input,
            "CreateTopic",
            vec![
                ("AuthorizationError", AUTHORIZATION_ERROR),
                ("ConcurrentAccess", CONCURRENT_ACCESS),
                ("InternalError", INTERNAL_ERROR),
                ("InvalidParameter", INVALID_PARAMETER),
                ("InvalidSecurity", INVALID_SECURITY),
                ("StaleTag", STALE_TAG),
                ("TagLimitExceeded", TAG_LIMIT_EXCEEDED),
                ("TagPolicy", TAG_POLICY),
                ("TopicLimitExceeded", TOPIC_LIMIT_EXCEEDED),
            ],
        )?;
        Ok(CreateTopicResponse::from_response(response))
    }

    /// `deleteEndpoint($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn delete_endpoint(&self, input: &DeleteEndpointInput) -> Result<ResultBase> {
        let response = self.send(
            input,
            "DeleteEndpoint",
            vec![
                ("AuthorizationError", AUTHORIZATION_ERROR),
                ("InternalError", INTERNAL_ERROR),
                ("InvalidParameter", INVALID_PARAMETER),
            ],
        )?;
        Ok(ResultBase::new(response))
    }

    /// `deleteTopic($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn delete_topic(&self, input: &DeleteTopicInput) -> Result<ResultBase> {
        let response = self.send(
            input,
            "DeleteTopic",
            vec![
                ("AuthorizationError", AUTHORIZATION_ERROR),
                ("ConcurrentAccess", CONCURRENT_ACCESS),
                ("InternalError", INTERNAL_ERROR),
                ("InvalidParameter", INVALID_PARAMETER),
                ("InvalidState", INVALID_STATE),
                ("NotFound", NOT_FOUND),
                ("StaleTag", STALE_TAG),
                ("TagPolicy", TAG_POLICY),
            ],
        )?;
        Ok(ResultBase::new(response))
    }

    /// `listSubscriptionsByTopic($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn list_subscriptions_by_topic(
        &self,
        input: &ListSubscriptionsByTopicInput,
    ) -> Result<ListSubscriptionsByTopicResponse> {
        let response = self.send(
            input,
            "ListSubscriptionsByTopic",
            vec![
                ("AuthorizationError", AUTHORIZATION_ERROR),
                ("InternalError", INTERNAL_ERROR),
                ("InvalidParameter", INVALID_PARAMETER),
                ("NotFound", NOT_FOUND),
            ],
        )?;
        Ok(ListSubscriptionsByTopicResponse::new(
            response,
            self.clone(),
            input.clone(),
        ))
    }

    /// `listTopics($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn list_topics(&self, input: &ListTopicsInput) -> Result<ListTopicsResponse> {
        let response = self.send(
            input,
            "ListTopics",
            vec![
                ("AuthorizationError", AUTHORIZATION_ERROR),
                ("InternalError", INTERNAL_ERROR),
                ("InvalidParameter", INVALID_PARAMETER),
            ],
        )?;
        Ok(ListTopicsResponse::new(
            response,
            self.clone(),
            input.clone(),
        ))
    }

    /// `publishBatch($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn publish_batch(&self, input: &PublishBatchInput) -> Result<PublishBatchResponse> {
        let response = self.send(
            input,
            "PublishBatch",
            vec![
                ("AuthorizationError", AUTHORIZATION_ERROR),
                ("BatchEntryIdsNotDistinct", BATCH_ENTRY_IDS_NOT_DISTINCT),
                ("BatchRequestTooLong", BATCH_REQUEST_TOO_LONG),
                ("EmptyBatchRequest", EMPTY_BATCH_REQUEST),
                ("EndpointDisabled", ENDPOINT_DISABLED),
                ("InternalError", INTERNAL_ERROR),
                ("InvalidBatchEntryId", INVALID_BATCH_ENTRY_ID),
                ("InvalidParameter", INVALID_PARAMETER),
                ("ParameterValueInvalid", INVALID_PARAMETER_VALUE),
                ("InvalidSecurity", INVALID_SECURITY),
                ("KMSAccessDenied", KMS_ACCESS_DENIED),
                ("KMSDisabled", KMS_DISABLED),
                ("KMSInvalidState", KMS_INVALID_STATE),
                ("KMSNotFound", KMS_NOT_FOUND),
                ("KMSOptInRequired", KMS_OPT_IN_REQUIRED),
                ("KMSThrottling", KMS_THROTTLING),
                ("NotFound", NOT_FOUND),
                ("PlatformApplicationDisabled", PLATFORM_APPLICATION_DISABLED),
                (
                    "TooManyEntriesInBatchRequest",
                    TOO_MANY_ENTRIES_IN_BATCH_REQUEST,
                ),
                ("ValidationException", VALIDATION),
            ],
        )?;
        Ok(PublishBatchResponse::from_response(response))
    }

    /// `subscribe($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn subscribe(&self, input: &SubscribeInput) -> Result<SubscribeResponse> {
        let response = self.send(
            input,
            "Subscribe",
            vec![
                ("AuthorizationError", AUTHORIZATION_ERROR),
                ("FilterPolicyLimitExceeded", FILTER_POLICY_LIMIT_EXCEEDED),
                ("InternalError", INTERNAL_ERROR),
                ("InvalidParameter", INVALID_PARAMETER),
                ("InvalidSecurity", INVALID_SECURITY),
                ("NotFound", NOT_FOUND),
                ("ReplayLimitExceeded", REPLAY_LIMIT_EXCEEDED),
                ("SubscriptionLimitExceeded", SUBSCRIPTION_LIMIT_EXCEEDED),
            ],
        )?;
        Ok(SubscribeResponse::from_response(response))
    }

    /// `unsubscribe($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn unsubscribe(&self, input: &UnsubscribeInput) -> Result<ResultBase> {
        let response = self.send(
            input,
            "Unsubscribe",
            vec![
                ("AuthorizationError", AUTHORIZATION_ERROR),
                ("InternalError", INTERNAL_ERROR),
                ("InvalidParameter", INVALID_PARAMETER),
                ("InvalidSecurity", INVALID_SECURITY),
                ("NotFound", NOT_FOUND),
            ],
        )?;
        Ok(ResultBase::new(response))
    }
}
