//! The inputs of the OIDC service.
//!
//! Upstream: async-aws/sso-oidc src/Input/CreateTokenRequest.php src/Input/RegisterClientRequest.php src/Input/StartDeviceAuthorizationRequest.php

use php2rs_compatibility_tools::value::PhpArray;

use crate::exception::Result;
use crate::input::Input;
use crate::request::{Query, Request, json_body};
use crate::{payload, stream};

fn json_request(uri: &str, body: &PhpArray) -> Result<Request> {
    let header = |name: &str| (name.to_owned(), "application/json".to_owned());
    let headers = vec![header("Content-Type"), header("Accept")];
    let body = stream::create(Some(json_body(body)?.as_bytes()));
    Ok(Request::new("POST", uri, Query::new(), headers, body, ""))
}

/// `CreateTokenRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateTokenRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `clientId` (required).
    pub client_id: Option<String>,
    /// `clientSecret` (required).
    pub client_secret: Option<String>,
    /// `grantType` (required).
    pub grant_type: Option<String>,
    /// `deviceCode`.
    pub device_code: Option<String>,
    /// `code`.
    pub code: Option<String>,
    /// `refreshToken`.
    pub refresh_token: Option<String>,
    /// `scope`.
    pub scope: Option<Vec<String>>,
    /// `redirectUri`.
    pub redirect_uri: Option<String>,
    /// `codeVerifier`.
    pub code_verifier: Option<String>,
}

impl Input for CreateTokenRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        const CLASS: &str = "AsyncAws\\SsoOidc\\Input\\CreateTokenRequest";
        let mut body = PhpArray::new();
        let value = payload::required(self.client_id.as_deref(), "clientId", CLASS)?;
        body.insert("clientId", value.into());
        let value = payload::required(self.client_secret.as_deref(), "clientSecret", CLASS)?;
        body.insert("clientSecret", value.into());
        let value = payload::required(self.grant_type.as_deref(), "grantType", CLASS)?;
        body.insert("grantType", value.into());
        if let Some(value) = self.device_code.as_deref() {
            body.insert("deviceCode", value.into());
        }
        if let Some(value) = self.code.as_deref() {
            body.insert("code", value.into());
        }
        if let Some(value) = self.refresh_token.as_deref() {
            body.insert("refreshToken", value.into());
        }
        if let Some(values) = &self.scope {
            body.insert("scope", payload::strings(values));
        }
        if let Some(value) = self.redirect_uri.as_deref() {
            body.insert("redirectUri", value.into());
        }
        if let Some(value) = self.code_verifier.as_deref() {
            body.insert("codeVerifier", value.into());
        }
        json_request("/token", &body)
    }
}

/// `RegisterClientRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegisterClientRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `clientName` (required).
    pub client_name: Option<String>,
    /// `clientType` (required).
    pub client_type: Option<String>,
    /// `scopes`.
    pub scopes: Option<Vec<String>>,
    /// `redirectUris`.
    pub redirect_uris: Option<Vec<String>>,
    /// `grantTypes`.
    pub grant_types: Option<Vec<String>>,
    /// `issuerUrl`.
    pub issuer_url: Option<String>,
    /// `entitledApplicationArn`.
    pub entitled_application_arn: Option<String>,
}

impl Input for RegisterClientRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        const CLASS: &str = "AsyncAws\\SsoOidc\\Input\\RegisterClientRequest";
        let mut body = PhpArray::new();
        let value = payload::required(self.client_name.as_deref(), "clientName", CLASS)?;
        body.insert("clientName", value.into());
        let value = payload::required(self.client_type.as_deref(), "clientType", CLASS)?;
        body.insert("clientType", value.into());
        if let Some(values) = &self.scopes {
            body.insert("scopes", payload::strings(values));
        }
        if let Some(values) = &self.redirect_uris {
            body.insert("redirectUris", payload::strings(values));
        }
        if let Some(values) = &self.grant_types {
            body.insert("grantTypes", payload::strings(values));
        }
        if let Some(value) = self.issuer_url.as_deref() {
            body.insert("issuerUrl", value.into());
        }
        if let Some(value) = self.entitled_application_arn.as_deref() {
            body.insert("entitledApplicationArn", value.into());
        }
        json_request("/client/register", &body)
    }
}

/// `StartDeviceAuthorizationRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StartDeviceAuthorizationRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `clientId` (required).
    pub client_id: Option<String>,
    /// `clientSecret` (required).
    pub client_secret: Option<String>,
    /// `startUrl` (required).
    pub start_url: Option<String>,
}

impl Input for StartDeviceAuthorizationRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        const CLASS: &str = "AsyncAws\\SsoOidc\\Input\\StartDeviceAuthorizationRequest";
        let mut body = PhpArray::new();
        let value = payload::required(self.client_id.as_deref(), "clientId", CLASS)?;
        body.insert("clientId", value.into());
        let value = payload::required(self.client_secret.as_deref(), "clientSecret", CLASS)?;
        body.insert("clientSecret", value.into());
        let value = payload::required(self.start_url.as_deref(), "startUrl", CLASS)?;
        body.insert("startUrl", value.into());
        json_request("/device_authorization", &body)
    }
}
