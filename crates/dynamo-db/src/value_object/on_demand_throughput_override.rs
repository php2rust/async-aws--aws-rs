//! `OnDemandThroughputOverride`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/OnDemandThroughputOverride.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `OnDemandThroughputOverride`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OnDemandThroughputOverride {
    /// `MaxReadRequestUnits`.
    pub max_read_request_units: Option<i64>,
}

impl OnDemandThroughputOverride {
    /// `getMaxReadRequestUnits()`.
    #[must_use]
    pub const fn get_max_read_request_units(&self) -> Option<i64> {
        self.max_read_request_units
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        if let Some(value) = self.max_read_request_units {
            body.insert(Key::from("MaxReadRequestUnits"), Value::from(value));
        }
        body
    }
}
