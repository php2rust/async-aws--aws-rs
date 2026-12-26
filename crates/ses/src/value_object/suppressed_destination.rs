//! `SuppressedDestination`.
//!
//! Upstream: async-aws/ses src/ValueObject/SuppressedDestination.php

use php2rs_compatibility_tools::date::DateTimeImmutable;

use super::SuppressedDestinationAttributes;

/// `SuppressedDestination`.
#[derive(Debug, Clone, PartialEq)]
pub struct SuppressedDestination {
    /// `EmailAddress`.
    pub email_address: String,
    /// `Reason`.
    pub reason: String,
    /// `LastUpdateTime`.
    pub last_update_time: DateTimeImmutable,
    /// `Attributes`.
    pub attributes: Option<SuppressedDestinationAttributes>,
    /// `TenantName`.
    pub tenant_name: Option<String>,
}

impl SuppressedDestination {
    /// `getAttributes()`.
    #[must_use]
    pub const fn get_attributes(&self) -> Option<&SuppressedDestinationAttributes> {
        self.attributes.as_ref()
    }

    /// `getEmailAddress()`.
    #[must_use]
    pub fn get_email_address(&self) -> &str {
        &self.email_address
    }

    /// `getLastUpdateTime()`.
    #[must_use]
    pub const fn get_last_update_time(&self) -> &DateTimeImmutable {
        &self.last_update_time
    }

    /// `getReason()`.
    #[must_use]
    pub fn get_reason(&self) -> &str {
        &self.reason
    }

    /// `getTenantName()`.
    #[must_use]
    pub fn get_tenant_name(&self) -> Option<&str> {
        self.tenant_name.as_deref()
    }
}
