//! `SnsClient`: the Amazon SNS `Publish` operation Symfony's Amazon SNS
//! notifier uses.
//!
//! Upstream: async-aws/sns src/SnsClient.php

use async_aws_core::abstract_api::{AbstractApi, ApiDefinition, EndpointMetadata};
use async_aws_core::aws_error::{AwsErrorFactoryInterface, XmlAwsErrorFactory};
use async_aws_core::configuration::{Configuration, DEFAULT_REGION};
use async_aws_core::credentials::CredentialProvider;
use async_aws_core::exception::Result;
use async_aws_core::input::Input as _;
use async_aws_core::request_context::RequestContext;
use async_aws_core::result::{LazyResult, MockableResult as _};
use async_aws_core::{Shared, SharedHttpClient, SharedLogger};

use crate::exception::{
    AUTHORIZATION_ERROR, ENDPOINT_DISABLED, INTERNAL_ERROR, INVALID_PARAMETER,
    INVALID_PARAMETER_VALUE, INVALID_SECURITY, KMS_ACCESS_DENIED, KMS_DISABLED, KMS_INVALID_STATE,
    KMS_NOT_FOUND, KMS_OPT_IN_REQUIRED, KMS_THROTTLING, NOT_FOUND, PLATFORM_APPLICATION_DISABLED,
    VALIDATION,
};
use crate::input::PublishInput;
use crate::result::PublishResponse;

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

    /// `publish($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn publish(&self, input: &PublishInput) -> Result<PublishResponse> {
        let response = self.api.get_response(
            input.request()?,
            Some(RequestContext {
                operation: Some("Publish".to_owned()),
                region: input.get_region().map(str::to_owned),
                exception_mapping: vec![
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
                ..RequestContext::default()
            }),
        )?;
        Ok(PublishResponse::from_lazy(LazyResult::new(response)))
    }
}
