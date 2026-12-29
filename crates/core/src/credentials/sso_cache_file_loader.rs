//! `SsoCacheFileLoader`: the token that `aws sso login` keeps for the start
//! URL of a (legacy) profile.
//!
//! Upstream: async-aws/core src/Credentials/SsoCacheFileLoader.php

use std::fs;

use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::value::{PhpArray, Value, json};
use php2rs_php_fig_log::ContextValue;

use super::sso_token_provider::{KEY_ACCESS_TOKEN, KEY_EXPIRES_AT, cache_file, string_argument};
use crate::exception::Result;
use crate::{SharedLogger, php};

const INVALID_EXPIRATION: &str = "Cached SSO credentials returned an invalid expiresAt value.";

/// `loadSsoCacheFile($ssoStartUrl)`: the access token of the file, or `None`
/// (an empty array in PHP) when there is none that can be used.
#[expect(
    clippy::literal_string_with_formatting_args,
    reason = "PSR-3 log message placeholders, filled from the context"
)]
pub(super) fn load_access_token(
    logger: &SharedLogger,
    sso_start_url: &str,
) -> Result<Option<String>> {
    let path = cache_file(sso_start_url);
    let context = vec![("path".to_owned(), ContextValue::from(path.as_str()))];
    let Ok(contents) = fs::read(&path) else {
        logger.warning("The sso cache file {path} is not readable.", context);
        return Ok(None);
    };
    let data = match json::decode_assoc(&contents, 512, false) {
        Ok(Value::Array(data)) => data,
        _ => PhpArray::default(),
    };
    let (Some(token), Some(expiration)) = (
        php::get(&data, KEY_ACCESS_TOKEN),
        php::get(&data, KEY_EXPIRES_AT),
    ) else {
        logger.warning(
            "Token file at {path} must contain an accessToken and an expiresAt.",
            context,
        );
        return Ok(None);
    };
    let expiration = string_argument(
        expiration,
        "DateTimeImmutable::__construct(): Argument #1 ($datetime)",
    )?;
    let is_valid = DateTimeImmutable::new(&expiration, None)
        .is_ok_and(|expiration| expiration >= DateTimeImmutable::now());
    if !is_valid {
        logger.warning(INVALID_EXPIRATION, Vec::new());
        return Ok(None);
    }
    let argument = "AsyncAws\\Core\\Credentials\\IniFileProvider::getCredentialsFromSsoToken(): Argument #4 ($accessToken)";
    string_argument(token, argument).map(Some)
}
