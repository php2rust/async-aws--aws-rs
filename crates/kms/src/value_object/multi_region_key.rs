//! `MultiRegionKey`.
//!
//! Upstream: async-aws/kms src/ValueObject/MultiRegionKey.php

/// `MultiRegionKey`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MultiRegionKey {
    /// `Arn`.
    pub arn: Option<String>,
    /// `Region`.
    pub region: Option<String>,
}

impl MultiRegionKey {
    /// `getArn()`.
    #[must_use]
    pub fn get_arn(&self) -> Option<&str> {
        self.arn.as_deref()
    }

    /// `getRegion()`.
    #[must_use]
    pub fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }
}
