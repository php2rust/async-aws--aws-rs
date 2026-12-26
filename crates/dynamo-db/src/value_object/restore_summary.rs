//! `RestoreSummary`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/RestoreSummary.php

use php2rs_compatibility_tools::date::DateTimeImmutable;

/// `RestoreSummary`.
#[derive(Debug, Clone, PartialEq)]
pub struct RestoreSummary {
    /// `SourceBackupArn`.
    pub source_backup_arn: Option<String>,
    /// `SourceTableArn`.
    pub source_table_arn: Option<String>,
    /// `RestoreDateTime`.
    pub restore_date_time: DateTimeImmutable,
    /// `RestoreInProgress`.
    pub restore_in_progress: bool,
}

impl RestoreSummary {
    /// `getRestoreDateTime()`.
    #[must_use]
    pub const fn get_restore_date_time(&self) -> &DateTimeImmutable {
        &self.restore_date_time
    }

    /// `getRestoreInProgress()`.
    #[must_use]
    pub const fn get_restore_in_progress(&self) -> bool {
        self.restore_in_progress
    }

    /// `getSourceBackupArn()`.
    #[must_use]
    pub fn get_source_backup_arn(&self) -> Option<&str> {
        self.source_backup_arn.as_deref()
    }

    /// `getSourceTableArn()`.
    #[must_use]
    pub fn get_source_table_arn(&self) -> Option<&str> {
        self.source_table_arn.as_deref()
    }
}
