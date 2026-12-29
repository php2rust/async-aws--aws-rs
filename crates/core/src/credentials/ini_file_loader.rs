//! `IniFileLoader`: the profiles of the shared credentials and config
//! files (`~/.aws/credentials`, `~/.aws/config`).
//!
//! Upstream: async-aws/core src/Credentials/IniFileLoader.php

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use php2rs_compatibility_tools::value::{Value, string};
use php2rs_php_fig_log::{ContextValue, NullLogger};

use crate::{SharedLogger, env_var, ini};

/// `IniFileLoader::KEY_REGION`.
pub const KEY_REGION: &str = "region";
/// `IniFileLoader::KEY_ACCESS_KEY_ID`.
pub const KEY_ACCESS_KEY_ID: &str = "aws_access_key_id";
/// `IniFileLoader::KEY_SECRET_ACCESS_KEY`.
pub const KEY_SECRET_ACCESS_KEY: &str = "aws_secret_access_key";
/// `IniFileLoader::KEY_SESSION_TOKEN`.
pub const KEY_SESSION_TOKEN: &str = "aws_session_token";
/// `IniFileLoader::KEY_ROLE_ARN`.
pub const KEY_ROLE_ARN: &str = "role_arn";
/// `IniFileLoader::KEY_ROLE_SESSION_NAME`.
pub const KEY_ROLE_SESSION_NAME: &str = "role_session_name";
/// `IniFileLoader::KEY_SOURCE_PROFILE`.
pub const KEY_SOURCE_PROFILE: &str = "source_profile";
/// `IniFileLoader::KEY_WEB_IDENTITY_TOKEN_FILE`.
pub const KEY_WEB_IDENTITY_TOKEN_FILE: &str = "web_identity_token_file";
/// `IniFileLoader::KEY_SSO_SESSION`.
pub const KEY_SSO_SESSION: &str = "sso_session";
/// `IniFileLoader::KEY_SSO_START_URL`.
pub const KEY_SSO_START_URL: &str = "sso_start_url";
/// `IniFileLoader::KEY_SSO_REGION`.
pub const KEY_SSO_REGION: &str = "sso_region";
/// `IniFileLoader::KEY_SSO_ACCOUNT_ID`.
pub const KEY_SSO_ACCOUNT_ID: &str = "sso_account_id";
/// `IniFileLoader::KEY_SSO_ROLE_NAME`.
pub const KEY_SSO_ROLE_NAME: &str = "sso_role_name";

/// A profile's settings.
pub type Profile = HashMap<String, String>;

/// The profiles by name (`profile ` prefixes removed).
pub type Profiles = HashMap<String, Profile>;

/// `IniFileLoader`.
#[derive(Clone)]
pub struct IniFileLoader {
    logger: SharedLogger,
}

impl IniFileLoader {
    /// `new IniFileLoader($logger)`.
    #[must_use]
    pub fn new(logger: Option<SharedLogger>) -> Self {
        Self {
            logger: logger.unwrap_or_else(|| crate::shared_logger(NullLogger)),
        }
    }

    /// `loadProfiles($filepaths)`: the profiles of the readable files; a
    /// setting of an earlier file wins.
    #[must_use]
    pub fn load_profiles(&self, filepaths: &[&str]) -> Profiles {
        let mut profiles = Profiles::new();
        let mut home_dir: Option<String> = None;
        for filepath in filepaths {
            if filepath.is_empty() {
                continue;
            }
            let filepath = filepath.strip_prefix('~').map_or_else(
                || (*filepath).to_owned(),
                |rest| format!("{}{rest}", home_dir.get_or_insert_with(Self::home_dir)),
            );
            if !Path::new(&filepath).is_file() {
                continue;
            }
            for (name, profile) in self.parse_ini_file(&filepath) {
                let name = name
                    .strip_prefix("profile ")
                    .map_or_else(|| name.clone(), str::to_owned);
                let entry = profiles.entry(name).or_default();
                for (key, value) in profile {
                    entry.entry(key).or_insert(value);
                }
            }
        }
        profiles
    }

    /// `getHomeDir()`.
    pub(super) fn home_dir() -> String {
        if let Some(home) = env_var::get("HOME") {
            return home;
        }
        match (env_var::get("HOMEDRIVE"), env_var::get("HOMEPATH")) {
            (Some(drive), Some(path)) if !drive.is_empty() && !path.is_empty() => {
                format!("{drive}{path}")
            }
            _ => "/".to_owned(),
        }
    }

    #[expect(
        clippy::literal_string_with_formatting_args,
        reason = "PSR-3 log message placeholders, filled from the context"
    )]
    fn parse_ini_file(&self, filepath: &str) -> Vec<(String, Vec<(String, String)>)> {
        let path = vec![("path".to_owned(), ContextValue::from(filepath))];
        let Ok(content) = fs::read(filepath) else {
            self.logger
                .warning("The ini file {path} is not readable.", path);
            return Vec::new();
        };
        // preg_replace('/^#/m', ';', $content)
        let mut content = content;
        let mut at_line_start = true;
        for byte in &mut content {
            if at_line_start && *byte == b'#' {
                *byte = b';';
            }
            at_line_start = *byte == b'\n';
        }
        let Some(data) = ini::parse_ini(&content, true) else {
            self.logger.warning("The ini file {path} is invalid.", path);
            return Vec::new();
        };
        data.iter()
            .filter_map(|(name, section)| {
                let Value::Array(section) = section else {
                    return None;
                };
                let settings = section
                    .iter()
                    .filter_map(|(key, value)| {
                        let value = value.to_php_string()?;
                        let value = string::trim(value.as_bytes()).to_vec();
                        Some((
                            String::from_utf8_lossy(&key.bytes()).into_owned(),
                            String::from_utf8_lossy(&value).into_owned(),
                        ))
                    })
                    .collect();
                Some((
                    String::from_utf8_lossy(&name.bytes()).into_owned(),
                    settings,
                ))
            })
            .collect()
    }
}
