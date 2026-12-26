//! `ReplicaDescription`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/ReplicaDescription.php

use php2rs_compatibility_tools::date::DateTimeImmutable;

use super::{
    OnDemandThroughputOverride, ProvisionedThroughputOverride,
    ReplicaGlobalSecondaryIndexDescription, TableClassSummary, TableWarmThroughputDescription,
};

/// `ReplicaDescription`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReplicaDescription {
    /// `RegionName`.
    pub region_name: Option<String>,
    /// `ReplicaStatus`.
    pub replica_status: Option<String>,
    /// `ReplicaArn`.
    pub replica_arn: Option<String>,
    /// `ReplicaStatusDescription`.
    pub replica_status_description: Option<String>,
    /// `ReplicaStatusPercentProgress`.
    pub replica_status_percent_progress: Option<String>,
    /// `KMSMasterKeyId`.
    pub kms_master_key_id: Option<String>,
    /// `ProvisionedThroughputOverride`.
    pub provisioned_throughput_override: Option<ProvisionedThroughputOverride>,
    /// `OnDemandThroughputOverride`.
    pub on_demand_throughput_override: Option<OnDemandThroughputOverride>,
    /// `WarmThroughput`.
    pub warm_throughput: Option<TableWarmThroughputDescription>,
    /// `GlobalSecondaryIndexes`.
    pub global_secondary_indexes: Option<Vec<ReplicaGlobalSecondaryIndexDescription>>,
    /// `ReplicaInaccessibleDateTime`.
    pub replica_inaccessible_date_time: Option<DateTimeImmutable>,
    /// `ReplicaTableClassSummary`.
    pub replica_table_class_summary: Option<TableClassSummary>,
    /// `GlobalTableSettingsReplicationMode`.
    pub global_table_settings_replication_mode: Option<String>,
}

impl ReplicaDescription {
    /// `getGlobalSecondaryIndexes()`.
    #[must_use]
    pub fn get_global_secondary_indexes(&self) -> &[ReplicaGlobalSecondaryIndexDescription] {
        self.global_secondary_indexes.as_deref().unwrap_or_default()
    }

    /// `getGlobalTableSettingsReplicationMode()`.
    #[must_use]
    pub fn get_global_table_settings_replication_mode(&self) -> Option<&str> {
        self.global_table_settings_replication_mode.as_deref()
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
    pub fn get_region_name(&self) -> Option<&str> {
        self.region_name.as_deref()
    }

    /// `getReplicaArn()`.
    #[must_use]
    pub fn get_replica_arn(&self) -> Option<&str> {
        self.replica_arn.as_deref()
    }

    /// `getReplicaInaccessibleDateTime()`.
    #[must_use]
    pub const fn get_replica_inaccessible_date_time(&self) -> Option<&DateTimeImmutable> {
        self.replica_inaccessible_date_time.as_ref()
    }

    /// `getReplicaStatus()`.
    #[must_use]
    pub fn get_replica_status(&self) -> Option<&str> {
        self.replica_status.as_deref()
    }

    /// `getReplicaStatusDescription()`.
    #[must_use]
    pub fn get_replica_status_description(&self) -> Option<&str> {
        self.replica_status_description.as_deref()
    }

    /// `getReplicaStatusPercentProgress()`.
    #[must_use]
    pub fn get_replica_status_percent_progress(&self) -> Option<&str> {
        self.replica_status_percent_progress.as_deref()
    }

    /// `getReplicaTableClassSummary()`.
    #[must_use]
    pub const fn get_replica_table_class_summary(&self) -> Option<&TableClassSummary> {
        self.replica_table_class_summary.as_ref()
    }

    /// `getWarmThroughput()`.
    #[must_use]
    pub const fn get_warm_throughput(&self) -> Option<&TableWarmThroughputDescription> {
        self.warm_throughput.as_ref()
    }
}
