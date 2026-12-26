//! `SOARecord`.
//!
//! Upstream: async-aws/ses src/ValueObject/SOARecord.php

/// `SOARecord`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SoaRecord {
    /// `PrimaryNameServer`.
    pub primary_name_server: Option<String>,
    /// `AdminEmail`.
    pub admin_email: Option<String>,
    /// `SerialNumber`.
    pub serial_number: Option<i64>,
}

impl SoaRecord {
    /// `getAdminEmail()`.
    #[must_use]
    pub fn get_admin_email(&self) -> Option<&str> {
        self.admin_email.as_deref()
    }

    /// `getPrimaryNameServer()`.
    #[must_use]
    pub fn get_primary_name_server(&self) -> Option<&str> {
        self.primary_name_server.as_deref()
    }

    /// `getSerialNumber()`.
    #[must_use]
    pub const fn get_serial_number(&self) -> Option<i64> {
        self.serial_number
    }
}
