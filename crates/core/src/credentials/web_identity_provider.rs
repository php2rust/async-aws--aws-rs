//! `WebIdentityProvider`: the role a web identity token file assumes,
//! from the configuration or from the profile of the shared ini files.
//!
//! Upstream: async-aws/core src/Credentials/WebIdentityProvider.php

use php2rs_compatibility_tools::value;
use php2rs_compatibility_tools::value::{PhpArray, string};
use php2rs_php_fig_log::{ContextValue, NullLogger};

use super::{
    CredentialProvider, Credentials, IniFileLoader, KEY_REGION, KEY_ROLE_ARN,
    KEY_ROLE_SESSION_NAME, KEY_WEB_IDENTITY_TOKEN_FILE, NullProvider, date_from_result,
    exception_context, token_file_content,
};
use crate::configuration::{
    Configuration, OPTION_PROFILE, OPTION_REGION, OPTION_ROLE_ARN, OPTION_ROLE_SESSION_NAME,
    OPTION_SHARED_CONFIG_FILE, OPTION_SHARED_CREDENTIALS_FILE, OPTION_WEB_IDENTITY_TOKEN_FILE,
};
use crate::exception::{Error, Result};
use crate::sts::{AssumeRoleWithWebIdentityRequest, StsClient};
use crate::{SharedHttpClient, SharedLogger, php};

/// `WebIdentityProvider`.
pub struct WebIdentityProvider {
    ini_file_loader: IniFileLoader,
    logger: SharedLogger,
    http_client: Option<SharedHttpClient>,
}

impl WebIdentityProvider {
    /// `new WebIdentityProvider($logger, $iniFileLoader, $httpClient)`.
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

    fn get_credentials_from_role(
        &self,
        role_arn: &str,
        token_file: &str,
        session_name: Option<&str>,
        region: Option<&str>,
    ) -> Result<Option<Credentials>> {
        let session_name =
            session_name.map_or_else(|| php::uniqid_more_entropy("async-aws-"), str::to_owned);
        let bytes = token_file.as_bytes();
        let absolute = bytes.first() == Some(&b'/')
            || bytes.first() == Some(&b'\\')
            || (bytes.len() >= 2
                && (bytes[0].is_ascii_alphanumeric() || bytes[0] == b'_')
                && bytes[1] == b':');
        let token_context = || vec![("tokenFile".to_owned(), ContextValue::from(token_file))];
        if !absolute {
            self.logger.warning(
                "WebIdentityTokenFile \"{tokenFile}\" must be an absolute path.",
                token_context(),
            );
        }
        let token = match token_file_content(token_file) {
            Ok(token) => token,
            Err(error) => {
                let mut context = token_context();
                context.push(("exception".to_owned(), exception_context(&error)));
                self.logger.warning(
                    "\"Error reading WebIdentityTokenFile \"{tokenFile}.",
                    context,
                );
                return Ok(None);
            }
        };
        let mut options = PhpArray::new();
        options.insert(OPTION_REGION, region.map_or(value::Value::Null, Into::into));
        let sts = StsClient::new(
            Configuration::create(&options)?,
            Some(Box::new(NullProvider)),
            self.http_client.clone(),
            None,
        )?;
        let result = sts.assume_role_with_web_identity(&AssumeRoleWithWebIdentityRequest {
            role_arn: Some(role_arn.to_owned()),
            role_session_name: Some(session_name),
            web_identity_token: Some(token),
            ..AssumeRoleWithWebIdentityRequest::default()
        })?;
        let assumed = match result.get_credentials() {
            Ok(Some(assumed)) => assumed,
            Ok(None) => {
                self.warn_failed_role(&Error::runtime(
                    "The AssumeRoleWithWebIdentity response does not contains credentials",
                ));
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

impl CredentialProvider for WebIdentityProvider {
    #[expect(
        clippy::literal_string_with_formatting_args,
        reason = "PSR-3 log message placeholders, filled from the context"
    )]
    fn get_credentials(&self, configuration: &Configuration) -> Result<Option<Credentials>> {
        let role_arn = configuration
            .value(OPTION_ROLE_ARN)
            .filter(|value| string::truthy(value.as_bytes()));
        let token_file = configuration
            .value(OPTION_WEB_IDENTITY_TOKEN_FILE)
            .filter(|value| string::truthy(value.as_bytes()));
        if let (Some(role_arn), Some(token_file)) = (role_arn, token_file) {
            return self.get_credentials_from_role(
                role_arn,
                token_file,
                configuration.value(OPTION_ROLE_SESSION_NAME),
                configuration.value(OPTION_REGION),
            );
        }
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
        let Some(data) = profiles.get(profile) else {
            self.logger.warning(
                "Profile \"{profile}\" not found.",
                vec![("profile".to_owned(), ContextValue::from(profile))],
            );
            return Ok(None);
        };
        if let (Some(role_arn), Some(token_file)) = (
            data.get(KEY_ROLE_ARN),
            data.get(KEY_WEB_IDENTITY_TOKEN_FILE),
        ) {
            let region = data
                .get(KEY_REGION)
                .map(String::as_str)
                .or_else(|| configuration.value(OPTION_REGION));
            return self.get_credentials_from_role(
                role_arn,
                token_file,
                data.get(KEY_ROLE_SESSION_NAME).map(String::as_str),
                region,
            );
        }
        Ok(None)
    }
}
