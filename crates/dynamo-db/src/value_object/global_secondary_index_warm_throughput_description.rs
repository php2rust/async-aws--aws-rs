//! `GlobalSecondaryIndexWarmThroughputDescription`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/GlobalSecondaryIndexWarmThroughputDescription.php

/// `GlobalSecondaryIndexWarmThroughputDescription`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GlobalSecondaryIndexWarmThroughputDescription {
    /// `ReadUnitsPerSecond`.
    pub read_units_per_second: Option<i64>,
    /// `WriteUnitsPerSecond`.
    pub write_units_per_second: Option<i64>,
    /// `Status`.
    pub status: Option<String>,
}

impl GlobalSecondaryIndexWarmThroughputDescription {
    /// `getReadUnitsPerSecond()`.
    #[must_use]
    pub const fn get_read_units_per_second(&self) -> Option<i64> {
        self.read_units_per_second
    }

    /// `getStatus()`.
    #[must_use]
    pub fn get_status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// `getWriteUnitsPerSecond()`.
    #[must_use]
    pub const fn get_write_units_per_second(&self) -> Option<i64> {
        self.write_units_per_second
    }
}
