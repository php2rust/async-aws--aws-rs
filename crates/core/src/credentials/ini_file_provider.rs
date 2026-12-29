//! `IniFileProvider`: the keys of a profile of the shared ini files, the
//! role it assumes from a source profile, or the role of a single sign-on
//! (SSO) session.
//!
//! Upstream: async-aws/core src/Credentials/IniFileProvider.php

use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::value;
use php2rs_compatibility_tools::value::PhpArray;
use php2rs_php_fig_log::{ContextValue, NullLogger};

use super::sso_cache_file_loader::load_access_token;
use super::sso_token_provider::SsoTokenProvider;
use super::{
    CredentialProvider, Credentials, IniFileLoader, KEY_ACCESS_KEY_ID, KEY_REGION, KEY_ROLE_ARN,
    KEY_ROLE_SESSION_NAME, KEY_SECRET_ACCESS_KEY, KEY_SESSION_TOKEN, KEY_SOURCE_PROFILE,
    KEY_SSO_ACCOUNT_ID, KEY_SSO_REGION, KEY_SSO_ROLE_NAME, KEY_SSO_SESSION, KEY_SSO_START_URL,
    NullProvider, Profile, Profiles, date_from_result, exception_context,
};
use crate::configuration::{
    Configuration, OPTION_PROFILE, OPTION_REGION, OPTION_SHARED_CONFIG_FILE,
    OPTION_SHARED_CREDENTIALS_FILE,
};
use crate::exception::{Error, Result};
use crate::sso::SsoClient;
use crate::sso::input::GetRoleCredentialsRequest;
use crate::sso::result::GetRoleCredentialsResponse;
use crate::sts::{AssumeRoleRequest, StsClient};
use crate::{SharedHttpClient, SharedLogger, php};

/// `IniFileProvider`.
pub struct IniFileProvider {
    ini_file_loader: IniFileLoader,
    logger: SharedLogger,
    http_client: Option<SharedHttpClient>,
}

impl IniFileProvider {
    /// `new IniFileProvider($logger, $iniFileLoader, $httpClient)`.
    #[must_use]
    pub fn new(
        logger: Option<SharedLogger>,
        ini_file_loader: Option<IniFileLoader>,
        http_client: Option<SharedHttpClient>,
    ) -> Self {
        let logger = logger.unwrap_or_else(|| crate::shared_logger(NullLogger));
        Self {
            ini_file_loader: ini_file_loader
                .unwrap_or_else(|| IniFileLoader::new(Some(logger.clone()))),
            logger,
            http_client,
        }
    }

    fn profile_context(profile: &str) -> Vec<(String, ContextValue)> {
        vec![("profile".to_owned(), ContextValue::from(profile))]
    }

    #[expect(
        clippy::literal_string_with_formatting_args,
        reason = "PSR-3 log message placeholders, filled from the context"
    )]
    fn get_credentials_from_profile(
        &self,
        profiles: &Profiles,
        profile: &str,
        mut circular: Vec<String>,
    ) -> Result<Option<Credentials>> {
        if circular.iter().any(|seen| seen == profile) {
            let previous = value::Value::Array(PhpArray::list(
                circular.iter().map(|name| name.as_str().into()),
            ));
            self.logger.warning(
                "Circular reference detected when loading \"{profile}\". Already loaded {previous_profiles}",
                vec![
                    ("profile".to_owned(), ContextValue::from(profile)),
                    ("previous_profiles".to_owned(), ContextValue::from(previous)),
                ],
            );
            return Ok(None);
        }
        circular.push(profile.to_owned());
        let Some(data) = profiles.get(profile) else {
            self.logger.warning(
                "Profile \"{profile}\" not found.",
                Self::profile_context(profile),
            );
            return Ok(None);
        };
        if let (Some(key), Some(secret)) =
            (data.get(KEY_ACCESS_KEY_ID), data.get(KEY_SECRET_ACCESS_KEY))
        {
            return Ok(Some(Credentials::new(
                key,
                secret,
                data.get(KEY_SESSION_TOKEN).cloned(),
                None,
            )));
        }
        if data.contains_key(KEY_ROLE_ARN) {
            return self.get_credentials_from_role(profiles, data, profile, circular);
        }
        if data.contains_key(KEY_SSO_SESSION) {
            return self.get_credentials_from_sso_session(profiles, data, profile);
        }
        if data.contains_key(KEY_SSO_START_URL) {
            return self.get_credentials_from_legacy_sso(data, profile);
        }
        self.logger.info(
            "No credentials found for profile \"{profile}\".",
            Self::profile_context(profile),
        );
        Ok(None)
    }

    #[expect(
        clippy::literal_string_with_formatting_args,
        reason = "PSR-3 log message placeholders, filled from the context"
    )]
    fn get_credentials_from_role(
        &self,
        profiles: &Profiles,
        data: &Profile,
        profile: &str,
        circular: Vec<String>,
    ) -> Result<Option<Credentials>> {
        let role_arn = data.get(KEY_ROLE_ARN).cloned().unwrap_or_default();
        let role_session_name = data
            .get(KEY_ROLE_SESSION_NAME)
            .cloned()
            .unwrap_or_else(|| php::uniqid_more_entropy("async-aws-"));
        let Some(source_profile) = data.get(KEY_SOURCE_PROFILE) else {
            self.logger.warning(
                "The source profile is not defined in Role \"{profile}\".",
                Self::profile_context(profile),
            );
            return Ok(None);
        };
        let Some(source_credentials) =
            self.get_credentials_from_profile(profiles, source_profile, circular)?
        else {
            self.logger.warning(
                "The source profile \"{profile}\" does not contains valid credentials.",
                Self::profile_context(profile),
            );
            return Ok(None);
        };
        let mut options = PhpArray::new();
        if let Some(region) = profiles
            .get(source_profile)
            .and_then(|source| source.get(KEY_REGION))
        {
            options.insert(OPTION_REGION, region.as_str().into());
        }
        let sts = StsClient::new(
            Configuration::create(&options)?,
            Some(Box::new(source_credentials)),
            self.http_client.clone(),
            None,
        )?;
        let result = sts.assume_role(&AssumeRoleRequest {
            role_arn: Some(role_arn),
            role_session_name: Some(role_session_name),
            ..AssumeRoleRequest::default()
        })?;
        let assumed = match result.get_credentials() {
            Ok(Some(assumed)) => assumed,
            Ok(None) => {
                self.warn_failed_role(
                    profile,
                    &Error::runtime("The AssumeRole response does not contains credentials"),
                );
                return Ok(None);
            }
            Err(error) => {
                self.warn_failed_role(profile, &error);
                return Ok(None);
            }
        };
        let server_date = date_from_result(result.base())?;
        Ok(Some(Credentials::new(
            assumed.get_access_key_id(),
            assumed.get_secret_access_key(),
            Some(assumed.get_session_token().to_owned()),
            Some(Credentials::adjust_expire_date(
                assumed.get_expiration(),
                server_date.as_ref(),
            )),
        )))
    }

    #[expect(
        clippy::literal_string_with_formatting_args,
        reason = "PSR-3 log message placeholders, filled from the context"
    )]
    fn get_credentials_from_sso_session(
        &self,
        profiles: &Profiles,
        data: &Profile,
        profile: &str,
    ) -> Result<Option<Credentials>> {
        let session_name = data.get(KEY_SSO_SESSION).map_or("", String::as_str);
        let session_context = || ("session".to_owned(), ContextValue::from(session_name));
        let Some(session) = profiles.get(&format!("sso-session {session_name}")) else {
            let mut context = Self::profile_context(profile);
            context.push(session_context());
            self.logger.warning(
                "Profile \"{profile}\" refers to a the \"{session}\" sso-session that is not present in the configuration file.",
                context,
            );
            return Ok(None);
        };
        let (Some(_), Some(region)) = (session.get(KEY_SSO_START_URL), session.get(KEY_SSO_REGION))
        else {
            self.logger.warning(
                "SSO Session \"{session}\" does not contains required SSO config.",
                vec![session_context()],
            );
            return Ok(None);
        };
        let provider = SsoTokenProvider {
            http_client: self.http_client.as_ref(),
            logger: &self.logger,
        };
        let Some(token) = provider.get_token(session_name, session)? else {
            return Ok(None);
        };
        self.get_credentials_from_sso_token(data, region, profile, token)
    }

    #[expect(
        clippy::literal_string_with_formatting_args,
        reason = "PSR-3 log message placeholders, filled from the context"
    )]
    fn get_credentials_from_legacy_sso(
        &self,
        data: &Profile,
        profile: &str,
    ) -> Result<Option<Credentials>> {
        let (Some(start_url), Some(region), Some(_), Some(_)) = (
            data.get(KEY_SSO_START_URL),
            data.get(KEY_SSO_REGION),
            data.get(KEY_SSO_ACCOUNT_ID),
            data.get(KEY_SSO_ROLE_NAME),
        ) else {
            self.logger.warning(
                "Profile \"{profile}\" does not contains required legacy SSO config.",
                Self::profile_context(profile),
            );
            return Ok(None);
        };
        let Some(token) = load_access_token(&self.logger, start_url)? else {
            return Ok(None);
        };
        self.get_credentials_from_sso_token(data, region, profile, token)
    }

    #[expect(
        clippy::literal_string_with_formatting_args,
        reason = "PSR-3 log message placeholders, filled from the context"
    )]
    fn get_credentials_from_sso_token(
        &self,
        data: &Profile,
        region: &str,
        profile: &str,
        access_token: String,
    ) -> Result<Option<Credentials>> {
        let mut options = PhpArray::new();
        options.insert(OPTION_REGION, region.into());
        // No credentials: the request has a token
        let client = SsoClient::new(
            Configuration::create(&options)?,
            Some(Box::new(NullProvider)),
            self.http_client.clone(),
            None,
        )?;
        let result = client.get_role_credentials(&GetRoleCredentialsRequest {
            access_token: Some(access_token),
            account_id: data.get(KEY_SSO_ACCOUNT_ID).cloned(),
            role_name: data.get(KEY_SSO_ROLE_NAME).cloned(),
            ..GetRoleCredentialsRequest::default()
        })?;
        match role_credentials(&result) {
            Ok(credentials) => Ok(Some(credentials)),
            Err(error) => {
                self.logger.warning(
                    "Failed to get credentials from role credentials in profile \"{profile}: {exception}\".",
                    vec![
                        ("profile".to_owned(), ContextValue::from(profile)),
                        ("exception".to_owned(), exception_context(&error)),
                    ],
                );
                Ok(None)
            }
        }
    }

    #[expect(
        clippy::literal_string_with_formatting_args,
        reason = "PSR-3 log message placeholders, filled from the context"
    )]
    fn warn_failed_role(&self, profile: &str, error: &Error) {
        self.logger.warning(
            "Failed to get credentials from assumed role in profile \"{profile}: {exception}\".",
            vec![
                ("profile".to_owned(), ContextValue::from(profile)),
                ("exception".to_owned(), exception_context(error)),
            ],
        );
    }
}

/// The keys of a `GetRoleCredentials` response, which has to have them all.
/// As in PHP, the expiration is read as seconds.
fn role_credentials(result: &GetRoleCredentialsResponse) -> Result<Credentials> {
    let missing = |field: &str| {
        Error::runtime(format!(
            "The RoleCredentials response does not contain {field}"
        ))
    };
    let credentials = result.get_role_credentials()?.ok_or_else(|| {
        Error::runtime("The RoleCredentials response does not contains credentials")
    })?;
    let key = credentials.access_key_id;
    let key = key.ok_or_else(|| missing("an accessKeyId"))?;
    let secret = credentials.secret_access_key;
    let secret = secret.ok_or_else(|| missing("a secretAccessKey"))?;
    let token = credentials.session_token;
    let token = token.ok_or_else(|| missing("a sessionToken"))?;
    let expiration = credentials.expiration;
    let expiration = expiration.ok_or_else(|| missing("an expiration"))?;
    let expiration = DateTimeImmutable::now().set_timestamp(expiration);
    Ok(Credentials::new(key, secret, Some(token), Some(expiration)))
}

impl CredentialProvider for IniFileProvider {
    fn get_credentials(&self, configuration: &Configuration) -> Result<Option<Credentials>> {
        let profiles = self.ini_file_loader.load_profiles(&[
            configuration
                .value(OPTION_SHARED_CREDENTIALS_FILE)
                .unwrap_or_default(),
            configuration
                .value(OPTION_SHARED_CONFIG_FILE)
                .unwrap_or_default(),
        ]);
        if profiles.is_empty() {
            return Ok(None);
        }
        let profile = configuration.value(OPTION_PROFILE).unwrap_or_default();
        self.get_credentials_from_profile(&profiles, profile, Vec::new())
    }
}
