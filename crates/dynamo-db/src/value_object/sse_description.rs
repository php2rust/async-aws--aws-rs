//! `SSEDescription`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/SSEDescription.php

use php2rs_compatibility_tools::date::DateTimeImmutable;

/// `SSEDescription`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SseDescription {
    /// `Status`.
    pub status: Option<String>,
    /// `SSEType`.
    pub sse_type: Option<String>,
    /// `KMSMasterKeyArn`.
    pub kms_master_key_arn: Option<String>,
    /// `InaccessibleEncryptionDateTime`.
    pub inaccessible_encryption_date_time: Option<DateTimeImmutable>,
}

impl SseDescription {
    /// `getInaccessibleEncryptionDateTime()`.
    #[must_use]
    pub const fn get_inaccessible_encryption_date_time(&self) -> Option<&DateTimeImmutable> {
        self.inaccessible_encryption_date_time.as_ref()
    }

    /// `getKMSMasterKeyArn()`.
    #[must_use]
    pub fn get_kms_master_key_arn(&self) -> Option<&str> {
        self.kms_master_key_arn.as_deref()
    }

    /// `getSSEType()`.
    #[must_use]
    pub fn get_sse_type(&self) -> Option<&str> {
        self.sse_type.as_deref()
    }

    /// `getStatus()`.
    #[must_use]
    pub fn get_status(&self) -> Option<&str> {
        self.status.as_deref()
    }
}
