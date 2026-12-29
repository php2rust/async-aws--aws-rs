//! Credentials and the providers that find them: the configuration, a web
//! identity token, the shared ini files, the container and instance
//! metadata services, chained and cached.
//!
//! Upstream: async-aws/core src/Credentials/Credentials.php src/Credentials/CredentialProvider.php src/Credentials/NullProvider.php src/Credentials/CacheProvider.php src/Credentials/ChainProvider.php src/Credentials/ConfigurationProvider.php src/Credentials/DateFromResult.php src/Credentials/TokenFileLoader.php

mod container_provider;
mod ini_file_loader;
mod ini_file_provider;
mod instance_provider;
mod psr_cache_provider;
mod sso_cache_file_loader;
mod sso_token_provider;
mod symfony_cache_provider;
mod web_identity_provider;

use std::collections::HashMap;
use std::sync::Mutex;
use std::{any, error, fmt, fs, sync};

pub use container_provider::ContainerProvider;
pub use ini_file_loader::{
    IniFileLoader, KEY_ACCESS_KEY_ID, KEY_REGION, KEY_ROLE_ARN, KEY_ROLE_SESSION_NAME,
    KEY_SECRET_ACCESS_KEY, KEY_SESSION_TOKEN, KEY_SOURCE_PROFILE, KEY_SSO_ACCOUNT_ID,
    KEY_SSO_REGION, KEY_SSO_ROLE_NAME, KEY_SSO_SESSION, KEY_SSO_START_URL,
    KEY_WEB_IDENTITY_TOKEN_FILE, Profile, Profiles,
};
pub use ini_file_provider::IniFileProvider;
pub use instance_provider::InstanceProvider;
use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, json};
use php2rs_compatibility_tools::{hash, value};
use php2rs_php_fig_log::{ContextValue, NullLogger};
pub use psr_cache_provider::PsrCacheProvider;
pub use symfony_cache_provider::SymfonyCacheProvider;
pub use web_identity_provider::WebIdentityProvider;

use crate::configuration::{
    Configuration, OPTION_ACCESS_KEY_ID, OPTION_REGION, OPTION_ROLE_ARN, OPTION_ROLE_SESSION_NAME,
    OPTION_SECRET_ACCESS_KEY, OPTION_SESSION_TOKEN,
};
use crate::exception::{Error, Previous, Result};
use crate::result::ResultBase;
use crate::sts::{AssumeRoleRequest, StsClient};
use crate::{Shared, SharedHttpClient, SharedLogger, php};

/// `Credentials::EXPIRATION_DRIFT`: seconds taken off an expiration date.
const EXPIRATION_DRIFT: i64 = 30;

/// `Credentials`: an access key, its secret, a session token and when
/// they expire.
#[derive(Clone, PartialEq)]
pub struct Credentials {
    access_key_id: String,
    secret_key: String,
    session_token: Option<String>,
    expire_date: Option<DateTimeImmutable>,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("access_key_id", &self.access_key_id)
            .field(
                "expire_date",
                &self.expire_date.as_ref().map(|date| date.format("c")),
            )
            .finish_non_exhaustive()
    }
}

impl Credentials {
    /// `new Credentials($accessKeyId, $secretKey, $sessionToken,
    /// $expireDate)`.
    pub fn new(
        access_key_id: impl Into<String>,
        secret_key: impl Into<String>,
        session_token: Option<String>,
        expire_date: Option<DateTimeImmutable>,
    ) -> Self {
        Self {
            access_key_id: access_key_id.into(),
            secret_key: secret_key.into(),
            session_token,
            expire_date,
        }
    }

    /// `getAccessKeyId()`.
    #[must_use]
    pub fn get_access_key_id(&self) -> &str {
        &self.access_key_id
    }

    /// `getSecretKey()`.
    #[must_use]
    pub fn get_secret_key(&self) -> &str {
        &self.secret_key
    }

    /// `getSessionToken()`.
    #[must_use]
    pub fn get_session_token(&self) -> Option<&str> {
        self.session_token.as_deref()
    }

    /// `getExpireDate()`.
    #[must_use]
    pub const fn get_expire_date(&self) -> Option<&DateTimeImmutable> {
        self.expire_date.as_ref()
    }

    /// `isExpired()`.
    #[must_use]
    pub fn is_expired(&self) -> bool {
        self.expire_date
            .as_ref()
            .is_some_and(|expire| DateTimeImmutable::now() >= *expire)
    }

    /// `Credentials::adjustExpireDate($expireDate, $reference)`: the date,
    /// moved by the clock difference with the server's `reference` date,
    /// less 30 seconds.
    #[must_use]
    pub fn adjust_expire_date(
        expire_date: &DateTimeImmutable,
        reference: Option<&DateTimeImmutable>,
    ) -> DateTimeImmutable {
        let expire_date = reference.map_or_else(
            || expire_date.clone(),
            |reference| {
                let now = DateTimeImmutable::now();
                let shift = expire_date.get_timestamp() - reference.get_timestamp();
                now.set_timestamp(now.get_timestamp() + shift)
            },
        );
        expire_date.set_timestamp(expire_date.get_timestamp() - EXPIRATION_DRIFT)
    }
}

/// `CredentialProvider`.
pub trait CredentialProvider: Send + Sync {
    /// `getCredentials($configuration)`: `None` when the provider has none.
    fn get_credentials(&self, configuration: &Configuration) -> Result<Option<Credentials>>;
}

impl<P: CredentialProvider + ?Sized> CredentialProvider for Box<P> {
    fn get_credentials(&self, configuration: &Configuration) -> Result<Option<Credentials>> {
        (**self).get_credentials(configuration)
    }
}

impl<P: CredentialProvider + ?Sized> CredentialProvider for Shared<P> {
    fn get_credentials(&self, configuration: &Configuration) -> Result<Option<Credentials>> {
        (**self).get_credentials(configuration)
    }
}

impl CredentialProvider for Credentials {
    fn get_credentials(&self, _configuration: &Configuration) -> Result<Option<Credentials>> {
        Ok(if self.is_expired() {
            None
        } else {
            Some(self.clone())
        })
    }
}

/// `NullProvider`: no credentials, for unsigned requests.
#[derive(Debug, Clone, Copy, Default)]
pub struct NullProvider;

impl CredentialProvider for NullProvider {
    fn get_credentials(&self, _configuration: &Configuration) -> Result<Option<Credentials>> {
        Ok(None)
    }
}

/// `CacheProvider`: the decorated provider's credentials, per
/// configuration, until they expire.
pub struct CacheProvider {
    decorated: Box<dyn CredentialProvider>,
    cache: Mutex<HashMap<String, Option<Credentials>>>,
}

impl CacheProvider {
    /// `new CacheProvider($decorated)`.
    #[must_use]
    pub fn new(decorated: Box<dyn CredentialProvider>) -> Self {
        Self {
            decorated,
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// `reset()`.
    pub fn reset(&self) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.clear();
        }
    }
}

impl CredentialProvider for CacheProvider {
    fn get_credentials(&self, configuration: &Configuration) -> Result<Option<Credentials>> {
        let key = configuration.cache_key();
        let cached = self
            .cache
            .lock()
            .ok()
            .and_then(|cache| cache.get(&key).cloned());
        if let Some(cached) = cached
            && !cached.as_ref().is_some_and(Credentials::is_expired)
        {
            return Ok(cached);
        }
        let credentials = self.decorated.get_credentials(configuration)?;
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(key, credentials.clone());
        }
        Ok(credentials)
    }
}

/// `ChainProvider`: the first provider that has credentials, remembered
/// per configuration.
pub struct ChainProvider {
    providers: Vec<Box<dyn CredentialProvider>>,
    last_successful: Mutex<HashMap<String, Option<usize>>>,
}

impl ChainProvider {
    /// `new ChainProvider($providers)`.
    #[must_use]
    pub fn new(providers: Vec<Box<dyn CredentialProvider>>) -> Self {
        Self {
            providers,
            last_successful: Mutex::new(HashMap::new()),
        }
    }

    /// `reset()`.
    pub fn reset(&self) {
        if let Ok(mut last) = self.last_successful.lock() {
            last.clear();
        }
    }

    /// `ChainProvider::createDefaultChain($httpClient, $logger)`: the
    /// configuration, web identity, ini files, container and instance
    /// providers.
    pub fn create_default_chain(
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        let http_client = match http_client {
            Some(client) => client,
            None => crate::default_http_client()?,
        };
        let logger = logger.unwrap_or_else(|| crate::shared_logger(NullLogger));
        Ok(Self::new(vec![
            Box::new(ConfigurationProvider::new(None, None)),
            Box::new(WebIdentityProvider::new(
                Some(logger.clone()),
                None,
                Some(http_client.clone()),
            )),
            Box::new(IniFileProvider::new(
                Some(logger.clone()),
                None,
                Some(http_client.clone()),
            )),
            Box::new(ContainerProvider::new(
                Some(http_client.clone()),
                Some(logger.clone()),
                1.0,
            )),
            Box::new(InstanceProvider::new(
                Some(http_client),
                Some(logger),
                1.0,
                21600,
            )),
        ]))
    }
}

impl CredentialProvider for ChainProvider {
    fn get_credentials(&self, configuration: &Configuration) -> Result<Option<Credentials>> {
        let key = configuration.cache_key();
        let last = self
            .last_successful
            .lock()
            .ok()
            .and_then(|last| last.get(&key).copied());
        if let Some(last) = last {
            return last
                .and_then(|index| self.providers.get(index))
                .map_or(Ok(None), |provider| provider.get_credentials(configuration));
        }
        for (index, provider) in self.providers.iter().enumerate() {
            if let Some(credentials) = provider.get_credentials(configuration)? {
                if let Ok(mut last) = self.last_successful.lock() {
                    last.insert(key, Some(index));
                }
                return Ok(Some(credentials));
            }
        }
        if let Ok(mut last) = self.last_successful.lock() {
            last.insert(key, None);
        }
        Ok(None)
    }
}

/// `ConfigurationProvider`: the keys of the configuration, or the role
/// they assume when `roleArn` is set.
pub struct ConfigurationProvider {
    logger: SharedLogger,
    http_client: Option<SharedHttpClient>,
}

impl ConfigurationProvider {
    /// `new ConfigurationProvider($httpClient, $logger)`.
    #[must_use]
    pub fn new(http_client: Option<SharedHttpClient>, logger: Option<SharedLogger>) -> Self {
        Self {
            logger: logger.unwrap_or_else(|| crate::shared_logger(NullLogger)),
            http_client,
        }
    }

    fn get_credentials_from_role(
        &self,
        credentials: Credentials,
        region: &str,
        role_arn: &str,
        role_session_name: Option<&str>,
    ) -> Result<Option<Credentials>> {
        let role_session_name =
            role_session_name.map_or_else(|| php::uniqid_more_entropy("async-aws-"), str::to_owned);
        let mut options = PhpArray::new();
        options.insert(OPTION_REGION, region.into());
        let sts = StsClient::new(
            Configuration::create(&options)?,
            Some(Box::new(credentials)),
            self.http_client.clone(),
            None,
        )?;
        let result = sts.assume_role(&AssumeRoleRequest {
            role_arn: Some(role_arn.to_owned()),
            role_session_name: Some(role_session_name),
            ..AssumeRoleRequest::default()
        })?;
        let assumed = match result.get_credentials() {
            Ok(Some(assumed)) => assumed,
            Ok(None) => {
                let error = Error::runtime("The AssumeRole response does not contain credentials");
                self.warn_failed_role(&error);
                return Ok(None);
            }
            Err(error) => {
                self.warn_failed_role(&error);
                return Ok(None);
            }
        };
        let date = date_from_result(result.base())?;
        Ok(Some(Credentials::new(
            assumed.get_access_key_id(),
            assumed.get_secret_access_key(),
            Some(assumed.get_session_token().to_owned()),
            Some(Credentials::adjust_expire_date(
                assumed.get_expiration(),
                date.as_ref(),
            )),
        )))
    }

    fn warn_failed_role(&self, error: &Error) {
        self.logger.warning(
            "Failed to get credentials from assumed role: {exception}\".",
            vec![("exception".to_owned(), exception_context(error))],
        );
    }
}

impl CredentialProvider for ConfigurationProvider {
    fn get_credentials(&self, configuration: &Configuration) -> Result<Option<Credentials>> {
        let (Some(access_key_id), Some(secret)) = (
            configuration.value(OPTION_ACCESS_KEY_ID),
            configuration.value(OPTION_SECRET_ACCESS_KEY),
        ) else {
            return Ok(None);
        };
        let credentials = Credentials::new(
            access_key_id,
            secret,
            configuration.value(OPTION_SESSION_TOKEN).map(str::to_owned),
            None,
        );
        if let Some(role_arn) = configuration.value(OPTION_ROLE_ARN) {
            let region = configuration.value(OPTION_REGION).unwrap_or_default();
            return self.get_credentials_from_role(
                credentials,
                region,
                role_arn,
                configuration.value(OPTION_ROLE_SESSION_NAME),
            );
        }
        Ok(Some(credentials))
    }
}

/// An exception as a log context value.
pub(crate) fn exception_context(error: &Error) -> ContextValue {
    #[expect(
        clippy::disallowed_types,
        reason = "psr-log shares a thrown exception between the holders of the context"
    )]
    let shared: sync::Arc<dyn error::Error + Send + Sync> = sync::Arc::new(error.clone());
    ContextValue::Exception(shared)
}

/// An exception of the HTTP client as a log context value.
pub(crate) fn http_exception_context(error: &symfony_http_client::Exception) -> ContextValue {
    exception_context(&Error::Network {
        message: error.message().to_string_lossy().into_owned(),
        previous: Some(Previous::HttpClient(Box::new(error.clone()))),
    })
}

/// The credentials a metadata endpoint answers with (`ContainerProvider`
/// and `InstanceProvider`): `AccessKeyId`, `SecretAccessKey`, `Token` and
/// `Expiration`, adjusted by the `Date` header. With `instance`, the body
/// is read as `InstanceProvider::toArray()` does and its `Code` must be
/// `Success`.
pub(crate) fn metadata_credentials(
    client: &dyn symfony_http_client::HttpClientInterface,
    logger: &SharedLogger,
    method: &str,
    url: &str,
    options: PhpArray,
    instance: bool,
) -> Result<Option<Credentials>> {
    use symfony_http_client::{Exception as HttpError, Kind};

    let fetched = client.request(method, url.as_bytes(), options).and_then(|response| {
        let data = if instance {
            let content = response.get_content(true)?;
            if content.as_bytes().is_empty() {
                return Err(HttpError::transport("Response body is empty."));
            }
            match json::decode_assoc(content.as_bytes(), 512, true) {
                Ok(value::Value::Array(array)) => array,
                Ok(value) => {
                    return Err(HttpError::json(
                        format!(
                            "JSON content was expected to decode to an array, {} returned for \"{url}\".",
                            php_type(&value)
                        ),
                        0,
                    ));
                }
                Err(error) => return Err(HttpError::json(format!("{error} for \"{url}\"."), 0)),
            }
        } else {
            response.to_array(true)?
        };
        Ok((response, data))
    });
    let (response, data) = match fetched {
        Ok(fetched) => fetched,
        Err(error) => {
            let message = if matches!(error.kind(), Kind::Json) {
                "Failed to decode Credentials."
            } else {
                "Failed to fetch Profile from Instance Metadata."
            };
            logger.info(
                message,
                vec![("exception".to_owned(), http_exception_context(&error))],
            );
            return Ok(None);
        }
    };
    if instance && php::get_string(&data, "Code").as_deref() != Some("Success") {
        let code = php::get(&data, "Code").cloned().unwrap_or_default();
        logger.info(
            "Unexpected instance profile.",
            vec![("response_code".to_owned(), ContextValue::from(code))],
        );
        return Ok(None);
    }
    let headers = response.get_headers(false).map_err(Error::network)?;
    let server_date = php::header(&headers, "date")
        .map(|header| {
            DateTimeImmutable::new(&header, None).map_err(|error| Error::runtime(error.to_string()))
        })
        .transpose()?;
    let field = |name: &str| {
        php::get_string(&data, name)
            .ok_or_else(|| Error::unexpected_value(format!("The credentials have no \"{name}\".")))
    };
    let expiration = DateTimeImmutable::new(&field("Expiration")?, None)
        .map_err(|error| Error::runtime(error.to_string()))?;
    Ok(Some(Credentials::new(
        field("AccessKeyId")?,
        field("SecretAccessKey")?,
        Some(field("Token")?),
        Some(Credentials::adjust_expire_date(
            &expiration,
            server_date.as_ref(),
        )),
    )))
}

/// `gettype($value)`.
const fn php_type(value: &value::Value) -> &'static str {
    match value {
        value::Value::Null => "NULL",
        value::Value::Bool(_) => "boolean",
        value::Value::Int(_) => "integer",
        value::Value::Float(_) => "double",
        value::Value::String(_) => "string",
        value::Value::Array(_) => "array",
        value::Value::Object(_) => "object",
        value::Value::Resource(_) => "resource",
    }
}

/// `DateFromResult::getDateFromResult($result)`: the response's `Date`
/// header as a date.
pub fn date_from_result(result: &ResultBase) -> Result<Option<DateTimeImmutable>> {
    let headers = result
        .info()?
        .response
        .get_headers(false)
        .map_err(Error::network)?;
    php::header(&headers, "date")
        .map(|date| {
            DateTimeImmutable::new(&date, None).map_err(|error| Error::Runtime {
                message: error.to_string(),
                code: 0,
                previous: None,
            })
        })
        .transpose()
}

/// `TokenFileLoader::getTokenFileContent($tokenFile)`.
pub fn token_file_content(token_file: &str) -> Result<String> {
    fs::read(token_file)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|_| Error::runtime("Failed to read data"))
}

/// The key of the shared credential caches: the configuration, and the
/// class of the provider that finds the credentials.
fn shared_cache_key<P: ?Sized>(configuration: &Configuration) -> Vec<u8> {
    let identity = format!("{}|{}", configuration.cache_key(), any::type_name::<P>());
    let digest = hash::hash(b"sha1", identity.as_bytes(), hash::Output::Hex).unwrap_or_default();
    [b"AsyncAws.Credentials.", digest.as_bytes()].concat()
}

/// The credentials as the shared caches keep them.
fn to_cache_value(credentials: Option<&Credentials>) -> Value {
    let Some(credentials) = credentials else {
        return Value::Null;
    };
    let optional = |value: Option<&str>| value.map_or(Value::Null, Value::from);
    let mut array = PhpArray::new();
    array.insert("accessKeyId", credentials.get_access_key_id().into());
    array.insert("secretKey", credentials.get_secret_key().into());
    array.insert("sessionToken", optional(credentials.get_session_token()));
    let expire_date = credentials.get_expire_date();
    array.insert(
        "expireDate",
        expire_date.map_or(Value::Null, |date| Value::Int(date.get_timestamp())),
    );
    Value::Array(array)
}

/// The credentials of a cached value; `None` for what
/// [`to_cache_value`] did not write.
fn from_cache_value(value: &Value) -> Option<Credentials> {
    let Value::Array(array) = value else {
        return None;
    };
    let text = |name: &str| php::to_string(array.get(&Key::from(name))?);
    let expire_date = match array.get(&Key::from("expireDate")) {
        Some(Value::Int(timestamp)) => Some(DateTimeImmutable::now().set_timestamp(*timestamp)),
        _ => None,
    };
    Some(Credentials::new(
        text("accessKeyId")?,
        text("secretKey")?,
        text("sessionToken").filter(|token| !token.is_empty()),
        expire_date,
    ))
}
