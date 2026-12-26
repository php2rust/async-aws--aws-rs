//! `SesClient`: the Amazon SES v2 `SendEmail` operation Symfony's Amazon
//! mailer uses.
//!
//! Upstream: async-aws/ses src/SesClient.php

use php2rs_async_aws_core::abstract_api::{AbstractApi, ApiDefinition, EndpointMetadata};
use php2rs_async_aws_core::aws_client_factory::ServiceClient;
use php2rs_async_aws_core::aws_error::{AwsErrorFactoryInterface, JsonRestAwsErrorFactory};
use php2rs_async_aws_core::configuration::{Configuration, DEFAULT_REGION};
use php2rs_async_aws_core::credentials::CredentialProvider;
use php2rs_async_aws_core::exception::{HttpExceptionClass, Result};
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::request_context::RequestContext;
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::{LazyResult, MockableResult as _};
use php2rs_async_aws_core::{Shared, SharedHttpClient, SharedLogger};

use crate::exception::{
    ACCOUNT_SUSPENDED, ALREADY_EXISTS, BAD_REQUEST, CONCURRENT_MODIFICATION, LIMIT_EXCEEDED,
    MAIL_FROM_DOMAIN_NOT_VERIFIED, MESSAGE_REJECTED, NOT_FOUND, SENDING_PAUSED, TOO_MANY_REQUESTS,
};
use crate::input::{
    CreateEmailIdentityRequest, DeleteSuppressedDestinationRequest, GetEmailIdentityRequest,
    GetSuppressedDestinationRequest, PutEmailIdentityDkimSigningAttributesRequest,
    SendEmailRequest,
};
use crate::result::{
    CreateEmailIdentityResponse, DeleteSuppressedDestinationResponse, GetEmailIdentityResponse,
    GetSuppressedDestinationResponse, PutEmailIdentityDkimSigningAttributesResponse,
    SendEmailResponse,
};

/// An operation's exception mapping: AWS error code => class.
type Mapping = Vec<(&'static str, HttpExceptionClass)>;

/// The SES endpoints and error format (`getEndpointMetadata()`,
/// `getAwsErrorFactory()`).
#[derive(Debug, Clone, Copy, Default)]
pub struct SesDefinition;

impl ApiDefinition for SesDefinition {
    fn class(&self) -> &'static str {
        "AsyncAws\\Ses\\SesClient"
    }

    fn service_code(&self) -> &'static str {
        "email"
    }

    fn get_aws_error_factory(&self) -> Shared<dyn AwsErrorFactoryInterface> {
        Shared::new(JsonRestAwsErrorFactory)
    }

    fn get_endpoint_metadata(&self, region: Option<&str>) -> Result<EndpointMetadata> {
        let region = region.unwrap_or(DEFAULT_REGION);
        let (endpoint, sign_region) = match region {
            "eusc-de-east-1" => (
                "https://email.eusc-de-east-1.amazonaws.eu".to_owned(),
                region,
            ),
            "fips-ca-central-1" => (
                "https://email-fips.ca-central-1.amazonaws.com".to_owned(),
                "ca-central-1",
            ),
            "fips-us-east-1" => (
                "https://email-fips.us-east-1.amazonaws.com".to_owned(),
                "us-east-1",
            ),
            "fips-us-east-2" => (
                "https://email-fips.us-east-2.amazonaws.com".to_owned(),
                "us-east-2",
            ),
            "fips-us-west-1" => (
                "https://email-fips.us-west-1.amazonaws.com".to_owned(),
                "us-west-1",
            ),
            "fips-us-west-2" => (
                "https://email-fips.us-west-2.amazonaws.com".to_owned(),
                "us-west-2",
            ),
            "fips-us-gov-east-1" => (
                "https://email-fips.us-gov-east-1.amazonaws.com".to_owned(),
                "us-gov-east-1",
            ),
            "fips-us-gov-west-1" => (
                "https://email-fips.us-gov-west-1.amazonaws.com".to_owned(),
                "us-gov-west-1",
            ),
            _ => (format!("https://email.{region}.amazonaws.com"), region),
        };
        Ok(EndpointMetadata {
            endpoint,
            sign_region: sign_region.to_owned(),
            sign_service: "ses".to_owned(),
            sign_versions: vec!["v4".to_owned()],
        })
    }
}

/// `SesClient`. Clones share the client, as PHP passes it by handle.
#[derive(Clone)]
pub struct SesClient {
    api: Shared<AbstractApi>,
}

impl ServiceClient for SesClient {
    fn create(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        Self::new(configuration, credential_provider, http_client, logger)
    }
}

impl SesClient {
    /// `new SesClient($configuration, $credentialProvider, $httpClient,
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
                Box::new(SesDefinition),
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

    /// `sendEmail($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn send_email(&self, input: &SendEmailRequest) -> Result<SendEmailResponse> {
        let response = self.send(
            input,
            "SendEmail",
            vec![
                ("AccountSuspendedException", ACCOUNT_SUSPENDED),
                ("BadRequestException", BAD_REQUEST),
                ("LimitExceededException", LIMIT_EXCEEDED),
                (
                    "MailFromDomainNotVerifiedException",
                    MAIL_FROM_DOMAIN_NOT_VERIFIED,
                ),
                ("MessageRejected", MESSAGE_REJECTED),
                ("NotFoundException", NOT_FOUND),
                ("SendingPausedException", SENDING_PAUSED),
                ("TooManyRequestsException", TOO_MANY_REQUESTS),
            ],
        )?;
        Ok(SendEmailResponse::from_lazy(LazyResult::new(response)))
    }

    /// `createEmailIdentity($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn create_email_identity(
        &self,
        input: &CreateEmailIdentityRequest,
    ) -> Result<CreateEmailIdentityResponse> {
        let response = self.send(
            input,
            "CreateEmailIdentity",
            vec![
                ("AlreadyExistsException", ALREADY_EXISTS),
                ("BadRequestException", BAD_REQUEST),
                ("ConcurrentModificationException", CONCURRENT_MODIFICATION),
                ("LimitExceededException", LIMIT_EXCEEDED),
                ("NotFoundException", NOT_FOUND),
                ("TooManyRequestsException", TOO_MANY_REQUESTS),
            ],
        )?;
        Ok(CreateEmailIdentityResponse::from_response(response))
    }

    /// `deleteSuppressedDestination($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn delete_suppressed_destination(
        &self,
        input: &DeleteSuppressedDestinationRequest,
    ) -> Result<DeleteSuppressedDestinationResponse> {
        let response = self.send(
            input,
            "DeleteSuppressedDestination",
            vec![
                ("BadRequestException", BAD_REQUEST),
                ("NotFoundException", NOT_FOUND),
                ("TooManyRequestsException", TOO_MANY_REQUESTS),
            ],
        )?;
        Ok(DeleteSuppressedDestinationResponse::from_response(response))
    }

    /// `getEmailIdentity($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn get_email_identity(
        &self,
        input: &GetEmailIdentityRequest,
    ) -> Result<GetEmailIdentityResponse> {
        let response = self.send(
            input,
            "GetEmailIdentity",
            vec![
                ("BadRequestException", BAD_REQUEST),
                ("NotFoundException", NOT_FOUND),
                ("TooManyRequestsException", TOO_MANY_REQUESTS),
            ],
        )?;
        Ok(GetEmailIdentityResponse::from_response(response))
    }

    /// `getSuppressedDestination($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn get_suppressed_destination(
        &self,
        input: &GetSuppressedDestinationRequest,
    ) -> Result<GetSuppressedDestinationResponse> {
        let response = self.send(
            input,
            "GetSuppressedDestination",
            vec![
                ("BadRequestException", BAD_REQUEST),
                ("NotFoundException", NOT_FOUND),
                ("TooManyRequestsException", TOO_MANY_REQUESTS),
            ],
        )?;
        Ok(GetSuppressedDestinationResponse::from_response(response))
    }

    /// `putEmailIdentityDkimSigningAttributes($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn put_email_identity_dkim_signing_attributes(
        &self,
        input: &PutEmailIdentityDkimSigningAttributesRequest,
    ) -> Result<PutEmailIdentityDkimSigningAttributesResponse> {
        let response = self.send(
            input,
            "PutEmailIdentityDkimSigningAttributes",
            vec![
                ("BadRequestException", BAD_REQUEST),
                ("NotFoundException", NOT_FOUND),
                ("TooManyRequestsException", TOO_MANY_REQUESTS),
            ],
        )?;
        Ok(PutEmailIdentityDkimSigningAttributesResponse::from_response(response))
    }
}
