//! `TableDescription`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/TableDescription.php

use php2rs_compatibility_tools::date::DateTimeImmutable;

use super::{
    ArchivalSummary, AttributeDefinition, BillingModeSummary, GlobalSecondaryIndexDescription,
    GlobalTableWitnessDescription, KeySchemaElement, LocalSecondaryIndexDescription,
    OnDemandThroughput, ProvisionedThroughputDescription, ReplicaDescription, RestoreSummary,
    SseDescription, StreamSpecification, TableClassSummary, TableWarmThroughputDescription,
    VectorIndexDescription,
};

/// `TableDescription`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TableDescription {
    /// `AttributeDefinitions`.
    pub attribute_definitions: Option<Vec<AttributeDefinition>>,
    /// `TableName`.
    pub table_name: Option<String>,
    /// `KeySchema`.
    pub key_schema: Option<Vec<KeySchemaElement>>,
    /// `TableStatus`.
    pub table_status: Option<String>,
    /// `CreationDateTime`.
    pub creation_date_time: Option<DateTimeImmutable>,
    /// `ProvisionedThroughput`.
    pub provisioned_throughput: Option<ProvisionedThroughputDescription>,
    /// `TableSizeBytes`.
    pub table_size_bytes: Option<i64>,
    /// `ItemCount`.
    pub item_count: Option<i64>,
    /// `TableArn`.
    pub table_arn: Option<String>,
    /// `TableId`.
    pub table_id: Option<String>,
    /// `BillingModeSummary`.
    pub billing_mode_summary: Option<BillingModeSummary>,
    /// `LocalSecondaryIndexes`.
    pub local_secondary_indexes: Option<Vec<LocalSecondaryIndexDescription>>,
    /// `GlobalSecondaryIndexes`.
    pub global_secondary_indexes: Option<Vec<GlobalSecondaryIndexDescription>>,
    /// `StreamSpecification`.
    pub stream_specification: Option<StreamSpecification>,
    /// `LatestStreamLabel`.
    pub latest_stream_label: Option<String>,
    /// `LatestStreamArn`.
    pub latest_stream_arn: Option<String>,
    /// `GlobalTableVersion`.
    pub global_table_version: Option<String>,
    /// `Replicas`.
    pub replicas: Option<Vec<ReplicaDescription>>,
    /// `GlobalTableWitnesses`.
    pub global_table_witnesses: Option<Vec<GlobalTableWitnessDescription>>,
    /// `GlobalTableSettingsReplicationMode`.
    pub global_table_settings_replication_mode: Option<String>,
    /// `RestoreSummary`.
    pub restore_summary: Option<RestoreSummary>,
    /// `SSEDescription`.
    pub sse_description: Option<SseDescription>,
    /// `ArchivalSummary`.
    pub archival_summary: Option<ArchivalSummary>,
    /// `TableClassSummary`.
    pub table_class_summary: Option<TableClassSummary>,
    /// `DeletionProtectionEnabled`.
    pub deletion_protection_enabled: Option<bool>,
    /// `OnDemandThroughput`.
    pub on_demand_throughput: Option<OnDemandThroughput>,
    /// `WarmThroughput`.
    pub warm_throughput: Option<TableWarmThroughputDescription>,
    /// `MultiRegionConsistency`.
    pub multi_region_consistency: Option<String>,
    /// `VectorIndexes`.
    pub vector_indexes: Option<Vec<VectorIndexDescription>>,
}

impl TableDescription {
    /// `getArchivalSummary()`.
    #[must_use]
    pub const fn get_archival_summary(&self) -> Option<&ArchivalSummary> {
        self.archival_summary.as_ref()
    }

    /// `getAttributeDefinitions()`.
    #[must_use]
    pub fn get_attribute_definitions(&self) -> &[AttributeDefinition] {
        self.attribute_definitions.as_deref().unwrap_or_default()
    }

    /// `getBillingModeSummary()`.
    #[must_use]
    pub const fn get_billing_mode_summary(&self) -> Option<&BillingModeSummary> {
        self.billing_mode_summary.as_ref()
    }

    /// `getCreationDateTime()`.
    #[must_use]
    pub const fn get_creation_date_time(&self) -> Option<&DateTimeImmutable> {
        self.creation_date_time.as_ref()
    }

    /// `getDeletionProtectionEnabled()`.
    #[must_use]
    pub const fn get_deletion_protection_enabled(&self) -> Option<bool> {
        self.deletion_protection_enabled
    }

    /// `getGlobalSecondaryIndexes()`.
    #[must_use]
    pub fn get_global_secondary_indexes(&self) -> &[GlobalSecondaryIndexDescription] {
        self.global_secondary_indexes.as_deref().unwrap_or_default()
    }

    /// `getGlobalTableSettingsReplicationMode()`.
    #[must_use]
    pub fn get_global_table_settings_replication_mode(&self) -> Option<&str> {
        self.global_table_settings_replication_mode.as_deref()
    }

    /// `getGlobalTableVersion()`.
    #[must_use]
    pub fn get_global_table_version(&self) -> Option<&str> {
        self.global_table_version.as_deref()
    }

    /// `getGlobalTableWitnesses()`.
    #[must_use]
    pub fn get_global_table_witnesses(&self) -> &[GlobalTableWitnessDescription] {
        self.global_table_witnesses.as_deref().unwrap_or_default()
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

    /// `getLatestStreamArn()`.
    #[must_use]
    pub fn get_latest_stream_arn(&self) -> Option<&str> {
        self.latest_stream_arn.as_deref()
    }

    /// `getLatestStreamLabel()`.
    #[must_use]
    pub fn get_latest_stream_label(&self) -> Option<&str> {
        self.latest_stream_label.as_deref()
    }

    /// `getLocalSecondaryIndexes()`.
    #[must_use]
    pub fn get_local_secondary_indexes(&self) -> &[LocalSecondaryIndexDescription] {
        self.local_secondary_indexes.as_deref().unwrap_or_default()
    }

    /// `getMultiRegionConsistency()`.
    #[must_use]
    pub fn get_multi_region_consistency(&self) -> Option<&str> {
        self.multi_region_consistency.as_deref()
    }

    /// `getOnDemandThroughput()`.
    #[must_use]
    pub const fn get_on_demand_throughput(&self) -> Option<&OnDemandThroughput> {
        self.on_demand_throughput.as_ref()
    }

    /// `getProvisionedThroughput()`.
    #[must_use]
    pub const fn get_provisioned_throughput(&self) -> Option<&ProvisionedThroughputDescription> {
        self.provisioned_throughput.as_ref()
    }

    /// `getReplicas()`.
    #[must_use]
    pub fn get_replicas(&self) -> &[ReplicaDescription] {
        self.replicas.as_deref().unwrap_or_default()
    }

    /// `getRestoreSummary()`.
    #[must_use]
    pub const fn get_restore_summary(&self) -> Option<&RestoreSummary> {
        self.restore_summary.as_ref()
    }

    /// `getSSEDescription()`.
    #[must_use]
    pub const fn get_sse_description(&self) -> Option<&SseDescription> {
        self.sse_description.as_ref()
    }

    /// `getStreamSpecification()`.
    #[must_use]
    pub const fn get_stream_specification(&self) -> Option<&StreamSpecification> {
        self.stream_specification.as_ref()
    }

    /// `getTableArn()`.
    #[must_use]
    pub fn get_table_arn(&self) -> Option<&str> {
        self.table_arn.as_deref()
    }

    /// `getTableClassSummary()`.
    #[must_use]
    pub const fn get_table_class_summary(&self) -> Option<&TableClassSummary> {
        self.table_class_summary.as_ref()
    }

    /// `getTableId()`.
    #[must_use]
    pub fn get_table_id(&self) -> Option<&str> {
        self.table_id.as_deref()
    }

    /// `getTableName()`.
    #[must_use]
    pub fn get_table_name(&self) -> Option<&str> {
        self.table_name.as_deref()
    }

    /// `getTableSizeBytes()`.
    #[must_use]
    pub const fn get_table_size_bytes(&self) -> Option<i64> {
        self.table_size_bytes
    }

    /// `getTableStatus()`.
    #[must_use]
    pub fn get_table_status(&self) -> Option<&str> {
        self.table_status.as_deref()
    }

    /// `getVectorIndexes()`.
    #[must_use]
    pub fn get_vector_indexes(&self) -> &[VectorIndexDescription] {
        self.vector_indexes.as_deref().unwrap_or_default()
    }

    /// `getWarmThroughput()`.
    #[must_use]
    pub const fn get_warm_throughput(&self) -> Option<&TableWarmThroughputDescription> {
        self.warm_throughput.as_ref()
    }
}
