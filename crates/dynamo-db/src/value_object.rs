//! The `DynamoDB` value objects the ported operations send and read.
//!
//! The required fields of a PHP value object (its constructor throws
//! `Missing required field "X".`) are plain fields here, so that a value
//! cannot be built without them.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/AttributeDefinition.php src/ValueObject/AttributeValue.php src/ValueObject/BillingModeSummary.php src/ValueObject/Capacity.php src/ValueObject/ConsumedCapacity.php src/ValueObject/ExpectedAttributeValue.php src/ValueObject/GlobalSecondaryIndex.php src/ValueObject/ItemCollectionMetrics.php src/ValueObject/KeySchemaElement.php src/ValueObject/LocalSecondaryIndex.php src/ValueObject/OnDemandThroughput.php src/ValueObject/Projection.php src/ValueObject/ProvisionedThroughput.php src/ValueObject/ProvisionedThroughputDescription.php src/ValueObject/SSESpecification.php src/ValueObject/StreamSpecification.php src/ValueObject/Tag.php src/ValueObject/VectorCapacity.php src/ValueObject/WarmThroughput.php

mod archival_summary;
mod attribute_value_update;
mod cancellation_reason;
mod condition;
mod condition_check;
mod create_global_secondary_index_action;
mod create_global_table_witness_group_member_action;
mod create_replication_group_member_action;
mod create_vector_index_action;
mod delete;
mod delete_global_secondary_index_action;
mod delete_global_table_witness_group_member_action;
mod delete_replication_group_member_action;
mod delete_request;
mod delete_vector_index_action;
mod endpoint;
mod global_secondary_index_description;
mod global_secondary_index_update;
mod global_secondary_index_warm_throughput_description;
mod global_table_witness_description;
mod global_table_witness_group_update;
mod keys_and_attributes;
mod local_secondary_index_description;
mod on_demand_throughput_override;
mod provisioned_throughput_override;
mod put;
mod put_request;
mod replica_description;
mod replica_global_secondary_index;
mod replica_global_secondary_index_description;
mod replication_group_update;
mod restore_summary;
mod search_schema_element;
mod sse_description;
mod table_class_summary;
mod table_description;
mod table_warm_throughput_description;
mod throttling_reason;
mod time_to_live_specification;
mod transact_write_item;
mod update;
mod update_global_secondary_index_action;
mod update_replication_group_member_action;
mod vector_attribute_definition;
mod vector_index;
mod vector_index_description;
mod vector_index_update;
mod write_request;

pub use archival_summary::ArchivalSummary;
pub use attribute_value_update::AttributeValueUpdate;
pub use cancellation_reason::CancellationReason;
pub use condition::Condition;
pub use condition_check::ConditionCheck;
pub use create_global_secondary_index_action::CreateGlobalSecondaryIndexAction;
pub use create_global_table_witness_group_member_action::CreateGlobalTableWitnessGroupMemberAction;
pub use create_replication_group_member_action::CreateReplicationGroupMemberAction;
pub use create_vector_index_action::CreateVectorIndexAction;
pub use delete::Delete;
pub use delete_global_secondary_index_action::DeleteGlobalSecondaryIndexAction;
pub use delete_global_table_witness_group_member_action::DeleteGlobalTableWitnessGroupMemberAction;
pub use delete_replication_group_member_action::DeleteReplicationGroupMemberAction;
pub use delete_request::DeleteRequest;
pub use delete_vector_index_action::DeleteVectorIndexAction;
pub use endpoint::Endpoint;
pub use global_secondary_index_description::GlobalSecondaryIndexDescription;
pub use global_secondary_index_update::GlobalSecondaryIndexUpdate;
pub use global_secondary_index_warm_throughput_description::GlobalSecondaryIndexWarmThroughputDescription;
pub use global_table_witness_description::GlobalTableWitnessDescription;
pub use global_table_witness_group_update::GlobalTableWitnessGroupUpdate;
pub use keys_and_attributes::KeysAndAttributes;
pub use local_secondary_index_description::LocalSecondaryIndexDescription;
pub use on_demand_throughput_override::OnDemandThroughputOverride;
pub use provisioned_throughput_override::ProvisionedThroughputOverride;
pub use put::Put;
pub use put_request::PutRequest;
pub use replica_description::ReplicaDescription;
pub use replica_global_secondary_index::ReplicaGlobalSecondaryIndex;
pub use replica_global_secondary_index_description::ReplicaGlobalSecondaryIndexDescription;
pub use replication_group_update::ReplicationGroupUpdate;
pub use restore_summary::RestoreSummary;
pub use search_schema_element::SearchSchemaElement;
pub use sse_description::SseDescription;
pub use table_class_summary::TableClassSummary;
pub use table_description::TableDescription;
pub use table_warm_throughput_description::TableWarmThroughputDescription;
pub use throttling_reason::ThrottlingReason;
pub use time_to_live_specification::TimeToLiveSpecification;
pub use transact_write_item::TransactWriteItem;
pub use update::Update;
pub use update_global_secondary_index_action::UpdateGlobalSecondaryIndexAction;
pub use update_replication_group_member_action::UpdateReplicationGroupMemberAction;
pub use vector_attribute_definition::VectorAttributeDefinition;
pub use vector_index::VectorIndex;
pub use vector_index_description::VectorIndexDescription;
pub use vector_index_update::VectorIndexUpdate;
pub use write_request::WriteRequest;

use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, base64};

use crate::enums::{
    comparison_operator, key_type, projection_type, scalar_attribute_type, sse_type,
    stream_view_type,
};

/// A map of attribute names to values, in the order PHP's array keeps.
pub type AttributeMap = Vec<(String, AttributeValue)>;

/// `$map[$name] ?? null`.
#[must_use]
pub fn attribute<'a>(map: &'a AttributeMap, name: &str) -> Option<&'a AttributeValue> {
    map.iter()
        .rev()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
}

/// `InvalidArgument('Invalid parameter "<name>" for "<class>". The value
/// "<value>" is not a valid "<enum>".')` unless the value is in the enum.
pub(crate) fn check_enum(
    value: &str,
    exists: fn(&str) -> bool,
    name: &str,
    class: &str,
    enum_name: &str,
) -> Result<()> {
    if exists(value) {
        Ok(())
    } else {
        Err(Error::invalid_argument(format!(
            "Invalid parameter \"{name}\" for \"{class}\". The value \"{value}\" is not a valid \"{enum_name}\"."
        )))
    }
}

/// A list of strings.
pub(crate) fn string_list(values: &[String]) -> Value {
    Value::Array(PhpArray::list(
        values.iter().map(|value| Value::from(value.as_str())),
    ))
}

/// A list of request bodies.
pub(crate) fn body_list<T>(values: &[T], body: impl Fn(&T) -> Result<PhpArray>) -> Result<Value> {
    let mut list = Vec::with_capacity(values.len());
    for value in values {
        list.push(Value::Array(body(value)?));
    }
    Ok(Value::Array(PhpArray::list(list)))
}

/// A map of attribute values: `new \stdClass()` when it is empty, so that
/// it encodes as `{}`.
pub(crate) fn attribute_map_body(map: &AttributeMap) -> Value {
    if map.is_empty() {
        return StdClass::object(PhpArray::new());
    }
    let mut payload = PhpArray::new();
    for (name, value) in map {
        payload.insert(Key::from(name.as_str()), Value::Array(value.request_body()));
    }
    Value::Array(payload)
}

/// A map of strings, `{}` when it is empty.
pub(crate) fn string_map_body(map: &[(String, String)]) -> Value {
    if map.is_empty() {
        return StdClass::object(PhpArray::new());
    }
    let mut payload = PhpArray::new();
    for (name, value) in map {
        payload.insert(Key::from(name.as_str()), Value::from(value.as_str()));
    }
    Value::Array(payload)
}

/// `AttributeValue`: one of the `DynamoDB` data types.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttributeValue {
    /// `S`: a string.
    pub s: Option<String>,
    /// `N`: a number, as a string.
    pub n: Option<String>,
    /// `B`: binary data.
    pub b: Option<Vec<u8>>,
    /// `SS`: a string set.
    pub ss: Option<Vec<String>>,
    /// `NS`: a number set.
    pub ns: Option<Vec<String>>,
    /// `BS`: a binary set.
    pub bs: Option<Vec<Vec<u8>>>,
    /// `M`: a map.
    pub m: Option<AttributeMap>,
    /// `L`: a list.
    pub l: Option<Vec<Self>>,
    /// `NULL`.
    pub null: Option<bool>,
    /// `BOOL`.
    pub bool: Option<bool>,
}

impl AttributeValue {
    /// `new AttributeValue(['S' => $value])`.
    #[must_use]
    pub fn string(value: impl Into<String>) -> Self {
        Self {
            s: Some(value.into()),
            ..Self::default()
        }
    }

    /// `new AttributeValue(['N' => $value])`.
    #[must_use]
    pub fn number(value: impl Into<String>) -> Self {
        Self {
            n: Some(value.into()),
            ..Self::default()
        }
    }

    /// `getB()`.
    #[must_use]
    pub fn get_b(&self) -> Option<&[u8]> {
        self.b.as_deref()
    }

    /// `getBool()`.
    #[must_use]
    pub const fn get_bool(&self) -> Option<bool> {
        self.bool
    }

    /// `getBs()`.
    #[must_use]
    pub fn get_bs(&self) -> &[Vec<u8>] {
        self.bs.as_deref().unwrap_or_default()
    }

    /// `getL()`.
    #[must_use]
    pub fn get_l(&self) -> &[Self] {
        self.l.as_deref().unwrap_or_default()
    }

    /// `getM()`.
    #[must_use]
    pub fn get_m(&self) -> &[(String, Self)] {
        self.m.as_deref().unwrap_or_default()
    }

    /// `getN()`.
    #[must_use]
    pub fn get_n(&self) -> Option<&str> {
        self.n.as_deref()
    }

    /// `getNs()`.
    #[must_use]
    pub fn get_ns(&self) -> &[String] {
        self.ns.as_deref().unwrap_or_default()
    }

    /// `getNull()`.
    #[must_use]
    pub const fn get_null(&self) -> Option<bool> {
        self.null
    }

    /// `getS()`.
    #[must_use]
    pub fn get_s(&self) -> Option<&str> {
        self.s.as_deref()
    }

    /// `getSs()`.
    #[must_use]
    pub fn get_ss(&self) -> &[String] {
        self.ss.as_deref().unwrap_or_default()
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        if let Some(value) = &self.s {
            payload.insert(Key::from("S"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.n {
            payload.insert(Key::from("N"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.b {
            payload.insert(Key::from("B"), Value::from(base64::encode(value)));
        }
        if let Some(values) = &self.ss {
            payload.insert(Key::from("SS"), string_list(values));
        }
        if let Some(values) = &self.ns {
            payload.insert(Key::from("NS"), string_list(values));
        }
        if let Some(values) = &self.bs {
            payload.insert(
                Key::from("BS"),
                Value::Array(PhpArray::list(
                    values
                        .iter()
                        .map(|value| Value::from(base64::encode(value))),
                )),
            );
        }
        if let Some(map) = &self.m {
            payload.insert(Key::from("M"), attribute_map_body(map));
        }
        if let Some(values) = &self.l {
            payload.insert(
                Key::from("L"),
                Value::Array(PhpArray::list(
                    values
                        .iter()
                        .map(|value| Value::Array(value.request_body())),
                )),
            );
        }
        if let Some(value) = self.null {
            payload.insert(Key::from("NULL"), Value::Bool(value));
        }
        if let Some(value) = self.bool {
            payload.insert(Key::from("BOOL"), Value::Bool(value));
        }
        payload
    }
}

/// `AttributeDefinition`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttributeDefinition {
    /// `AttributeName` (required).
    pub attribute_name: String,
    /// `AttributeType` (required): a `ScalarAttributeType`.
    pub attribute_type: String,
}

impl AttributeDefinition {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\ValueObject\\AttributeDefinition";

    /// `new AttributeDefinition(['AttributeName' => …, 'AttributeType' =>
    /// …])`.
    #[must_use]
    pub fn new(attribute_name: impl Into<String>, attribute_type: impl Into<String>) -> Self {
        Self {
            attribute_name: attribute_name.into(),
            attribute_type: attribute_type.into(),
        }
    }

    /// `getAttributeName()`.
    #[must_use]
    pub fn get_attribute_name(&self) -> &str {
        &self.attribute_name
    }

    /// `getAttributeType()`.
    #[must_use]
    pub fn get_attribute_type(&self) -> &str {
        &self.attribute_type
    }

    /// `requestBody()`.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        payload.insert(
            Key::from("AttributeName"),
            Value::from(self.attribute_name.as_str()),
        );
        check_enum(
            &self.attribute_type,
            scalar_attribute_type::exists,
            "AttributeType",
            Self::CLASS,
            "ScalarAttributeType",
        )?;
        payload.insert(
            Key::from("AttributeType"),
            Value::from(self.attribute_type.as_str()),
        );
        Ok(payload)
    }
}

/// `KeySchemaElement`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeySchemaElement {
    /// `AttributeName` (required).
    pub attribute_name: String,
    /// `KeyType` (required): a `KeyType`.
    pub key_type: String,
}

impl KeySchemaElement {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\ValueObject\\KeySchemaElement";

    /// `new KeySchemaElement(['AttributeName' => …, 'KeyType' => …])`.
    #[must_use]
    pub fn new(attribute_name: impl Into<String>, key_type: impl Into<String>) -> Self {
        Self {
            attribute_name: attribute_name.into(),
            key_type: key_type.into(),
        }
    }

    /// `getAttributeName()`.
    #[must_use]
    pub fn get_attribute_name(&self) -> &str {
        &self.attribute_name
    }

    /// `getKeyType()`.
    #[must_use]
    pub fn get_key_type(&self) -> &str {
        &self.key_type
    }

    /// `requestBody()`.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        payload.insert(
            Key::from("AttributeName"),
            Value::from(self.attribute_name.as_str()),
        );
        check_enum(
            &self.key_type,
            key_type::exists,
            "KeyType",
            Self::CLASS,
            "KeyType",
        )?;
        payload.insert(Key::from("KeyType"), Value::from(self.key_type.as_str()));
        Ok(payload)
    }
}

/// `Projection`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Projection {
    /// `ProjectionType`: a `ProjectionType`.
    pub projection_type: Option<String>,
    /// `NonKeyAttributes`.
    pub non_key_attributes: Option<Vec<String>>,
}

impl Projection {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\ValueObject\\Projection";

    /// `requestBody()`.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        if let Some(value) = &self.projection_type {
            check_enum(
                value,
                projection_type::exists,
                "ProjectionType",
                Self::CLASS,
                "ProjectionType",
            )?;
            payload.insert(Key::from("ProjectionType"), Value::from(value.as_str()));
        }
        if let Some(values) = &self.non_key_attributes {
            payload.insert(Key::from("NonKeyAttributes"), string_list(values));
        }
        Ok(payload)
    }

    /// `getNonKeyAttributes()`.
    #[must_use]
    pub fn get_non_key_attributes(&self) -> &[String] {
        self.non_key_attributes.as_deref().unwrap_or_default()
    }

    /// `getProjectionType()`.
    #[must_use]
    pub fn get_projection_type(&self) -> Option<&str> {
        self.projection_type.as_deref()
    }
}

/// `LocalSecondaryIndex`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocalSecondaryIndex {
    /// `IndexName` (required).
    pub index_name: String,
    /// `KeySchema` (required).
    pub key_schema: Vec<KeySchemaElement>,
    /// `Projection` (required).
    pub projection: Projection,
}

impl LocalSecondaryIndex {
    /// `requestBody()`.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        payload.insert(
            Key::from("IndexName"),
            Value::from(self.index_name.as_str()),
        );
        payload.insert(
            Key::from("KeySchema"),
            body_list(&self.key_schema, KeySchemaElement::request_body)?,
        );
        payload.insert(
            Key::from("Projection"),
            Value::Array(self.projection.request_body()?),
        );
        Ok(payload)
    }

    /// `getIndexName()`.
    #[must_use]
    pub fn get_index_name(&self) -> &str {
        &self.index_name
    }

    /// `getKeySchema()`.
    #[must_use]
    pub fn get_key_schema(&self) -> &[KeySchemaElement] {
        &self.key_schema
    }

    /// `getProjection()`.
    #[must_use]
    pub const fn get_projection(&self) -> &Projection {
        &self.projection
    }
}

/// `GlobalSecondaryIndex`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GlobalSecondaryIndex {
    /// `IndexName` (required).
    pub index_name: String,
    /// `KeySchema` (required).
    pub key_schema: Vec<KeySchemaElement>,
    /// `Projection` (required).
    pub projection: Projection,
    /// `ProvisionedThroughput`.
    pub provisioned_throughput: Option<ProvisionedThroughput>,
    /// `OnDemandThroughput`.
    pub on_demand_throughput: Option<OnDemandThroughput>,
    /// `WarmThroughput`.
    pub warm_throughput: Option<WarmThroughput>,
}

impl GlobalSecondaryIndex {
    /// `requestBody()`.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        payload.insert(
            Key::from("IndexName"),
            Value::from(self.index_name.as_str()),
        );
        payload.insert(
            Key::from("KeySchema"),
            body_list(&self.key_schema, KeySchemaElement::request_body)?,
        );
        payload.insert(
            Key::from("Projection"),
            Value::Array(self.projection.request_body()?),
        );
        if let Some(value) = &self.provisioned_throughput {
            payload.insert(
                Key::from("ProvisionedThroughput"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.on_demand_throughput {
            payload.insert(
                Key::from("OnDemandThroughput"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.warm_throughput {
            payload.insert(
                Key::from("WarmThroughput"),
                Value::Array(value.request_body()),
            );
        }
        Ok(payload)
    }

    /// `getIndexName()`.
    #[must_use]
    pub fn get_index_name(&self) -> &str {
        &self.index_name
    }

    /// `getKeySchema()`.
    #[must_use]
    pub fn get_key_schema(&self) -> &[KeySchemaElement] {
        &self.key_schema
    }

    /// `getOnDemandThroughput()`.
    #[must_use]
    pub const fn get_on_demand_throughput(&self) -> Option<&OnDemandThroughput> {
        self.on_demand_throughput.as_ref()
    }

    /// `getProjection()`.
    #[must_use]
    pub const fn get_projection(&self) -> &Projection {
        &self.projection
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
}

/// `ProvisionedThroughput`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProvisionedThroughput {
    /// `ReadCapacityUnits` (required).
    pub read_capacity_units: i64,
    /// `WriteCapacityUnits` (required).
    pub write_capacity_units: i64,
}

impl ProvisionedThroughput {
    /// `getReadCapacityUnits()`.
    #[must_use]
    pub const fn get_read_capacity_units(&self) -> i64 {
        self.read_capacity_units
    }

    /// `getWriteCapacityUnits()`.
    #[must_use]
    pub const fn get_write_capacity_units(&self) -> i64 {
        self.write_capacity_units
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        payload.insert(
            Key::from("ReadCapacityUnits"),
            Value::Int(self.read_capacity_units),
        );
        payload.insert(
            Key::from("WriteCapacityUnits"),
            Value::Int(self.write_capacity_units),
        );
        payload
    }
}

/// `OnDemandThroughput`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OnDemandThroughput {
    /// `MaxReadRequestUnits`.
    pub max_read_request_units: Option<i64>,
    /// `MaxWriteRequestUnits`.
    pub max_write_request_units: Option<i64>,
}

impl OnDemandThroughput {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        if let Some(value) = self.max_read_request_units {
            payload.insert(Key::from("MaxReadRequestUnits"), Value::Int(value));
        }
        if let Some(value) = self.max_write_request_units {
            payload.insert(Key::from("MaxWriteRequestUnits"), Value::Int(value));
        }
        payload
    }

    /// `getMaxReadRequestUnits()`.
    #[must_use]
    pub const fn get_max_read_request_units(&self) -> Option<i64> {
        self.max_read_request_units
    }

    /// `getMaxWriteRequestUnits()`.
    #[must_use]
    pub const fn get_max_write_request_units(&self) -> Option<i64> {
        self.max_write_request_units
    }
}

/// `WarmThroughput`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WarmThroughput {
    /// `ReadUnitsPerSecond`.
    pub read_units_per_second: Option<i64>,
    /// `WriteUnitsPerSecond`.
    pub write_units_per_second: Option<i64>,
}

impl WarmThroughput {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        if let Some(value) = self.read_units_per_second {
            payload.insert(Key::from("ReadUnitsPerSecond"), Value::Int(value));
        }
        if let Some(value) = self.write_units_per_second {
            payload.insert(Key::from("WriteUnitsPerSecond"), Value::Int(value));
        }
        payload
    }

    /// `getReadUnitsPerSecond()`.
    #[must_use]
    pub const fn get_read_units_per_second(&self) -> Option<i64> {
        self.read_units_per_second
    }

    /// `getWriteUnitsPerSecond()`.
    #[must_use]
    pub const fn get_write_units_per_second(&self) -> Option<i64> {
        self.write_units_per_second
    }
}

/// `StreamSpecification`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamSpecification {
    /// `StreamEnabled` (required).
    pub stream_enabled: bool,
    /// `StreamViewType`: a `StreamViewType`.
    pub stream_view_type: Option<String>,
}

impl StreamSpecification {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\ValueObject\\StreamSpecification";

    /// `requestBody()`.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        payload.insert(Key::from("StreamEnabled"), Value::Bool(self.stream_enabled));
        if let Some(value) = &self.stream_view_type {
            check_enum(
                value,
                stream_view_type::exists,
                "StreamViewType",
                Self::CLASS,
                "StreamViewType",
            )?;
            payload.insert(Key::from("StreamViewType"), Value::from(value.as_str()));
        }
        Ok(payload)
    }

    /// `getStreamEnabled()`.
    #[must_use]
    pub const fn get_stream_enabled(&self) -> bool {
        self.stream_enabled
    }

    /// `getStreamViewType()`.
    #[must_use]
    pub fn get_stream_view_type(&self) -> Option<&str> {
        self.stream_view_type.as_deref()
    }
}

/// `SSESpecification`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SseSpecification {
    /// `Enabled`.
    pub enabled: Option<bool>,
    /// `SSEType`: an `SSEType`.
    pub sse_type: Option<String>,
    /// `KMSMasterKeyId`.
    pub kms_master_key_id: Option<String>,
}

impl SseSpecification {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\ValueObject\\SSESpecification";

    /// `requestBody()`.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        if let Some(value) = self.enabled {
            payload.insert(Key::from("Enabled"), Value::Bool(value));
        }
        if let Some(value) = &self.sse_type {
            check_enum(value, sse_type::exists, "SSEType", Self::CLASS, "SSEType")?;
            payload.insert(Key::from("SSEType"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.kms_master_key_id {
            payload.insert(Key::from("KMSMasterKeyId"), Value::from(value.as_str()));
        }
        Ok(payload)
    }

    /// `getEnabled()`.
    #[must_use]
    pub const fn get_enabled(&self) -> Option<bool> {
        self.enabled
    }

    /// `getKMSMasterKeyId()`.
    #[must_use]
    pub fn get_kms_master_key_id(&self) -> Option<&str> {
        self.kms_master_key_id.as_deref()
    }

    /// `getSSEType()`.
    #[must_use]
    pub fn get_sse_type(&self) -> Option<&str> {
        self.sse_type.as_deref()
    }
}

/// `Tag`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tag {
    /// `Key` (required).
    pub key: String,
    /// `Value` (required).
    pub value: String,
}

impl Tag {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        payload.insert(Key::from("Key"), Value::from(self.key.as_str()));
        payload.insert(Key::from("Value"), Value::from(self.value.as_str()));
        payload
    }

    /// `getKey()`.
    #[must_use]
    pub fn get_key(&self) -> &str {
        &self.key
    }

    /// `getValue()`.
    #[must_use]
    pub fn get_value(&self) -> &str {
        &self.value
    }
}

/// `ExpectedAttributeValue`: a legacy condition of `Expected`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExpectedAttributeValue {
    /// `Value`.
    pub value: Option<AttributeValue>,
    /// `Exists`.
    pub exists: Option<bool>,
    /// `ComparisonOperator`: a `ComparisonOperator`.
    pub comparison_operator: Option<String>,
    /// `AttributeValueList`.
    pub attribute_value_list: Option<Vec<AttributeValue>>,
}

impl ExpectedAttributeValue {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\ValueObject\\ExpectedAttributeValue";

    /// `requestBody()`.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        if let Some(value) = &self.value {
            payload.insert(Key::from("Value"), Value::Array(value.request_body()));
        }
        if let Some(value) = self.exists {
            payload.insert(Key::from("Exists"), Value::Bool(value));
        }
        if let Some(value) = &self.comparison_operator {
            check_enum(
                value,
                comparison_operator::exists,
                "ComparisonOperator",
                Self::CLASS,
                "ComparisonOperator",
            )?;
            payload.insert(Key::from("ComparisonOperator"), Value::from(value.as_str()));
        }
        if let Some(values) = &self.attribute_value_list {
            payload.insert(
                Key::from("AttributeValueList"),
                Value::Array(PhpArray::list(
                    values
                        .iter()
                        .map(|value| Value::Array(value.request_body())),
                )),
            );
        }
        Ok(payload)
    }

    /// `getAttributeValueList()`.
    #[must_use]
    pub fn get_attribute_value_list(&self) -> &[AttributeValue] {
        self.attribute_value_list.as_deref().unwrap_or_default()
    }

    /// `getComparisonOperator()`.
    #[must_use]
    pub fn get_comparison_operator(&self) -> Option<&str> {
        self.comparison_operator.as_deref()
    }

    /// `getExists()`.
    #[must_use]
    pub const fn get_exists(&self) -> Option<bool> {
        self.exists
    }

    /// `getValue()`.
    #[must_use]
    pub const fn get_value(&self) -> Option<&AttributeValue> {
        self.value.as_ref()
    }
}

/// `Capacity`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[expect(
    clippy::struct_field_names,
    reason = "the fields keep the upstream names ReadCapacityUnits, WriteCapacityUnits and CapacityUnits"
)]
pub struct Capacity {
    /// `ReadCapacityUnits`.
    pub read_capacity_units: Option<f64>,
    /// `WriteCapacityUnits`.
    pub write_capacity_units: Option<f64>,
    /// `CapacityUnits`.
    pub capacity_units: Option<f64>,
}

impl Capacity {
    /// `getCapacityUnits()`.
    #[must_use]
    pub const fn get_capacity_units(&self) -> Option<f64> {
        self.capacity_units
    }

    /// `getReadCapacityUnits()`.
    #[must_use]
    pub const fn get_read_capacity_units(&self) -> Option<f64> {
        self.read_capacity_units
    }

    /// `getWriteCapacityUnits()`.
    #[must_use]
    pub const fn get_write_capacity_units(&self) -> Option<f64> {
        self.write_capacity_units
    }
}

/// `VectorCapacity`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct VectorCapacity {
    /// `VectorSearchRequestBytes`.
    pub vector_search_request_bytes: Option<f64>,
    /// `VectorWriteRequestBytes`.
    pub vector_write_request_bytes: Option<f64>,
}

impl VectorCapacity {
    /// `getVectorSearchRequestBytes()`.
    #[must_use]
    pub const fn get_vector_search_request_bytes(&self) -> Option<f64> {
        self.vector_search_request_bytes
    }

    /// `getVectorWriteRequestBytes()`.
    #[must_use]
    pub const fn get_vector_write_request_bytes(&self) -> Option<f64> {
        self.vector_write_request_bytes
    }
}

/// `ConsumedCapacity`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConsumedCapacity {
    /// `TableName`.
    pub table_name: Option<String>,
    /// `CapacityUnits`.
    pub capacity_units: Option<f64>,
    /// `ReadCapacityUnits`.
    pub read_capacity_units: Option<f64>,
    /// `WriteCapacityUnits`.
    pub write_capacity_units: Option<f64>,
    /// `Table`.
    pub table: Option<Capacity>,
    /// `LocalSecondaryIndexes`: index name => capacity.
    pub local_secondary_indexes: Option<Vec<(String, Capacity)>>,
    /// `GlobalSecondaryIndexes`: index name => capacity.
    pub global_secondary_indexes: Option<Vec<(String, Capacity)>>,
    /// `VectorIndexes`: index name => capacity.
    pub vector_indexes: Option<Vec<(String, VectorCapacity)>>,
}

impl ConsumedCapacity {
    /// `getCapacityUnits()`.
    #[must_use]
    pub const fn get_capacity_units(&self) -> Option<f64> {
        self.capacity_units
    }

    /// `getTableName()`.
    #[must_use]
    pub fn get_table_name(&self) -> Option<&str> {
        self.table_name.as_deref()
    }

    /// `getGlobalSecondaryIndexes()`.
    #[must_use]
    pub fn get_global_secondary_indexes(&self) -> &[(String, Capacity)] {
        self.global_secondary_indexes.as_deref().unwrap_or_default()
    }

    /// `getLocalSecondaryIndexes()`.
    #[must_use]
    pub fn get_local_secondary_indexes(&self) -> &[(String, Capacity)] {
        self.local_secondary_indexes.as_deref().unwrap_or_default()
    }

    /// `getReadCapacityUnits()`.
    #[must_use]
    pub const fn get_read_capacity_units(&self) -> Option<f64> {
        self.read_capacity_units
    }

    /// `getTable()`.
    #[must_use]
    pub const fn get_table(&self) -> Option<&Capacity> {
        self.table.as_ref()
    }

    /// `getVectorIndexes()`.
    #[must_use]
    pub fn get_vector_indexes(&self) -> &[(String, VectorCapacity)] {
        self.vector_indexes.as_deref().unwrap_or_default()
    }

    /// `getWriteCapacityUnits()`.
    #[must_use]
    pub const fn get_write_capacity_units(&self) -> Option<f64> {
        self.write_capacity_units
    }
}

/// `ItemCollectionMetrics`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemCollectionMetrics {
    /// `ItemCollectionKey`.
    pub item_collection_key: Option<AttributeMap>,
    /// `SizeEstimateRangeGB`.
    pub size_estimate_range_gb: Option<Vec<f64>>,
}

impl ItemCollectionMetrics {
    /// `getItemCollectionKey()`.
    #[must_use]
    pub fn get_item_collection_key(&self) -> &[(String, AttributeValue)] {
        self.item_collection_key.as_deref().unwrap_or_default()
    }

    /// `getSizeEstimateRangeGB()`.
    #[must_use]
    pub fn get_size_estimate_range_gb(&self) -> &[f64] {
        self.size_estimate_range_gb.as_deref().unwrap_or_default()
    }
}

/// `ProvisionedThroughputDescription`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProvisionedThroughputDescription {
    /// `LastIncreaseDateTime`.
    pub last_increase_date_time: Option<DateTimeImmutable>,
    /// `LastDecreaseDateTime`.
    pub last_decrease_date_time: Option<DateTimeImmutable>,
    /// `NumberOfDecreasesToday`.
    pub number_of_decreases_today: Option<i64>,
    /// `ReadCapacityUnits`.
    pub read_capacity_units: Option<i64>,
    /// `WriteCapacityUnits`.
    pub write_capacity_units: Option<i64>,
}

impl ProvisionedThroughputDescription {
    /// `getLastDecreaseDateTime()`.
    #[must_use]
    pub const fn get_last_decrease_date_time(&self) -> Option<&DateTimeImmutable> {
        self.last_decrease_date_time.as_ref()
    }

    /// `getLastIncreaseDateTime()`.
    #[must_use]
    pub const fn get_last_increase_date_time(&self) -> Option<&DateTimeImmutable> {
        self.last_increase_date_time.as_ref()
    }

    /// `getNumberOfDecreasesToday()`.
    #[must_use]
    pub const fn get_number_of_decreases_today(&self) -> Option<i64> {
        self.number_of_decreases_today
    }

    /// `getReadCapacityUnits()`.
    #[must_use]
    pub const fn get_read_capacity_units(&self) -> Option<i64> {
        self.read_capacity_units
    }

    /// `getWriteCapacityUnits()`.
    #[must_use]
    pub const fn get_write_capacity_units(&self) -> Option<i64> {
        self.write_capacity_units
    }
}

/// `BillingModeSummary`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BillingModeSummary {
    /// `BillingMode`: a `BillingMode`.
    pub billing_mode: Option<String>,
    /// `LastUpdateToPayPerRequestDateTime`.
    pub last_update_to_pay_per_request_date_time: Option<DateTimeImmutable>,
}

impl BillingModeSummary {
    /// `getBillingMode()`.
    #[must_use]
    pub fn get_billing_mode(&self) -> Option<&str> {
        self.billing_mode.as_deref()
    }

    /// `getLastUpdateToPayPerRequestDateTime()`.
    #[must_use]
    pub const fn get_last_update_to_pay_per_request_date_time(&self) -> Option<&DateTimeImmutable> {
        self.last_update_to_pay_per_request_date_time.as_ref()
    }
}
