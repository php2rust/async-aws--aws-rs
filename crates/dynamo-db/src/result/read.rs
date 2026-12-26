//! The value objects of the results, read from a response: what the
//! `populateResult*()` methods that every result class repeats do.
//!
//! Upstream: none

use php2rs_async_aws_core::json;
use php2rs_compatibility_tools::value::PhpArray;

use crate::enums::{
    billing_mode, global_table_settings_replication_mode, index_status, key_type,
    multi_region_consistency, projection_type, replica_status, scalar_attribute_type,
    search_schema_element_type, sse_status, sse_type, stream_view_type, table_class, table_status,
    vector_distance_function, witness_status,
};
use crate::value_object::{
    ArchivalSummary, AttributeDefinition, AttributeMap, AttributeValue, BillingModeSummary,
    CancellationReason, Capacity, ConsumedCapacity, DeleteRequest, Endpoint,
    GlobalSecondaryIndexDescription, GlobalSecondaryIndexWarmThroughputDescription,
    GlobalTableWitnessDescription, ItemCollectionMetrics, KeySchemaElement, KeysAndAttributes,
    LocalSecondaryIndexDescription, OnDemandThroughput, OnDemandThroughputOverride, Projection,
    ProvisionedThroughputDescription, ProvisionedThroughputOverride, PutRequest,
    ReplicaDescription, ReplicaGlobalSecondaryIndexDescription, RestoreSummary,
    SearchSchemaElement, SseDescription, StreamSpecification, TableClassSummary, TableDescription,
    TableWarmThroughputDescription, TimeToLiveSpecification, VectorAttributeDefinition,
    VectorCapacity, VectorIndexDescription, WriteRequest,
};

/// `populateResultAttributeMap()`.
pub fn attribute_map(json: &PhpArray) -> AttributeMap {
    json::entries(json, attribute_value)
}

/// `populateResultArchivalSummary()`.
pub fn archival_summary(json: &PhpArray) -> ArchivalSummary {
    ArchivalSummary {
        archival_date_time: json::date(json, "ArchivalDateTime"),
        archival_reason: json::string(json, "ArchivalReason"),
        archival_backup_arn: json::string(json, "ArchivalBackupArn"),
    }
}

/// `populateResultAttributeDefinition()`.
pub fn attribute_definition(json: &PhpArray) -> AttributeDefinition {
    AttributeDefinition {
        attribute_name: json::string(json, "AttributeName").unwrap_or_default(),
        attribute_type: json::required_enumeration(
            json,
            "AttributeType",
            scalar_attribute_type::exists,
        ),
    }
}

/// `populateResultAttributeValue()`.
pub fn attribute_value(json: &PhpArray) -> AttributeValue {
    AttributeValue {
        s: json::string(json, "S"),
        n: json::string(json, "N"),
        b: json::bytes(json, "B"),
        ss: json::array(json, "SS").map(json::strings),
        ns: json::array(json, "NS").map(json::strings),
        bs: json::array(json, "BS").map(json::byte_strings),
        m: json::array(json, "M").map(attribute_map),
        l: json::array(json, "L").map(|list| json::items(list, attribute_value)),
        null: json::boolean(json, "NULL"),
        bool: json::boolean(json, "BOOL"),
    }
}

/// `populateResultBillingModeSummary()`.
pub fn billing_mode_summary(json: &PhpArray) -> BillingModeSummary {
    BillingModeSummary {
        billing_mode: json::enumeration(json, "BillingMode", billing_mode::exists),
        last_update_to_pay_per_request_date_time: json::date(
            json,
            "LastUpdateToPayPerRequestDateTime",
        ),
    }
}

/// `populateResultCancellationReason()`.
pub fn cancellation_reason(json: &PhpArray) -> CancellationReason {
    CancellationReason {
        item: json::array(json, "Item").map(attribute_map),
        code: json::string(json, "Code"),
        message: json::string(json, "Message"),
    }
}

/// `populateResultCapacity()`.
pub fn capacity(json: &PhpArray) -> Capacity {
    Capacity {
        read_capacity_units: json::float(json, "ReadCapacityUnits"),
        write_capacity_units: json::float(json, "WriteCapacityUnits"),
        capacity_units: json::float(json, "CapacityUnits"),
    }
}

/// `populateResultConsumedCapacity()`.
pub fn consumed_capacity(json: &PhpArray) -> ConsumedCapacity {
    ConsumedCapacity {
        table_name: json::string(json, "TableName"),
        capacity_units: json::float(json, "CapacityUnits"),
        read_capacity_units: json::float(json, "ReadCapacityUnits"),
        write_capacity_units: json::float(json, "WriteCapacityUnits"),
        table: json::filled(json, "Table").map(capacity),
        local_secondary_indexes: json::array(json, "LocalSecondaryIndexes")
            .map(|map| json::entries(map, capacity)),
        global_secondary_indexes: json::array(json, "GlobalSecondaryIndexes")
            .map(|map| json::entries(map, capacity)),
        vector_indexes: json::array(json, "VectorIndexes")
            .map(|map| json::entries(map, vector_capacity)),
    }
}

/// `populateResultDeleteRequest()`.
pub fn delete_request(json: &PhpArray) -> DeleteRequest {
    DeleteRequest {
        key: json::array(json, "Key").map_or_default(attribute_map),
    }
}

/// `populateResultEndpoint()`.
pub fn endpoint(json: &PhpArray) -> Endpoint {
    Endpoint {
        address: json::string(json, "Address").unwrap_or_default(),
        cache_period_in_minutes: json::int(json, "CachePeriodInMinutes").unwrap_or_default(),
    }
}

/// `populateResultGlobalSecondaryIndexDescription()`.
pub fn global_secondary_index_description(json: &PhpArray) -> GlobalSecondaryIndexDescription {
    GlobalSecondaryIndexDescription {
        index_name: json::string(json, "IndexName"),
        key_schema: json::array(json, "KeySchema")
            .map(|list| json::items(list, key_schema_element)),
        projection: json::filled(json, "Projection").map(projection),
        index_status: json::enumeration(json, "IndexStatus", index_status::exists),
        backfilling: json::boolean(json, "Backfilling"),
        provisioned_throughput: json::filled(json, "ProvisionedThroughput")
            .map(provisioned_throughput_description),
        index_size_bytes: json::int(json, "IndexSizeBytes"),
        item_count: json::int(json, "ItemCount"),
        index_arn: json::string(json, "IndexArn"),
        on_demand_throughput: json::filled(json, "OnDemandThroughput").map(on_demand_throughput),
        warm_throughput: json::filled(json, "WarmThroughput")
            .map(global_secondary_index_warm_throughput_description),
    }
}

/// `populateResultGlobalSecondaryIndexWarmThroughputDescription()`.
pub fn global_secondary_index_warm_throughput_description(
    json: &PhpArray,
) -> GlobalSecondaryIndexWarmThroughputDescription {
    GlobalSecondaryIndexWarmThroughputDescription {
        read_units_per_second: json::int(json, "ReadUnitsPerSecond"),
        write_units_per_second: json::int(json, "WriteUnitsPerSecond"),
        status: json::enumeration(json, "Status", index_status::exists),
    }
}

/// `populateResultGlobalTableWitnessDescription()`.
pub fn global_table_witness_description(json: &PhpArray) -> GlobalTableWitnessDescription {
    GlobalTableWitnessDescription {
        region_name: json::string(json, "RegionName"),
        witness_status: json::enumeration(json, "WitnessStatus", witness_status::exists),
    }
}

/// `populateResultItemCollectionMetrics()`.
pub fn item_collection_metrics(json: &PhpArray) -> ItemCollectionMetrics {
    ItemCollectionMetrics {
        item_collection_key: json::array(json, "ItemCollectionKey").map(attribute_map),
        size_estimate_range_gb: json::array(json, "SizeEstimateRangeGB").map(json::floats),
    }
}

/// `populateResultKeySchemaElement()`.
pub fn key_schema_element(json: &PhpArray) -> KeySchemaElement {
    KeySchemaElement {
        attribute_name: json::string(json, "AttributeName").unwrap_or_default(),
        key_type: json::required_enumeration(json, "KeyType", key_type::exists),
    }
}

/// `populateResultKeysAndAttributes()`.
pub fn keys_and_attributes(json: &PhpArray) -> KeysAndAttributes {
    KeysAndAttributes {
        keys: json::array(json, "Keys").map_or_default(|list| json::items(list, attribute_map)),
        attributes_to_get: json::array(json, "AttributesToGet").map(json::strings),
        consistent_read: json::boolean(json, "ConsistentRead"),
        projection_expression: json::string(json, "ProjectionExpression"),
        expression_attribute_names: json::array(json, "ExpressionAttributeNames")
            .map(json::string_entries),
    }
}

/// `populateResultLocalSecondaryIndexDescription()`.
pub fn local_secondary_index_description(json: &PhpArray) -> LocalSecondaryIndexDescription {
    LocalSecondaryIndexDescription {
        index_name: json::string(json, "IndexName"),
        key_schema: json::array(json, "KeySchema")
            .map(|list| json::items(list, key_schema_element)),
        projection: json::filled(json, "Projection").map(projection),
        index_size_bytes: json::int(json, "IndexSizeBytes"),
        item_count: json::int(json, "ItemCount"),
        index_arn: json::string(json, "IndexArn"),
    }
}

/// `populateResultOnDemandThroughput()`.
pub fn on_demand_throughput(json: &PhpArray) -> OnDemandThroughput {
    OnDemandThroughput {
        max_read_request_units: json::int(json, "MaxReadRequestUnits"),
        max_write_request_units: json::int(json, "MaxWriteRequestUnits"),
    }
}

/// `populateResultOnDemandThroughputOverride()`.
pub fn on_demand_throughput_override(json: &PhpArray) -> OnDemandThroughputOverride {
    OnDemandThroughputOverride {
        max_read_request_units: json::int(json, "MaxReadRequestUnits"),
    }
}

/// `populateResultProjection()`.
pub fn projection(json: &PhpArray) -> Projection {
    Projection {
        projection_type: json::enumeration(json, "ProjectionType", projection_type::exists),
        non_key_attributes: json::array(json, "NonKeyAttributes").map(json::strings),
    }
}

/// `populateResultProvisionedThroughputDescription()`.
pub fn provisioned_throughput_description(json: &PhpArray) -> ProvisionedThroughputDescription {
    ProvisionedThroughputDescription {
        last_increase_date_time: json::date(json, "LastIncreaseDateTime"),
        last_decrease_date_time: json::date(json, "LastDecreaseDateTime"),
        number_of_decreases_today: json::int(json, "NumberOfDecreasesToday"),
        read_capacity_units: json::int(json, "ReadCapacityUnits"),
        write_capacity_units: json::int(json, "WriteCapacityUnits"),
    }
}

/// `populateResultProvisionedThroughputOverride()`.
pub fn provisioned_throughput_override(json: &PhpArray) -> ProvisionedThroughputOverride {
    ProvisionedThroughputOverride {
        read_capacity_units: json::int(json, "ReadCapacityUnits"),
    }
}

/// `populateResultPutRequest()`.
pub fn put_request(json: &PhpArray) -> PutRequest {
    PutRequest {
        item: json::array(json, "Item").map_or_default(attribute_map),
    }
}

/// `populateResultReplicaDescription()`.
pub fn replica_description(json: &PhpArray) -> ReplicaDescription {
    ReplicaDescription {
        region_name: json::string(json, "RegionName"),
        replica_status: json::enumeration(json, "ReplicaStatus", replica_status::exists),
        replica_arn: json::string(json, "ReplicaArn"),
        replica_status_description: json::string(json, "ReplicaStatusDescription"),
        replica_status_percent_progress: json::string(json, "ReplicaStatusPercentProgress"),
        kms_master_key_id: json::string(json, "KMSMasterKeyId"),
        provisioned_throughput_override: json::filled(json, "ProvisionedThroughputOverride")
            .map(provisioned_throughput_override),
        on_demand_throughput_override: json::filled(json, "OnDemandThroughputOverride")
            .map(on_demand_throughput_override),
        warm_throughput: json::filled(json, "WarmThroughput")
            .map(table_warm_throughput_description),
        global_secondary_indexes: json::array(json, "GlobalSecondaryIndexes")
            .map(|list| json::items(list, replica_global_secondary_index_description)),
        replica_inaccessible_date_time: json::date(json, "ReplicaInaccessibleDateTime"),
        replica_table_class_summary: json::filled(json, "ReplicaTableClassSummary")
            .map(table_class_summary),
        global_table_settings_replication_mode: json::enumeration(
            json,
            "GlobalTableSettingsReplicationMode",
            global_table_settings_replication_mode::exists,
        ),
    }
}

/// `populateResultReplicaGlobalSecondaryIndexDescription()`.
pub fn replica_global_secondary_index_description(
    json: &PhpArray,
) -> ReplicaGlobalSecondaryIndexDescription {
    ReplicaGlobalSecondaryIndexDescription {
        index_name: json::string(json, "IndexName"),
        provisioned_throughput_override: json::filled(json, "ProvisionedThroughputOverride")
            .map(provisioned_throughput_override),
        on_demand_throughput_override: json::filled(json, "OnDemandThroughputOverride")
            .map(on_demand_throughput_override),
        warm_throughput: json::filled(json, "WarmThroughput")
            .map(global_secondary_index_warm_throughput_description),
    }
}

/// `populateResultRestoreSummary()`.
pub fn restore_summary(json: &PhpArray) -> RestoreSummary {
    RestoreSummary {
        source_backup_arn: json::string(json, "SourceBackupArn"),
        source_table_arn: json::string(json, "SourceTableArn"),
        restore_date_time: json::required_date(json, "RestoreDateTime"),
        restore_in_progress: json::boolean(json, "RestoreInProgress").unwrap_or_default(),
    }
}

/// `populateResultSSEDescription()`.
pub fn sse_description(json: &PhpArray) -> SseDescription {
    SseDescription {
        status: json::enumeration(json, "Status", sse_status::exists),
        sse_type: json::enumeration(json, "SSEType", sse_type::exists),
        kms_master_key_arn: json::string(json, "KMSMasterKeyArn"),
        inaccessible_encryption_date_time: json::date(json, "InaccessibleEncryptionDateTime"),
    }
}

/// `populateResultSearchSchemaElement()`.
pub fn search_schema_element(json: &PhpArray) -> SearchSchemaElement {
    SearchSchemaElement {
        attribute_name: json::string(json, "AttributeName").unwrap_or_default(),
        search_schema_element_type: json::required_enumeration(
            json,
            "SearchSchemaElementType",
            search_schema_element_type::exists,
        ),
    }
}

/// `populateResultStreamSpecification()`.
pub fn stream_specification(json: &PhpArray) -> StreamSpecification {
    StreamSpecification {
        stream_enabled: json::boolean(json, "StreamEnabled").unwrap_or_default(),
        stream_view_type: json::enumeration(json, "StreamViewType", stream_view_type::exists),
    }
}

/// `populateResultTableClassSummary()`.
pub fn table_class_summary(json: &PhpArray) -> TableClassSummary {
    TableClassSummary {
        table_class: json::enumeration(json, "TableClass", table_class::exists),
        last_update_date_time: json::date(json, "LastUpdateDateTime"),
    }
}

/// `populateResultTableDescription()`.
pub fn table_description(json: &PhpArray) -> TableDescription {
    TableDescription {
        attribute_definitions: json::array(json, "AttributeDefinitions")
            .map(|list| json::items(list, attribute_definition)),
        table_name: json::string(json, "TableName"),
        key_schema: json::array(json, "KeySchema")
            .map(|list| json::items(list, key_schema_element)),
        table_status: json::enumeration(json, "TableStatus", table_status::exists),
        creation_date_time: json::date(json, "CreationDateTime"),
        provisioned_throughput: json::filled(json, "ProvisionedThroughput")
            .map(provisioned_throughput_description),
        table_size_bytes: json::int(json, "TableSizeBytes"),
        item_count: json::int(json, "ItemCount"),
        table_arn: json::string(json, "TableArn"),
        table_id: json::string(json, "TableId"),
        billing_mode_summary: json::filled(json, "BillingModeSummary").map(billing_mode_summary),
        local_secondary_indexes: json::array(json, "LocalSecondaryIndexes")
            .map(|list| json::items(list, local_secondary_index_description)),
        global_secondary_indexes: json::array(json, "GlobalSecondaryIndexes")
            .map(|list| json::items(list, global_secondary_index_description)),
        stream_specification: json::filled(json, "StreamSpecification").map(stream_specification),
        latest_stream_label: json::string(json, "LatestStreamLabel"),
        latest_stream_arn: json::string(json, "LatestStreamArn"),
        global_table_version: json::string(json, "GlobalTableVersion"),
        replicas: json::array(json, "Replicas").map(|list| json::items(list, replica_description)),
        global_table_witnesses: json::array(json, "GlobalTableWitnesses")
            .map(|list| json::items(list, global_table_witness_description)),
        global_table_settings_replication_mode: json::enumeration(
            json,
            "GlobalTableSettingsReplicationMode",
            global_table_settings_replication_mode::exists,
        ),
        restore_summary: json::filled(json, "RestoreSummary").map(restore_summary),
        sse_description: json::filled(json, "SSEDescription").map(sse_description),
        archival_summary: json::filled(json, "ArchivalSummary").map(archival_summary),
        table_class_summary: json::filled(json, "TableClassSummary").map(table_class_summary),
        deletion_protection_enabled: json::boolean(json, "DeletionProtectionEnabled"),
        on_demand_throughput: json::filled(json, "OnDemandThroughput").map(on_demand_throughput),
        warm_throughput: json::filled(json, "WarmThroughput")
            .map(table_warm_throughput_description),
        multi_region_consistency: json::enumeration(
            json,
            "MultiRegionConsistency",
            multi_region_consistency::exists,
        ),
        vector_indexes: json::array(json, "VectorIndexes")
            .map(|list| json::items(list, vector_index_description)),
    }
}

/// `populateResultTableWarmThroughputDescription()`.
pub fn table_warm_throughput_description(json: &PhpArray) -> TableWarmThroughputDescription {
    TableWarmThroughputDescription {
        read_units_per_second: json::int(json, "ReadUnitsPerSecond"),
        write_units_per_second: json::int(json, "WriteUnitsPerSecond"),
        status: json::enumeration(json, "Status", table_status::exists),
    }
}

/// `populateResultTimeToLiveSpecification()`.
pub fn time_to_live_specification(json: &PhpArray) -> TimeToLiveSpecification {
    TimeToLiveSpecification {
        enabled: json::boolean(json, "Enabled").unwrap_or_default(),
        attribute_name: json::string(json, "AttributeName").unwrap_or_default(),
    }
}

/// `populateResultVectorAttributeDefinition()`.
pub fn vector_attribute_definition(json: &PhpArray) -> VectorAttributeDefinition {
    VectorAttributeDefinition {
        attribute_name: json::string(json, "AttributeName").unwrap_or_default(),
    }
}

/// `populateResultVectorCapacity()`.
pub fn vector_capacity(json: &PhpArray) -> VectorCapacity {
    VectorCapacity {
        vector_search_request_bytes: json::float(json, "VectorSearchRequestBytes"),
        vector_write_request_bytes: json::float(json, "VectorWriteRequestBytes"),
    }
}

/// `populateResultVectorIndexDescription()`.
pub fn vector_index_description(json: &PhpArray) -> VectorIndexDescription {
    VectorIndexDescription {
        index_name: json::string(json, "IndexName"),
        search_schema: json::array(json, "SearchSchema")
            .map(|list| json::items(list, search_schema_element)),
        projection: json::filled(json, "Projection").map(projection),
        vector_attribute: json::filled(json, "VectorAttribute").map(vector_attribute_definition),
        dimensions: json::int(json, "Dimensions"),
        distance_function: json::enumeration(
            json,
            "DistanceFunction",
            vector_distance_function::exists,
        ),
        index_status: json::enumeration(json, "IndexStatus", index_status::exists),
        backfilling: json::boolean(json, "Backfilling"),
        index_size_bytes: json::int(json, "IndexSizeBytes"),
        item_count: json::int(json, "ItemCount"),
        index_arn: json::string(json, "IndexArn"),
    }
}

/// `populateResultWriteRequest()`.
pub fn write_request(json: &PhpArray) -> WriteRequest {
    WriteRequest {
        put_request: json::filled(json, "PutRequest").map(put_request),
        delete_request: json::filled(json, "DeleteRequest").map(delete_request),
    }
}
