//! The OIDC client of IAM Identity Center: it registers a device, starts
//! its authorization, and creates and refreshes tokens.
//!
//! In PHP this is the package `async-aws/sso-oidc`; as for
//! [`sso`](crate::sso), the crate `php2rs-async-aws-sso-oidc` gives it
//! under the name of the package.
//!
//! Upstream: async-aws/sso-oidc src/SsoOidcClient.php

pub mod enums;
pub mod exception;
pub mod input;
pub mod result;

use exception::{
    ACCESS_DENIED, AUTHORIZATION_PENDING, EXPIRED_TOKEN, INTERNAL_SERVER, INVALID_CLIENT,
    INVALID_CLIENT_METADATA, INVALID_GRANT, INVALID_REDIRECT_URI, INVALID_REQUEST, INVALID_SCOPE,
    SLOW_DOWN, UNAUTHORIZED_CLIENT, UNSUPPORTED_GRANT_TYPE,
};
use input::{CreateTokenRequest, RegisterClientRequest, StartDeviceAuthorizationRequest};
use result::{CreateTokenResponse, RegisterClientResponse, StartDeviceAuthorizationResponse};

use crate::abstract_api::{AbstractApi, ApiDefinition, EndpointMetadata};
use crate::aws_client_factory::ServiceClient;
use crate::aws_error::{AwsErrorFactoryInterface, JsonRestAwsErrorFactory};
use crate::configuration::{Configuration, DEFAULT_REGION};
use crate::credentials::CredentialProvider;
use crate::exception::{HttpExceptionClass, Result};
use crate::input::Input;
use crate::request_context::RequestContext;
use crate::response::Response;
use crate::{Shared, SharedHttpClient, SharedLogger};

/// An operation's exception mapping: AWS error code => class.
type Mapping = Vec<(&'static str, HttpExceptionClass)>;

/// The endpoints and the error format of the service.
struct Definition;

impl ApiDefinition for Definition {
    fn class(&self) -> &'static str {
        "AsyncAws\\SsoOidc\\SsoOidcClient"
    }

    fn service_code(&self) -> &'static str {
        "sso-oauth"
    }

    fn get_aws_error_factory(&self) -> Shared<dyn AwsErrorFactoryInterface> {
        Shared::new(JsonRestAwsErrorFactory)
    }

    fn get_endpoint_metadata(&self, region: Option<&str>) -> Result<EndpointMetadata> {
        let region = region.unwrap_or(DEFAULT_REGION);
        let domain = match region {
            "cn-north-1" | "cn-northwest-1" => "amazonaws.com.cn",
            "eusc-de-east-1" => "amazonaws.eu",
            _ => "amazonaws.com",
        };
        Ok(EndpointMetadata {
            endpoint: format!("https://oidc.{region}.{domain}"),
            sign_region: region.to_owned(),
            sign_service: "sso-oauth".to_owned(),
            sign_versions: vec!["v4".to_owned()],
        })
    }
}

/// `SsoOidcClient`. Clones share the client, as PHP passes it by handle.
#[derive(Clone)]
pub struct SsoOidcClient {
    api: Shared<AbstractApi>,
}

impl ServiceClient for SsoOidcClient {
    fn create(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        Self::new(configuration, credential_provider, http_client, logger)
    }
}

impl SsoOidcClient {
    /// `new SsoOidcClient($configuration, $credentialProvider, $httpClient,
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
                Box::new(Definition),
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

    /// `createToken($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn create_token(&self, input: &CreateTokenRequest) -> Result<CreateTokenResponse> {
        let response = self.send(
            input,
            "CreateToken",
            vec![
                ("AccessDeniedException", ACCESS_DENIED),
                ("AuthorizationPendingException", AUTHORIZATION_PENDING),
                ("ExpiredTokenException", EXPIRED_TOKEN),
                ("InternalServerException", INTERNAL_SERVER),
                ("InvalidClientException", INVALID_CLIENT),
                ("InvalidGrantException", INVALID_GRANT),
                ("InvalidRequestException", INVALID_REQUEST),
                ("InvalidScopeException", INVALID_SCOPE),
                ("SlowDownException", SLOW_DOWN),
                ("UnauthorizedClientException", UNAUTHORIZED_CLIENT),
                ("UnsupportedGrantTypeException", UNSUPPORTED_GRANT_TYPE),
            ],
        )?;
        Ok(CreateTokenResponse::new(response))
    }

    /// `registerClient($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn register_client(&self, input: &RegisterClientRequest) -> Result<RegisterClientResponse> {
        let response = self.send(
            input,
            "RegisterClient",
            vec![
                ("InternalServerException", INTERNAL_SERVER),
                ("InvalidClientMetadataException", INVALID_CLIENT_METADATA),
                ("InvalidRedirectUriException", INVALID_REDIRECT_URI),
                ("InvalidRequestException", INVALID_REQUEST),
                ("InvalidScopeException", INVALID_SCOPE),
                ("SlowDownException", SLOW_DOWN),
                ("UnsupportedGrantTypeException", UNSUPPORTED_GRANT_TYPE),
            ],
        )?;
        Ok(RegisterClientResponse::new(response))
    }

    /// `startDeviceAuthorization($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn start_device_authorization(
        &self,
        input: &StartDeviceAuthorizationRequest,
    ) -> Result<StartDeviceAuthorizationResponse> {
        let response = self.send(
            input,
            "StartDeviceAuthorization",
            vec![
                ("InternalServerException", INTERNAL_SERVER),
                ("InvalidClientException", INVALID_CLIENT),
                ("InvalidRequestException", INVALID_REQUEST),
                ("SlowDownException", SLOW_DOWN),
                ("UnauthorizedClientException", UNAUTHORIZED_CLIENT),
            ],
        )?;
        Ok(StartDeviceAuthorizationResponse::new(response))
    }
}
