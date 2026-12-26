//! `ProvisionedThroughputOverride`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/ProvisionedThroughputOverride.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `ProvisionedThroughputOverride`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProvisionedThroughputOverride {
    /// `ReadCapacityUnits`.
    pub read_capacity_units: Option<i64>,
}

impl ProvisionedThroughputOverride {
    /// `getReadCapacityUnits()`.
    #[must_use]
    pub const fn get_read_capacity_units(&self) -> Option<i64> {
        self.read_capacity_units
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        if let Some(value) = self.read_capacity_units {
            body.insert(Key::from("ReadCapacityUnits"), Value::from(value));
        }
        body
    }
}
