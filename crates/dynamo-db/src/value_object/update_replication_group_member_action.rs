//! `UpdateReplicationGroupMemberAction`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/UpdateReplicationGroupMemberAction.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{
    OnDemandThroughputOverride, ProvisionedThroughputOverride, ReplicaGlobalSecondaryIndex,
};
use crate::enums::table_class;

/// `UpdateReplicationGroupMemberAction`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateReplicationGroupMemberAction {
    /// `RegionName`.
    pub region_name: String,
    /// `KMSMasterKeyId`.
    pub kms_master_key_id: Option<String>,
    /// `ProvisionedThroughputOverride`.
    pub provisioned_throughput_override: Option<ProvisionedThroughputOverride>,
    /// `OnDemandThroughputOverride`.
    pub on_demand_throughput_override: Option<OnDemandThroughputOverride>,
    /// `GlobalSecondaryIndexes`.
    pub global_secondary_indexes: Option<Vec<ReplicaGlobalSecondaryIndex>>,
    /// `TableClassOverride`.
    pub table_class_override: Option<String>,
}

impl UpdateReplicationGroupMemberAction {
    const CLASS: &'static str =
        "AsyncAws\\DynamoDb\\ValueObject\\UpdateReplicationGroupMemberAction";

    /// `getGlobalSecondaryIndexes()`.
    #[must_use]
    pub fn get_global_secondary_indexes(&self) -> &[ReplicaGlobalSecondaryIndex] {
        self.global_secondary_indexes.as_deref().unwrap_or_default()
    }

    /// `getKMSMasterKeyId()`.
    #[must_use]
    pub fn get_kms_master_key_id(&self) -> Option<&str> {
        self.kms_master_key_id.as_deref()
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

    /// `getRegionName()`.
    #[must_use]
    pub fn get_region_name(&self) -> &str {
        &self.region_name
    }

    /// `getTableClassOverride()`.
    #[must_use]
    pub fn get_table_class_override(&self) -> Option<&str> {
        self.table_class_override.as_deref()
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("RegionName"),
            Value::from(self.region_name.as_str()),
        );
        if let Some(value) = &self.kms_master_key_id {
            body.insert(Key::from("KMSMasterKeyId"), Value::from(value.as_str()));
        }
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
        if let Some(value) = &self.global_secondary_indexes {
            body.insert(
                Key::from("GlobalSecondaryIndexes"),
                payload::list_of(value, |value| Value::Array(value.request_body())),
            );
        }
        if let Some(value) = &self.table_class_override {
            body.insert(
                Key::from("TableClassOverride"),
                payload::enumeration(
                    value,
                    "TableClassOverride",
                    Self::CLASS,
                    Enum {
                        name: "TableClass",
                        exists: table_class::exists,
                    },
                )?,
            );
        }
        Ok(body)
    }
}
