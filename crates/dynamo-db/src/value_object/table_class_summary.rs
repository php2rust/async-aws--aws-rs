//! `TableClassSummary`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/TableClassSummary.php

use php2rs_compatibility_tools::date::DateTimeImmutable;

/// `TableClassSummary`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TableClassSummary {
    /// `TableClass`.
    pub table_class: Option<String>,
    /// `LastUpdateDateTime`.
    pub last_update_date_time: Option<DateTimeImmutable>,
}

impl TableClassSummary {
    /// `getLastUpdateDateTime()`.
    #[must_use]
    pub const fn get_last_update_date_time(&self) -> Option<&DateTimeImmutable> {
        self.last_update_date_time.as_ref()
    }

    /// `getTableClass()`.
    #[must_use]
    pub fn get_table_class(&self) -> Option<&str> {
        self.table_class.as_deref()
    }
}
