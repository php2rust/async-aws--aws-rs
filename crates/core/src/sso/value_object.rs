//! The value objects of the access portal.
//!
//! Upstream: async-aws/sso src/ValueObject/AccountInfo.php src/ValueObject/RoleCredentials.php src/ValueObject/RoleInfo.php

use php2rs_compatibility_tools::value::PhpArray;

use crate::json;

/// `AccountInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccountInfo {
    /// `accountId`.
    pub account_id: Option<String>,
    /// `accountName`.
    pub account_name: Option<String>,
    /// `emailAddress`.
    pub email_address: Option<String>,
}

impl AccountInfo {
    /// What the generated `populateResultAccountInfo()` reads.
    pub(super) fn from_json(json: &PhpArray) -> Self {
        Self {
            account_id: json::string(json, "accountId"),
            account_name: json::string(json, "accountName"),
            email_address: json::string(json, "emailAddress"),
        }
    }

    /// `getAccountId()`.
    #[must_use]
    pub fn get_account_id(&self) -> Option<&str> {
        self.account_id.as_deref()
    }

    /// `getAccountName()`.
    #[must_use]
    pub fn get_account_name(&self) -> Option<&str> {
        self.account_name.as_deref()
    }

    /// `getEmailAddress()`.
    #[must_use]
    pub fn get_email_address(&self) -> Option<&str> {
        self.email_address.as_deref()
    }
}

/// `RoleCredentials`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoleCredentials {
    /// `accessKeyId`.
    pub access_key_id: Option<String>,
    /// `secretAccessKey`.
    pub secret_access_key: Option<String>,
    /// `sessionToken`.
    pub session_token: Option<String>,
    /// `expiration`: a Unix time in milliseconds.
    pub expiration: Option<i64>,
}

impl RoleCredentials {
    /// What the generated `populateResultRoleCredentials()` reads.
    pub(super) fn from_json(json: &PhpArray) -> Self {
        Self {
            access_key_id: json::string(json, "accessKeyId"),
            secret_access_key: json::string(json, "secretAccessKey"),
            session_token: json::string(json, "sessionToken"),
            expiration: json::int(json, "expiration"),
        }
    }

    /// `getAccessKeyId()`.
    #[must_use]
    pub fn get_access_key_id(&self) -> Option<&str> {
        self.access_key_id.as_deref()
    }

    /// `getSecretAccessKey()`.
    #[must_use]
    pub fn get_secret_access_key(&self) -> Option<&str> {
        self.secret_access_key.as_deref()
    }

    /// `getSessionToken()`.
    #[must_use]
    pub fn get_session_token(&self) -> Option<&str> {
        self.session_token.as_deref()
    }

    /// `getExpiration()`.
    #[must_use]
    pub const fn get_expiration(&self) -> Option<i64> {
        self.expiration
    }
}

/// `RoleInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoleInfo {
    /// `roleName`.
    pub role_name: Option<String>,
    /// `accountId`.
    pub account_id: Option<String>,
}

impl RoleInfo {
    /// What the generated `populateResultRoleInfo()` reads.
    pub(super) fn from_json(json: &PhpArray) -> Self {
        Self {
            role_name: json::string(json, "roleName"),
            account_id: json::string(json, "accountId"),
        }
    }

    /// `getRoleName()`.
    #[must_use]
    pub fn get_role_name(&self) -> Option<&str> {
        self.role_name.as_deref()
    }

    /// `getAccountId()`.
    #[must_use]
    pub fn get_account_id(&self) -> Option<&str> {
        self.account_id.as_deref()
    }
}
