//! `ArchivalSummary`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/ArchivalSummary.php

use php2rs_compatibility_tools::date::DateTimeImmutable;

/// `ArchivalSummary`.
#[derive(Debug, Clone, Default, PartialEq)]
#[expect(
    clippy::struct_field_names,
    reason = "the fields keep the upstream names"
)]
pub struct ArchivalSummary {
    /// `ArchivalDateTime`.
    pub archival_date_time: Option<DateTimeImmutable>,
    /// `ArchivalReason`.
    pub archival_reason: Option<String>,
    /// `ArchivalBackupArn`.
    pub archival_backup_arn: Option<String>,
}

impl ArchivalSummary {
    /// `getArchivalBackupArn()`.
    #[must_use]
    pub fn get_archival_backup_arn(&self) -> Option<&str> {
        self.archival_backup_arn.as_deref()
    }

    /// `getArchivalDateTime()`.
    #[must_use]
    pub const fn get_archival_date_time(&self) -> Option<&DateTimeImmutable> {
        self.archival_date_time.as_ref()
    }

    /// `getArchivalReason()`.
    #[must_use]
    pub fn get_archival_reason(&self) -> Option<&str> {
        self.archival_reason.as_deref()
    }
}
