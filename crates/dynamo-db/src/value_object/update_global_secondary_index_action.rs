//! `UpdateGlobalSecondaryIndexAction`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/UpdateGlobalSecondaryIndexAction.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{OnDemandThroughput, ProvisionedThroughput, WarmThroughput};

/// `UpdateGlobalSecondaryIndexAction`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateGlobalSecondaryIndexAction {
    /// `IndexName`.
    pub index_name: String,
    /// `ProvisionedThroughput`.
    pub provisioned_throughput: Option<ProvisionedThroughput>,
    /// `OnDemandThroughput`.
    pub on_demand_throughput: Option<OnDemandThroughput>,
    /// `WarmThroughput`.
    pub warm_throughput: Option<WarmThroughput>,
}

impl UpdateGlobalSecondaryIndexAction {
    /// `getIndexName()`.
    #[must_use]
    pub fn get_index_name(&self) -> &str {
        &self.index_name
    }

    /// `getOnDemandThroughput()`.
    #[must_use]
    pub const fn get_on_demand_throughput(&self) -> Option<&OnDemandThroughput> {
        self.on_demand_throughput.as_ref()
    }

    /// `getProvisionedThroughput()`.
    #[must_use]
    pub const fn get_provisioned_throughput(&self) -> Option<&ProvisionedThroughput> {
        self.provisioned_throughput.as_ref()
    }

    /// `getWarmThroughput()`.
    #[must_use]
    pub const fn get_warm_throughput(&self) -> Option<&WarmThroughput> {
        self.warm_throughput.as_ref()
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("IndexName"),
            Value::from(self.index_name.as_str()),
        );
        if let Some(value) = &self.provisioned_throughput {
            body.insert(
                Key::from("ProvisionedThroughput"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.on_demand_throughput {
            body.insert(
                Key::from("OnDemandThroughput"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.warm_throughput {
            body.insert(
                Key::from("WarmThroughput"),
                Value::Array(value.request_body()),
            );
        }
        body
    }
}
