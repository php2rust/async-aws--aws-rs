//! The client of the AWS access portal (IAM Identity Center): the
//! temporary keys of a role, and the roles and accounts of a user.
//!
//! In PHP this is the package `async-aws/sso`, which `IniFileProvider`
//! uses when it is there. Two Rust crates cannot need each other, so the
//! code is in this crate, and the crate `php2rs-async-aws-sso` gives it
//! under the name of the package.
//!
//! Upstream: async-aws/sso src/SsoClient.php

pub mod exception;
pub mod input;
pub mod result;
pub mod value_object;

use exception::{INVALID_REQUEST, RESOURCE_NOT_FOUND, TOO_MANY_REQUESTS, UNAUTHORIZED};
use input::{GetRoleCredentialsRequest, ListAccountRolesRequest, ListAccountsRequest};
use result::{GetRoleCredentialsResponse, ListAccountRolesResponse, ListAccountsResponse};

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
        "AsyncAws\\Sso\\SsoClient"
    }

    fn service_code(&self) -> &'static str {
        "awsssoportal"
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
            endpoint: format!("https://portal.sso.{region}.{domain}"),
            sign_region: region.to_owned(),
            sign_service: "awsssoportal".to_owned(),
            sign_versions: vec!["v4".to_owned()],
        })
    }
}

/// `SsoClient`. Clones share the client, as PHP passes it by handle.
#[derive(Clone)]
pub struct SsoClient {
    api: Shared<AbstractApi>,
}

impl ServiceClient for SsoClient {
    fn create(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        Self::new(configuration, credential_provider, http_client, logger)
    }
}

impl SsoClient {
    /// `new SsoClient($configuration, $credentialProvider, $httpClient,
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

    /// `getRoleCredentials($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn get_role_credentials(
        &self,
        input: &GetRoleCredentialsRequest,
    ) -> Result<GetRoleCredentialsResponse> {
        let response = self.send(
            input,
            "GetRoleCredentials",
            vec![
                ("InvalidRequestException", INVALID_REQUEST),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
                ("TooManyRequestsException", TOO_MANY_REQUESTS),
                ("UnauthorizedException", UNAUTHORIZED),
            ],
        )?;
        Ok(GetRoleCredentialsResponse::new(response))
    }

    /// `listAccountRoles($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn list_account_roles(
        &self,
        input: &ListAccountRolesRequest,
    ) -> Result<ListAccountRolesResponse> {
        let response = self.send(
            input,
            "ListAccountRoles",
            vec![
                ("InvalidRequestException", INVALID_REQUEST),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
                ("TooManyRequestsException", TOO_MANY_REQUESTS),
                ("UnauthorizedException", UNAUTHORIZED),
            ],
        )?;
        Ok(ListAccountRolesResponse::new(
            response,
            self.clone(),
            input.clone(),
        ))
    }

    /// `listAccounts($input)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for an incomplete input, or what sending the
    /// request throws.
    pub fn list_accounts(&self, input: &ListAccountsRequest) -> Result<ListAccountsResponse> {
        let response = self.send(
            input,
            "ListAccounts",
            vec![
                ("InvalidRequestException", INVALID_REQUEST),
                ("ResourceNotFoundException", RESOURCE_NOT_FOUND),
                ("TooManyRequestsException", TOO_MANY_REQUESTS),
                ("UnauthorizedException", UNAUTHORIZED),
            ],
        )?;
        Ok(ListAccountsResponse::new(
            response,
            self.clone(),
            input.clone(),
        ))
    }
}
