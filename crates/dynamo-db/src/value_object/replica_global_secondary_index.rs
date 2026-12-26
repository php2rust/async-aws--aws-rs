//! `ReplicaGlobalSecondaryIndex`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/ReplicaGlobalSecondaryIndex.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{OnDemandThroughputOverride, ProvisionedThroughputOverride};

/// `ReplicaGlobalSecondaryIndex`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReplicaGlobalSecondaryIndex {
    /// `IndexName`.
    pub index_name: String,
    /// `ProvisionedThroughputOverride`.
    pub provisioned_throughput_override: Option<ProvisionedThroughputOverride>,
    /// `OnDemandThroughputOverride`.
    pub on_demand_throughput_override: Option<OnDemandThroughputOverride>,
}

impl ReplicaGlobalSecondaryIndex {
    /// `getIndexName()`.
    #[must_use]
    pub fn get_index_name(&self) -> &str {
        &self.index_name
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

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("IndexName"),
            Value::from(self.index_name.as_str()),
        );
        if let Some(value) = &self.provisioned_throughput_override {
            body.insert(
                Key::from("ProvisionedThroughputOverride"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.on_demand_throughput_override {
            body.insert(
                Key::from("OnDemandThroughputOverride"),
                Value::Array(value.request_body()),
            );
        }
        body
    }
}
