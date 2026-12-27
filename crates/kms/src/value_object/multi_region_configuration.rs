//! `MultiRegionConfiguration`.
//!
//! Upstream: async-aws/kms src/ValueObject/MultiRegionConfiguration.php

use super::MultiRegionKey;

/// `MultiRegionConfiguration`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MultiRegionConfiguration {
    /// `MultiRegionKeyType`.
    pub multi_region_key_type: Option<String>,
    /// `PrimaryKey`.
    pub primary_key: Option<MultiRegionKey>,
    /// `ReplicaKeys`.
    pub replica_keys: Option<Vec<MultiRegionKey>>,
}

impl MultiRegionConfiguration {
    /// `getMultiRegionKeyType()`.
    #[must_use]
    pub fn get_multi_region_key_type(&self) -> Option<&str> {
        self.multi_region_key_type.as_deref()
    }

    /// `getPrimaryKey()`.
    #[must_use]
    pub const fn get_primary_key(&self) -> Option<&MultiRegionKey> {
        self.primary_key.as_ref()
    }

    /// `getReplicaKeys()`.
    #[must_use]
    pub fn get_replica_keys(&self) -> &[MultiRegionKey] {
        self.replica_keys.as_deref().unwrap_or_default()
    }
}
