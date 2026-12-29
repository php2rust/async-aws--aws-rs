//! `SsoTokenProvider`: the token that `aws sso login` keeps for an SSO
//! session, and its refresh.
//!
//! Upstream: async-aws/core src/Credentials/SsoTokenProvider.php

use std::fs;
use std::result::Result as StdResult;

use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::hash::{Output, hash};
use php2rs_compatibility_tools::value::{PhpArray, Value, json};
use php2rs_php_fig_log::ContextValue;

use super::{IniFileLoader, KEY_SSO_REGION, NullProvider, Profile, exception_context};
use crate::configuration::{Configuration, OPTION_REGION};
use crate::exception::{Error, Result};
use crate::sso_oidc::SsoOidcClient;
use crate::sso_oidc::input::CreateTokenRequest;
use crate::{SharedHttpClient, SharedLogger, php};

/// `SsoTokenProvider::KEY_CLIENT_ID`.
const KEY_CLIENT_ID: &str = "clientId";
/// `SsoTokenProvider::KEY_CLIENT_SECRET`.
const KEY_CLIENT_SECRET: &str = "clientSecret";
/// `SsoTokenProvider::KEY_REFRESH_TOKEN`.
const KEY_REFRESH_TOKEN: &str = "refreshToken";
/// `SsoTokenProvider::KEY_ACCESS_TOKEN`.
pub(super) const KEY_ACCESS_TOKEN: &str = "accessToken";
/// `SsoTokenProvider::KEY_EXPIRES_AT`.
pub(super) const KEY_EXPIRES_AT: &str = "expiresAt";

/// `REFRESH_WINDOW`: a token is refreshed in its last 5 minutes.
const REFRESH_WINDOW: i64 = 300;

/// The file of the AWS tools for the token of a session or of a start URL.
pub(super) fn cache_file(name: &str) -> String {
    let digest = hash(b"sha1", name.as_bytes(), Output::Hex).unwrap_or_default();
    format!(
        "{}/.aws/sso/cache/{}.json",
        IniFileLoader::home_dir(),
        String::from_utf8_lossy(digest.as_bytes())
    )
}

/// A string, or the type of another value as a `TypeError` of PHP names it.
fn string_or_type(value: &Value) -> StdResult<String, &'static str> {
    match value {
        Value::String(value) => Ok(value.to_string_lossy().into_owned()),
        Value::Bool(true) => Err("true"),
        Value::Bool(false) => Err("false"),
        Value::Int(_) => Err("int"),
        Value::Float(_) => Err("float"),
        _ => Err("array"),
    }
}

/// An argument that PHP takes only as a string, or its `TypeError`.
pub(super) fn string_argument(value: &Value, argument: &str) -> Result<String> {
    string_or_type(value).map_err(|given| {
        Error::unexpected_value(format!("{argument} must be of type string, {given} given"))
    })
}

/// `SsoTokenProvider`.
pub(super) struct SsoTokenProvider<'a> {
    pub http_client: Option<&'a SharedHttpClient>,
    pub logger: &'a SharedLogger,
}

#[expect(
    clippy::literal_string_with_formatting_args,
    reason = "PSR-3 log message placeholders, filled from the context"
)]
impl SsoTokenProvider<'_> {
    /// `getToken($sessionName, $sessionData)`.
    pub fn get_token(&self, session_name: &str, session: &Profile) -> Result<Option<String>> {
        let Some(data) = self.load_token(session_name)? else {
            return Ok(None);
        };
        let data = self.refresh_if_needed(session_name, session, data)?;
        let Some(token) = php::get(&data, KEY_ACCESS_TOKEN) else {
            self.warn(
                "The token for SSO session \"{session}\" does not contains accessToken.",
                session_name,
            );
            return Ok(None);
        };
        string_or_type(token).map(Some).map_err(|given| {
            Error::unexpected_value(format!(
                "AsyncAws\\Core\\Credentials\\SsoTokenProvider::getToken(): Return value must be of type ?string, {given} returned"
            ))
        })
    }

    fn warn(&self, message: &str, session_name: &str) {
        let context = vec![("session".to_owned(), ContextValue::from(session_name))];
        self.logger.warning(message, context);
    }

    fn refresh_if_needed(
        &self,
        session_name: &str,
        session: &Profile,
        data: PhpArray,
    ) -> Result<PhpArray> {
        let Some(expires_at) = php::get(&data, KEY_EXPIRES_AT) else {
            self.warn(
                "The token for SSO session \"{session}\" does not contains expiration date.",
                session_name,
            );
            return Ok(data);
        };
        let what = "DateTimeImmutable::__construct(): Argument #1 ($datetime)";
        let expires_at = DateTimeImmutable::new(&string_argument(expires_at, what)?, None)
            .map_err(|error| Error::runtime(error.to_string()))?;
        let refresh_at = expires_at.set_timestamp(expires_at.get_timestamp() - REFRESH_WINDOW);
        if refresh_at > DateTimeImmutable::now() {
            return Ok(data);
        }
        let (Some(client_id), Some(client_secret), Some(refresh_token)) = (
            php::get_string(&data, KEY_CLIENT_ID),
            php::get_string(&data, KEY_CLIENT_SECRET),
            php::get_string(&data, KEY_REFRESH_TOKEN),
        ) else {
            self.warn(
                "The token for SSO session \"{session}\" does not contains required properties and cannot be refreshed.",
                session_name,
            );
            return Ok(data);
        };
        let mut options = PhpArray::new();
        if let Some(region) = session.get(KEY_SSO_REGION) {
            options.insert(OPTION_REGION, region.as_str().into());
        }
        // No credentials: the request has a token
        let client = SsoOidcClient::new(
            Configuration::create(&options)?,
            Some(Box::new(NullProvider)),
            self.http_client.cloned(),
            None,
        )?;
        let result = client.create_token(&CreateTokenRequest {
            client_id: Some(client_id),
            client_secret: Some(client_secret),
            grant_type: Some("refresh_token".to_owned()),
            refresh_token: Some(refresh_token),
            ..CreateTokenRequest::default()
        })?;
        let optional = |value: Option<String>| value.map_or(Value::Null, Value::from);
        let mut refreshed = PhpArray::new();
        refreshed.insert(KEY_ACCESS_TOKEN, optional(result.get_access_token()?));
        refreshed.insert(KEY_REFRESH_TOKEN, optional(result.get_refresh_token()?));
        for (key, value) in data.iter() {
            if refreshed.get(key).is_none() {
                refreshed.insert(key.clone(), value.clone());
            }
        }
        match result.get_expires_in()? {
            None => self.warn(
                "The token for SSO session \"{session}\" does not contains expiration time.",
                session_name,
            ),
            Some(seconds) if seconds < 0 => {
                return Err(Error::runtime(format!(
                    "Unknown or bad format (PT{seconds}S)"
                )));
            }
            Some(seconds) => {
                let now = DateTimeImmutable::now();
                let expires_at = now.set_timestamp(now.get_timestamp().saturating_add(seconds));
                refreshed.insert(KEY_EXPIRES_AT, expires_at.format("Y-m-d\\TH:i:sP").into());
            }
        }
        Self::dump(session_name, &refreshed)?;
        Ok(refreshed)
    }

    /// `dumpSsoToken($sessionName, $tokenData)`. PHP only gives a notice
    /// when it cannot write the file.
    fn dump(session_name: &str, data: &PhpArray) -> Result<()> {
        let mut filtered = PhpArray::new();
        for (key, value) in data.iter().filter(|(_, value)| value.is_truthy()) {
            filtered.insert(key.clone(), value.clone());
        }
        let content = json::encode(&Value::Array(filtered), json::JSON_THROW_ON_ERROR, 512)
            .ok()
            .and_then(|encoded| encoded.json)
            .ok_or_else(|| Error::runtime("The SSO token does not encode as JSON."))?;
        let _ = fs::write(cache_file(session_name), content);
        Ok(())
    }

    fn load_token(&self, session_name: &str) -> Result<Option<PhpArray>> {
        let path = cache_file(session_name);
        let mut context = vec![("path".to_owned(), ContextValue::from(path.as_str()))];
        let Ok(bytes) = fs::read(&path) else {
            let message = "The sso cache file {path} is not readable.";
            self.logger.warning(message, context);
            return Ok(None);
        };
        match json::decode_assoc(&bytes, 512, true) {
            Ok(Value::Array(data)) => Ok(Some(data)),
            Ok(Value::Null) => Ok(None),
            Ok(_) => Err(Error::unexpected_value(
                "The SSO token file does not contain a JSON object.",
            )),
            Err(error) => {
                let error = Error::runtime(error.to_string());
                context.push(("exception".to_owned(), exception_context(&error)));
                let message = "The sso cache file {path} contains invalid JSON.";
                self.logger.warning(message, context);
                Ok(None)
            }
        }
    }
}
