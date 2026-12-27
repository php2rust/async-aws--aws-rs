//! `AliasListEntry`.
//!
//! Upstream: async-aws/kms src/ValueObject/AliasListEntry.php

use php2rs_compatibility_tools::date::DateTimeImmutable;

/// `AliasListEntry`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AliasListEntry {
    /// `AliasName`.
    pub alias_name: Option<String>,
    /// `AliasArn`.
    pub alias_arn: Option<String>,
    /// `TargetKeyId`.
    pub target_key_id: Option<String>,
    /// `CreationDate`.
    pub creation_date: Option<DateTimeImmutable>,
    /// `LastUpdatedDate`.
    pub last_updated_date: Option<DateTimeImmutable>,
}

impl AliasListEntry {
    /// `getAliasArn()`.
    #[must_use]
    pub fn get_alias_arn(&self) -> Option<&str> {
        self.alias_arn.as_deref()
    }

    /// `getAliasName()`.
    #[must_use]
    pub fn get_alias_name(&self) -> Option<&str> {
        self.alias_name.as_deref()
    }

    /// `getCreationDate()`.
    #[must_use]
    pub const fn get_creation_date(&self) -> Option<&DateTimeImmutable> {
        self.creation_date.as_ref()
    }

    /// `getLastUpdatedDate()`.
    #[must_use]
    pub const fn get_last_updated_date(&self) -> Option<&DateTimeImmutable> {
        self.last_updated_date.as_ref()
    }

    /// `getTargetKeyId()`.
    #[must_use]
    pub fn get_target_key_id(&self) -> Option<&str> {
        self.target_key_id.as_deref()
    }
}
