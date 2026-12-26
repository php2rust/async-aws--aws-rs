//! `GlobalTableWitnessDescription`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/GlobalTableWitnessDescription.php

/// `GlobalTableWitnessDescription`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GlobalTableWitnessDescription {
    /// `RegionName`.
    pub region_name: Option<String>,
    /// `WitnessStatus`.
    pub witness_status: Option<String>,
}

impl GlobalTableWitnessDescription {
    /// `getRegionName()`.
    #[must_use]
    pub fn get_region_name(&self) -> Option<&str> {
        self.region_name.as_deref()
    }

    /// `getWitnessStatus()`.
    #[must_use]
    pub fn get_witness_status(&self) -> Option<&str> {
        self.witness_status.as_deref()
    }
}
