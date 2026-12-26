//! The input of `UpdateTable`.
//!
//! Upstream: async-aws/dynamo-db src/Input/UpdateTableInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::{
    billing_mode, global_table_settings_replication_mode, multi_region_consistency, table_class,
};
use crate::value_object::{
    AttributeDefinition, GlobalSecondaryIndexUpdate, GlobalTableWitnessGroupUpdate,
    OnDemandThroughput, ProvisionedThroughput, ReplicationGroupUpdate, SseSpecification,
    StreamSpecification, VectorIndexUpdate, WarmThroughput,
};

/// `UpdateTableInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateTableInput {
    /// `@region`.
    pub region: Option<String>,
    /// `AttributeDefinitions`.
    pub attribute_definitions: Option<Vec<AttributeDefinition>>,
    /// `TableName`.
    pub table_name: Option<String>,
    /// `BillingMode`.
    pub billing_mode: Option<String>,
    /// `ProvisionedThroughput`.
    pub provisioned_throughput: Option<ProvisionedThroughput>,
    /// `GlobalSecondaryIndexUpdates`.
    pub global_secondary_index_updates: Option<Vec<GlobalSecondaryIndexUpdate>>,
    /// `StreamSpecification`.
    pub stream_specification: Option<StreamSpecification>,
    /// `SSESpecification`.
    pub sse_specification: Option<SseSpecification>,
    /// `ReplicaUpdates`.
    pub replica_updates: Option<Vec<ReplicationGroupUpdate>>,
    /// `TableClass`.
    pub table_class: Option<String>,
    /// `DeletionProtectionEnabled`.
    pub deletion_protection_enabled: Option<bool>,
    /// `MultiRegionConsistency`.
    pub multi_region_consistency: Option<String>,
    /// `GlobalTableWitnessUpdates`.
    pub global_table_witness_updates: Option<Vec<GlobalTableWitnessGroupUpdate>>,
    /// `OnDemandThroughput`.
    pub on_demand_throughput: Option<OnDemandThroughput>,
    /// `WarmThroughput`.
    pub warm_throughput: Option<WarmThroughput>,
    /// `GlobalTableSettingsReplicationMode`.
    pub global_table_settings_replication_mode: Option<String>,
    /// `VectorIndexUpdates`.
    pub vector_index_updates: Option<Vec<VectorIndexUpdate>>,
}

impl UpdateTableInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\UpdateTableInput";

    #[expect(
        clippy::too_many_lines,
        reason = "one entry per field, in the order of the PHP method"
    )]
    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.attribute_definitions {
            body.insert(
                Key::from("AttributeDefinitions"),
                payload::list(value, |value| value.request_body().map(Value::Array))?,
            );
        }
        let value = payload::required(self.table_name.as_deref(), "TableName", Self::CLASS)?;
        body.insert(Key::from("TableName"), Value::from(value));
        if let Some(value) = &self.billing_mode {
            body.insert(
                Key::from("BillingMode"),
                payload::enumeration(
                    value,
                    "BillingMode",
                    Self::CLASS,
                    Enum {
                        name: "BillingMode",
                        exists: billing_mode::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.provisioned_throughput {
            body.insert(
                Key::from("ProvisionedThroughput"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.global_secondary_index_updates {
            body.insert(
                Key::from("GlobalSecondaryIndexUpdates"),
                payload::list(value, |value| value.request_body().map(Value::Array))?,
            );
        }
        if let Some(value) = &self.stream_specification {
            body.insert(
                Key::from("StreamSpecification"),
                value.request_body().map(Value::Array)?,
            );
        }
        if let Some(value) = &self.sse_specification {
            body.insert(
                Key::from("SSESpecification"),
                value.request_body().map(Value::Array)?,
            );
        }
        if let Some(value) = &self.replica_updates {
            body.insert(
                Key::from("ReplicaUpdates"),
                payload::list(value, |value| value.request_body().map(Value::Array))?,
            );
        }
        if let Some(value) = &self.table_class {
            body.insert(
                Key::from("TableClass"),
                payload::enumeration(
                    value,
                    "TableClass",
                    Self::CLASS,
                    Enum {
                        name: "TableClass",
                        exists: table_class::exists,
                    },
                )?,
            );
        }
        if let Some(value) = self.deletion_protection_enabled {
            body.insert(Key::from("DeletionProtectionEnabled"), Value::from(value));
        }
        if let Some(value) = &self.multi_region_consistency {
            body.insert(
                Key::from("MultiRegionConsistency"),
                payload::enumeration(
                    value,
                    "MultiRegionConsistency",
                    Self::CLASS,
                    Enum {
                        name: "MultiRegionConsistency",
                        exists: multi_region_consistency::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.global_table_witness_updates {
            body.insert(
                Key::from("GlobalTableWitnessUpdates"),
                payload::list_of(value, |value| Value::Array(value.request_body())),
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
        if let Some(value) = &self.global_table_settings_replication_mode {
            body.insert(
                Key::from("GlobalTableSettingsReplicationMode"),
                payload::enumeration(
                    value,
                    "GlobalTableSettingsReplicationMode",
                    Self::CLASS,
                    Enum {
                        name: "GlobalTableSettingsReplicationMode",
                        exists: global_table_settings_replication_mode::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.vector_index_updates {
            body.insert(
                Key::from("VectorIndexUpdates"),
                payload::list(value, |value| value.request_body().map(Value::Array))?,
            );
        }
        Ok(body)
    }
}

impl Input for UpdateTableInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("DynamoDB_20120810.UpdateTable", &self.request_body()?)
    }
}
