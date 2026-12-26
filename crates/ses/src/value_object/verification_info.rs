//! `VerificationInfo`.
//!
//! Upstream: async-aws/ses src/ValueObject/VerificationInfo.php

use php2rs_compatibility_tools::date::DateTimeImmutable;

use super::SoaRecord;

/// `VerificationInfo`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VerificationInfo {
    /// `LastCheckedTimestamp`.
    pub last_checked_timestamp: Option<DateTimeImmutable>,
    /// `LastSuccessTimestamp`.
    pub last_success_timestamp: Option<DateTimeImmutable>,
    /// `ErrorType`.
    pub error_type: Option<String>,
    /// `SOARecord`.
    pub soa_record: Option<SoaRecord>,
}

impl VerificationInfo {
    /// `getErrorType()`.
    #[must_use]
    pub fn get_error_type(&self) -> Option<&str> {
        self.error_type.as_deref()
    }

    /// `getLastCheckedTimestamp()`.
    #[must_use]
    pub const fn get_last_checked_timestamp(&self) -> Option<&DateTimeImmutable> {
        self.last_checked_timestamp.as_ref()
    }

    /// `getLastSuccessTimestamp()`.
    #[must_use]
    pub const fn get_last_success_timestamp(&self) -> Option<&DateTimeImmutable> {
        self.last_success_timestamp.as_ref()
    }

    /// `getSOARecord()`.
    #[must_use]
    pub const fn get_soa_record(&self) -> Option<&SoaRecord> {
        self.soa_record.as_ref()
    }
}
