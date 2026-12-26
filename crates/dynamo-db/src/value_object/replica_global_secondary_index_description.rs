//! `ReplicaGlobalSecondaryIndexDescription`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/ReplicaGlobalSecondaryIndexDescription.php

use super::{
    GlobalSecondaryIndexWarmThroughputDescription, OnDemandThroughputOverride,
    ProvisionedThroughputOverride,
};

/// `ReplicaGlobalSecondaryIndexDescription`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReplicaGlobalSecondaryIndexDescription {
    /// `IndexName`.
    pub index_name: Option<String>,
    /// `ProvisionedThroughputOverride`.
    pub provisioned_throughput_override: Option<ProvisionedThroughputOverride>,
    /// `OnDemandThroughputOverride`.
    pub on_demand_throughput_override: Option<OnDemandThroughputOverride>,
    /// `WarmThroughput`.
    pub warm_throughput: Option<GlobalSecondaryIndexWarmThroughputDescription>,
}

impl ReplicaGlobalSecondaryIndexDescription {
    /// `getIndexName()`.
    #[must_use]
    pub fn get_index_name(&self) -> Option<&str> {
        self.index_name.as_deref()
    }

    /// `getOnDemandThroughputOverride()`.
    #[must_use]
    pub const fn get_on_demand_throughput_override(&self) -> Option<&OnDemandThroughputOverride> {
        self.on_demand_throughput_override.as_ref()
    }

    /// `getProvisionedThroughputOverride()`.
    #[must_use]
    pub const fn get_provisioned_throughput_override(
        &self,
    ) -> Option<&ProvisionedThroughputOverride> {
        self.provisioned_throughput_override.as_ref()
    }

    /// `getWarmThroughput()`.
    #[must_use]
    pub const fn get_warm_throughput(
        &self,
    ) -> Option<&GlobalSecondaryIndexWarmThroughputDescription> {
        self.warm_throughput.as_ref()
    }
}
