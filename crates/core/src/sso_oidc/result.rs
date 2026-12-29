//! The results of the OIDC service.
//!
//! Upstream: async-aws/sso-oidc src/Result/CreateTokenResponse.php src/Result/RegisterClientResponse.php src/Result/StartDeviceAuthorizationResponse.php

use crate::exception::Result;
use crate::response::Response;
use crate::result::LazyResult;
use crate::{json, result_type};

/// The fields of `CreateTokenResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateTokenData {
    /// `accessToken`.
    pub access_token: Option<String>,
    /// `tokenType`.
    pub token_type: Option<String>,
    /// `expiresIn`.
    pub expires_in: Option<i64>,
    /// `refreshToken`.
    pub refresh_token: Option<String>,
    /// `idToken`.
    pub id_token: Option<String>,
}

/// `CreateTokenResponse`.
#[derive(Debug)]
pub struct CreateTokenResponse(LazyResult<CreateTokenData>);

result_type!(
    CreateTokenResponse,
    CreateTokenData,
    "AsyncAws\\SsoOidc\\Result\\CreateTokenResponse"
);

impl CreateTokenResponse {
    /// `new CreateTokenResponse($response)`.
    #[must_use]
    pub const fn new(response: Response) -> Self {
        Self(LazyResult::new(response))
    }

    fn data(&self) -> Result<&CreateTokenData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(CreateTokenData {
                access_token: json::string(&data, "accessToken"),
                token_type: json::string(&data, "tokenType"),
                expires_in: json::int(&data, "expiresIn"),
                refresh_token: json::string(&data, "refreshToken"),
                id_token: json::string(&data, "idToken"),
            })
        })
    }

    /// `getAccessToken()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_access_token(&self) -> Result<Option<String>> {
        Ok(self.data()?.access_token.clone())
    }

    /// `getTokenType()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_token_type(&self) -> Result<Option<String>> {
        Ok(self.data()?.token_type.clone())
    }

    /// `getExpiresIn()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_expires_in(&self) -> Result<Option<i64>> {
        Ok(self.data()?.expires_in)
    }

    /// `getRefreshToken()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_refresh_token(&self) -> Result<Option<String>> {
        Ok(self.data()?.refresh_token.clone())
    }

    /// `getIdToken()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_id_token(&self) -> Result<Option<String>> {
        Ok(self.data()?.id_token.clone())
    }
}

/// The fields of `RegisterClientResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegisterClientData {
    /// `clientId`.
    pub client_id: Option<String>,
    /// `clientSecret`.
    pub client_secret: Option<String>,
    /// `clientIdIssuedAt`.
    pub client_id_issued_at: Option<i64>,
    /// `clientSecretExpiresAt`.
    pub client_secret_expires_at: Option<i64>,
    /// `authorizationEndpoint`.
    pub authorization_endpoint: Option<String>,
    /// `tokenEndpoint`.
    pub token_endpoint: Option<String>,
}

/// `RegisterClientResponse`.
#[derive(Debug)]
pub struct RegisterClientResponse(LazyResult<RegisterClientData>);

result_type!(
    RegisterClientResponse,
    RegisterClientData,
    "AsyncAws\\SsoOidc\\Result\\RegisterClientResponse"
);

impl RegisterClientResponse {
    /// `new RegisterClientResponse($response)`.
    #[must_use]
    pub const fn new(response: Response) -> Self {
        Self(LazyResult::new(response))
    }

    fn data(&self) -> Result<&RegisterClientData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(RegisterClientData {
                client_id: json::string(&data, "clientId"),
                client_secret: json::string(&data, "clientSecret"),
                client_id_issued_at: json::int(&data, "clientIdIssuedAt"),
                client_secret_expires_at: json::int(&data, "clientSecretExpiresAt"),
                authorization_endpoint: json::string(&data, "authorizationEndpoint"),
                token_endpoint: json::string(&data, "tokenEndpoint"),
            })
        })
    }

    /// `getClientId()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_client_id(&self) -> Result<Option<String>> {
        Ok(self.data()?.client_id.clone())
    }

    /// `getClientSecret()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_client_secret(&self) -> Result<Option<String>> {
        Ok(self.data()?.client_secret.clone())
    }

    /// `getClientIdIssuedAt()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_client_id_issued_at(&self) -> Result<Option<i64>> {
        Ok(self.data()?.client_id_issued_at)
    }

    /// `getClientSecretExpiresAt()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_client_secret_expires_at(&self) -> Result<Option<i64>> {
        Ok(self.data()?.client_secret_expires_at)
    }

    /// `getAuthorizationEndpoint()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_authorization_endpoint(&self) -> Result<Option<String>> {
        Ok(self.data()?.authorization_endpoint.clone())
    }

    /// `getTokenEndpoint()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_token_endpoint(&self) -> Result<Option<String>> {
        Ok(self.data()?.token_endpoint.clone())
    }
}

/// The fields of `StartDeviceAuthorizationResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StartDeviceAuthorizationData {
    /// `deviceCode`.
    pub device_code: Option<String>,
    /// `userCode`.
    pub user_code: Option<String>,
    /// `verificationUri`.
    pub verification_uri: Option<String>,
    /// `verificationUriComplete`.
    pub verification_uri_complete: Option<String>,
    /// `expiresIn`.
    pub expires_in: Option<i64>,
    /// `interval`.
    pub interval: Option<i64>,
}

/// `StartDeviceAuthorizationResponse`.
#[derive(Debug)]
pub struct StartDeviceAuthorizationResponse(LazyResult<StartDeviceAuthorizationData>);

result_type!(
    StartDeviceAuthorizationResponse,
    StartDeviceAuthorizationData,
    "AsyncAws\\SsoOidc\\Result\\StartDeviceAuthorizationResponse"
);

impl StartDeviceAuthorizationResponse {
    /// `new StartDeviceAuthorizationResponse($response)`.
    #[must_use]
    pub const fn new(response: Response) -> Self {
        Self(LazyResult::new(response))
    }

    fn data(&self) -> Result<&StartDeviceAuthorizationData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(StartDeviceAuthorizationData {
                device_code: json::string(&data, "deviceCode"),
                user_code: json::string(&data, "userCode"),
                verification_uri: json::string(&data, "verificationUri"),
                verification_uri_complete: json::string(&data, "verificationUriComplete"),
                expires_in: json::int(&data, "expiresIn"),
                interval: json::int(&data, "interval"),
            })
        })
    }

    /// `getDeviceCode()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_device_code(&self) -> Result<Option<String>> {
        Ok(self.data()?.device_code.clone())
    }

    /// `getUserCode()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_user_code(&self) -> Result<Option<String>> {
        Ok(self.data()?.user_code.clone())
    }

    /// `getVerificationUri()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_verification_uri(&self) -> Result<Option<String>> {
        Ok(self.data()?.verification_uri.clone())
    }

    /// `getVerificationUriComplete()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_verification_uri_complete(&self) -> Result<Option<String>> {
        Ok(self.data()?.verification_uri_complete.clone())
    }

    /// `getExpiresIn()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_expires_in(&self) -> Result<Option<i64>> {
        Ok(self.data()?.expires_in)
    }

    /// `getInterval()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_interval(&self) -> Result<Option<i64>> {
        Ok(self.data()?.interval)
    }
}
