//! `GlobalSecondaryIndexDescription`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/GlobalSecondaryIndexDescription.php

use super::{
    GlobalSecondaryIndexWarmThroughputDescription, KeySchemaElement, OnDemandThroughput,
    Projection, ProvisionedThroughputDescription,
};

/// `GlobalSecondaryIndexDescription`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GlobalSecondaryIndexDescription {
    /// `IndexName`.
    pub index_name: Option<String>,
    /// `KeySchema`.
    pub key_schema: Option<Vec<KeySchemaElement>>,
    /// `Projection`.
    pub projection: Option<Projection>,
    /// `IndexStatus`.
    pub index_status: Option<String>,
    /// `Backfilling`.
    pub backfilling: Option<bool>,
    /// `ProvisionedThroughput`.
    pub provisioned_throughput: Option<ProvisionedThroughputDescription>,
    /// `IndexSizeBytes`.
    pub index_size_bytes: Option<i64>,
    /// `ItemCount`.
    pub item_count: Option<i64>,
    /// `IndexArn`.
    pub index_arn: Option<String>,
    /// `OnDemandThroughput`.
    pub on_demand_throughput: Option<OnDemandThroughput>,
    /// `WarmThroughput`.
    pub warm_throughput: Option<GlobalSecondaryIndexWarmThroughputDescription>,
}

impl GlobalSecondaryIndexDescription {
    /// `getBackfilling()`.
    #[must_use]
    pub const fn get_backfilling(&self) -> Option<bool> {
        self.backfilling
    }

    /// `getIndexArn()`.
    #[must_use]
    pub fn get_index_arn(&self) -> Option<&str> {
        self.index_arn.as_deref()
    }

    /// `getIndexName()`.
    #[must_use]
    pub fn get_index_name(&self) -> Option<&str> {
        self.index_name.as_deref()
    }

    /// `getIndexSizeBytes()`.
    #[must_use]
    pub const fn get_index_size_bytes(&self) -> Option<i64> {
        self.index_size_bytes
    }

    /// `getIndexStatus()`.
    #[must_use]
    pub fn get_index_status(&self) -> Option<&str> {
        self.index_status.as_deref()
    }

    /// `getItemCount()`.
    #[must_use]
    pub const fn get_item_count(&self) -> Option<i64> {
        self.item_count
    }

    /// `getKeySchema()`.
    #[must_use]
    pub fn get_key_schema(&self) -> &[KeySchemaElement] {
        self.key_schema.as_deref().unwrap_or_default()
    }

    /// `getOnDemandThroughput()`.
    #[must_use]
    pub const fn get_on_demand_throughput(&self) -> Option<&OnDemandThroughput> {
        self.on_demand_throughput.as_ref()
    }

    /// `getProjection()`.
    #[must_use]
    pub const fn get_projection(&self) -> Option<&Projection> {
        self.projection.as_ref()
    }

    /// `getProvisionedThroughput()`.
    #[must_use]
    pub const fn get_provisioned_throughput(&self) -> Option<&ProvisionedThroughputDescription> {
        self.provisioned_throughput.as_ref()
    }

    /// `getWarmThroughput()`.
    #[must_use]
    pub const fn get_warm_throughput(
        &self,
    ) -> Option<&GlobalSecondaryIndexWarmThroughputDescription> {
        self.warm_throughput.as_ref()
    }
}
