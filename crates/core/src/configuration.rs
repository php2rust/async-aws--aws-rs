//! `Configuration`: a client's options, from the array the caller gives,
//! the `AWS_*` environment variables and the region of the shared config
//! files.
//!
//! Upstream: async-aws/core src/Configuration.php

use php2rs_compatibility_tools::value::{PhpArray, Value};

use crate::credentials::IniFileLoader;
use crate::env_var;
use crate::exception::{Error, Result};

/// `Configuration::DEFAULT_REGION`.
pub const DEFAULT_REGION: &str = "us-east-1";
/// `Configuration::OPTION_REGION`.
pub const OPTION_REGION: &str = "region";
/// `Configuration::OPTION_DEBUG`.
pub const OPTION_DEBUG: &str = "debug";
/// `Configuration::OPTION_PROFILE`.
pub const OPTION_PROFILE: &str = "profile";
/// `Configuration::OPTION_ACCESS_KEY_ID`.
pub const OPTION_ACCESS_KEY_ID: &str = "accessKeyId";
/// `Configuration::OPTION_SECRET_ACCESS_KEY`.
pub const OPTION_SECRET_ACCESS_KEY: &str = "accessKeySecret";
/// `Configuration::OPTION_SESSION_TOKEN`.
pub const OPTION_SESSION_TOKEN: &str = "sessionToken";
/// `Configuration::OPTION_SHARED_CREDENTIALS_FILE`.
pub const OPTION_SHARED_CREDENTIALS_FILE: &str = "sharedCredentialsFile";
/// `Configuration::OPTION_SHARED_CONFIG_FILE`.
pub const OPTION_SHARED_CONFIG_FILE: &str = "sharedConfigFile";
/// `Configuration::OPTION_ENDPOINT`.
pub const OPTION_ENDPOINT: &str = "endpoint";
/// `Configuration::OPTION_ROLE_ARN`.
pub const OPTION_ROLE_ARN: &str = "roleArn";
/// `Configuration::OPTION_WEB_IDENTITY_TOKEN_FILE`.
pub const OPTION_WEB_IDENTITY_TOKEN_FILE: &str = "webIdentityTokenFile";
/// `Configuration::OPTION_ROLE_SESSION_NAME`.
pub const OPTION_ROLE_SESSION_NAME: &str = "roleSessionName";
/// `Configuration::OPTION_CONTAINER_CREDENTIALS_RELATIVE_URI`.
pub const OPTION_CONTAINER_CREDENTIALS_RELATIVE_URI: &str = "containerCredentialsRelativeUri";
/// `Configuration::OPTION_ENDPOINT_DISCOVERY_ENABLED`.
pub const OPTION_ENDPOINT_DISCOVERY_ENABLED: &str = "endpointDiscoveryEnabled";
/// `Configuration::OPTION_POD_IDENTITY_CREDENTIALS_FULL_URI`.
pub const OPTION_POD_IDENTITY_CREDENTIALS_FULL_URI: &str = "podIdentityCredentialsFullUri";
/// `Configuration::OPTION_POD_IDENTITY_AUTHORIZATION_TOKEN_FILE`.
pub const OPTION_POD_IDENTITY_AUTHORIZATION_TOKEN_FILE: &str = "podIdentityAuthorizationTokenFile";
/// `Configuration::OPTION_PATH_STYLE_ENDPOINT`.
pub const OPTION_PATH_STYLE_ENDPOINT: &str = "pathStyleEndpoint";
/// `Configuration::OPTION_SEND_CHUNKED_BODY`.
pub const OPTION_SEND_CHUNKED_BODY: &str = "sendChunkedBody";

/// `AVAILABLE_OPTIONS`, in upstream's order.
const AVAILABLE_OPTIONS: [&str; 18] = [
    OPTION_REGION,
    OPTION_DEBUG,
    OPTION_PROFILE,
    OPTION_ACCESS_KEY_ID,
    OPTION_SECRET_ACCESS_KEY,
    OPTION_SESSION_TOKEN,
    OPTION_SHARED_CREDENTIALS_FILE,
    OPTION_SHARED_CONFIG_FILE,
    OPTION_ENDPOINT,
    OPTION_ROLE_ARN,
    OPTION_WEB_IDENTITY_TOKEN_FILE,
    OPTION_ROLE_SESSION_NAME,
    OPTION_CONTAINER_CREDENTIALS_RELATIVE_URI,
    OPTION_ENDPOINT_DISCOVERY_ENABLED,
    OPTION_PATH_STYLE_ENDPOINT,
    OPTION_SEND_CHUNKED_BODY,
    OPTION_POD_IDENTITY_CREDENTIALS_FULL_URI,
    OPTION_POD_IDENTITY_AUTHORIZATION_TOKEN_FILE,
];

/// `FALLBACK_OPTIONS`: groups of options and the environment variables
/// each one falls back to; a group is read only when the caller gave
/// none of its options.
const FALLBACK_OPTIONS: &[&[(&str, &[&str])]] = &[
    &[(OPTION_REGION, &["AWS_REGION", "AWS_DEFAULT_REGION"])],
    &[(OPTION_PROFILE, &["AWS_PROFILE", "AWS_DEFAULT_PROFILE"])],
    &[
        (
            OPTION_ACCESS_KEY_ID,
            &["AWS_ACCESS_KEY_ID", "AWS_ACCESS_KEY"],
        ),
        (
            OPTION_SECRET_ACCESS_KEY,
            &["AWS_SECRET_ACCESS_KEY", "AWS_SECRET_KEY"],
        ),
        (OPTION_SESSION_TOKEN, &["AWS_SESSION_TOKEN"]),
    ],
    &[(
        OPTION_SHARED_CREDENTIALS_FILE,
        &["AWS_SHARED_CREDENTIALS_FILE"],
    )],
    &[(OPTION_SHARED_CONFIG_FILE, &["AWS_CONFIG_FILE"])],
    &[(OPTION_ENDPOINT, &["AWS_ENDPOINT_URL"])],
    &[
        (OPTION_ROLE_ARN, &["AWS_ROLE_ARN"]),
        (
            OPTION_WEB_IDENTITY_TOKEN_FILE,
            &["AWS_WEB_IDENTITY_TOKEN_FILE"],
        ),
        (OPTION_ROLE_SESSION_NAME, &["AWS_ROLE_SESSION_NAME"]),
    ],
    &[(
        OPTION_CONTAINER_CREDENTIALS_RELATIVE_URI,
        &["AWS_CONTAINER_CREDENTIALS_RELATIVE_URI"],
    )],
    &[(
        OPTION_ENDPOINT_DISCOVERY_ENABLED,
        &[
            "AWS_ENDPOINT_DISCOVERY_ENABLED",
            "AWS_ENABLE_ENDPOINT_DISCOVERY",
        ],
    )],
    &[(
        OPTION_POD_IDENTITY_CREDENTIALS_FULL_URI,
        &["AWS_CONTAINER_CREDENTIALS_FULL_URI"],
    )],
    &[(
        OPTION_POD_IDENTITY_AUTHORIZATION_TOKEN_FILE,
        &["AWS_CONTAINER_AUTHORIZATION_TOKEN_FILE"],
    )],
];

/// `DEFAULT_OPTIONS`.
const DEFAULT_OPTIONS: [(&str, &str); 9] = [
    (OPTION_REGION, DEFAULT_REGION),
    (OPTION_DEBUG, "false"),
    (OPTION_PROFILE, "default"),
    (OPTION_SHARED_CREDENTIALS_FILE, "~/.aws/credentials"),
    (OPTION_SHARED_CONFIG_FILE, "~/.aws/config"),
    (OPTION_ENDPOINT, "https://%service%.%region%.amazonaws.com"),
    (OPTION_PATH_STYLE_ENDPOINT, "false"),
    (OPTION_SEND_CHUNKED_BODY, "false"),
    (OPTION_ENDPOINT_DISCOVERY_ENABLED, "false"),
];

/// Options as `create()` works on them: names in order, null kept.
type Options = Vec<(String, Option<String>)>;

fn set(options: &mut Options, name: &str, value: Option<String>) {
    if let Some(entry) = options.iter_mut().find(|(key, _)| key == name) {
        entry.1 = value;
    } else {
        options.push((name.to_owned(), value));
    }
}

fn is_set(options: &Options, name: &str) -> bool {
    options
        .iter()
        .any(|(key, value)| key == name && value.is_some())
}

/// `Configuration`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Configuration {
    data: Options,
    user_data: Vec<String>,
}

impl Configuration {
    /// `Configuration::create($options)`: every value cast to a string.
    pub fn create(options: &PhpArray) -> Result<Self> {
        let invalid: Vec<String> = options
            .keys()
            .map(|key| String::from_utf8_lossy(&key.bytes()).into_owned())
            .filter(|key| !Self::option_exists(key))
            .collect();
        if !invalid.is_empty() {
            return Err(Error::invalid_argument(format!(
                "Invalid option(s) \"{}\" passed to \"AsyncAws\\Core\\Configuration::AsyncAws\\Core\\Configuration::create\". ",
                invalid.join("\", \"")
            )));
        }
        let options: Options = options
            .iter()
            .map(|(key, value)| {
                let value = match value {
                    Value::Null => None,
                    value => Some(
                        value
                            .to_php_string()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                    ),
                };
                (String::from_utf8_lossy(&key.bytes()).into_owned(), value)
            })
            .collect();
        Ok(Self::create_from(options))
    }

    /// `Configuration::create()` with string options, as a Rust caller
    /// builds them: `None` is PHP's null.
    #[must_use]
    pub fn from_options<'a>(options: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) -> Self {
        Self::create_from(
            options
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value.map(str::to_owned)))
                .collect(),
        )
    }

    fn create_from(options: Options) -> Self {
        let mut configuration = Self::default();
        let options = Self::parse_environment_variables(options);
        configuration.populate(options);
        let ini_options = configuration.parse_ini_files();
        configuration.populate(ini_options);
        configuration
    }

    /// `Configuration::optionExists($optionName)`.
    #[must_use]
    pub fn option_exists(name: &str) -> bool {
        AVAILABLE_OPTIONS.contains(&name)
    }

    fn check(name: &str, method: &str) -> Result<()> {
        if Self::option_exists(name) {
            Ok(())
        } else {
            Err(Error::invalid_argument(format!(
                "Invalid option \"{name}\" passed to \"AsyncAws\\Core\\Configuration::AsyncAws\\Core\\Configuration::{method}\". "
            )))
        }
    }

    /// `get($name)`.
    pub fn get(&self, name: &str) -> Result<Option<&str>> {
        Self::check(name, "get")?;
        Ok(self.value(name))
    }

    /// `get()` for a known option name: its value, `None` for null.
    #[must_use]
    pub fn value(&self, name: &str) -> Option<&str> {
        self.data
            .iter()
            .find(|(key, _)| key == name)
            .and_then(|(_, value)| value.as_deref())
    }

    /// `has($name)`.
    pub fn has(&self, name: &str) -> Result<bool> {
        Self::check(name, "has")?;
        Ok(self.value(name).is_some())
    }

    /// `isDefault($name)`.
    pub fn is_default(&self, name: &str) -> Result<bool> {
        Self::check(name, "isDefault")?;
        Ok(self.default_option(name))
    }

    /// `isDefault()` for a known option name.
    #[must_use]
    pub fn default_option(&self, name: &str) -> bool {
        !self.user_data.iter().any(|key| key == name)
    }

    fn parse_environment_variables(mut options: Options) -> Options {
        for group in FALLBACK_OPTIONS {
            if group.iter().any(|(option, _)| is_set(&options, option)) {
                continue;
            }
            for (option, names) in *group {
                for name in *names {
                    if let Some(value) = env_var::get(name).filter(|value| !value.is_empty()) {
                        set(&mut options, option, Some(value));
                        break;
                    }
                }
            }
        }
        options
    }

    fn parse_ini_files(&self) -> Options {
        let mut options = Options::new();
        if !self.default_option(OPTION_REGION) {
            return options;
        }
        let files = [
            self.value(OPTION_SHARED_CREDENTIALS_FILE)
                .unwrap_or_default(),
            self.value(OPTION_SHARED_CONFIG_FILE).unwrap_or_default(),
        ];
        let profiles = IniFileLoader::new(None).load_profiles(&files);
        if profiles.is_empty() {
            return options;
        }
        let profile = self.value(OPTION_PROFILE).unwrap_or_default();
        if let Some(region) = profiles
            .get(profile)
            .and_then(|data| data.get(OPTION_REGION))
        {
            options.push((OPTION_REGION.to_owned(), Some(region.clone())));
        }
        options
    }

    fn populate(&mut self, mut options: Options) {
        for (key, value) in &options {
            if value.is_some() && !self.user_data.contains(key) {
                self.user_data.push(key.clone());
            }
        }
        if self.data.is_empty() {
            for (trigger, default) in DEFAULT_OPTIONS {
                if !is_set(&options, trigger) {
                    set(&mut options, trigger, Some(default.to_owned()));
                }
            }
        }
        for (key, value) in options {
            set(&mut self.data, &key, value);
        }
    }

    /// `sha1(serialize($configuration))` as the credential caches use it:
    /// a key equal for equal configurations.
    #[must_use]
    pub fn cache_key(&self) -> String {
        format!("{:?}|{:?}", self.data, self.user_data)
    }
}
