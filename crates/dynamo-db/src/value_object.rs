//! The `DynamoDB` value objects the ported operations send and read.
//!
//! The required fields of a PHP value object (its constructor throws
//! `Missing required field "X".`) are plain fields here, so that a value
//! cannot be built without them. `TableDescription` keeps only the table
//! fields; the index, replica, restore, encryption, archival, warm
//! throughput and vector index descriptions are not ported.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/AttributeDefinition.php src/ValueObject/AttributeValue.php src/ValueObject/BillingModeSummary.php src/ValueObject/Capacity.php src/ValueObject/ConsumedCapacity.php src/ValueObject/ExpectedAttributeValue.php src/ValueObject/GlobalSecondaryIndex.php src/ValueObject/ItemCollectionMetrics.php src/ValueObject/KeySchemaElement.php src/ValueObject/LocalSecondaryIndex.php src/ValueObject/OnDemandThroughput.php src/ValueObject/Projection.php src/ValueObject/ProvisionedThroughput.php src/ValueObject/ProvisionedThroughputDescription.php src/ValueObject/SSESpecification.php src/ValueObject/StreamSpecification.php src/ValueObject/TableDescription.php src/ValueObject/Tag.php src/ValueObject/VectorCapacity.php src/ValueObject/WarmThroughput.php

use async_aws_core::exception::{Error, Result};
use php_date::DateTimeImmutable;
use php_value::object::StdClass;
use php_value::{Key, PhpArray, Value, base64};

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

/// `VectorCapacity`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct VectorCapacity {
    /// `VectorSearchRequestBytes`.
    pub vector_search_request_bytes: Option<f64>,
    /// `VectorWriteRequestBytes`.
    pub vector_write_request_bytes: Option<f64>,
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
}

/// `ItemCollectionMetrics`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemCollectionMetrics {
    /// `ItemCollectionKey`.
    pub item_collection_key: Option<AttributeMap>,
    /// `SizeEstimateRangeGB`.
    pub size_estimate_range_gb: Option<Vec<f64>>,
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

/// `BillingModeSummary`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BillingModeSummary {
    /// `BillingMode`: a `BillingMode`.
    pub billing_mode: Option<String>,
    /// `LastUpdateToPayPerRequestDateTime`.
    pub last_update_to_pay_per_request_date_time: Option<DateTimeImmutable>,
}

/// `TableDescription`: the table fields (see the module documentation for
/// what is not ported).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TableDescription {
    /// `AttributeDefinitions`.
    pub attribute_definitions: Option<Vec<AttributeDefinition>>,
    /// `TableName`.
    pub table_name: Option<String>,
    /// `KeySchema`.
    pub key_schema: Option<Vec<KeySchemaElement>>,
    /// `TableStatus`: a `TableStatus`.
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
    /// `StreamSpecification`.
    pub stream_specification: Option<StreamSpecification>,
    /// `LatestStreamLabel`.
    pub latest_stream_label: Option<String>,
    /// `LatestStreamArn`.
    pub latest_stream_arn: Option<String>,
    /// `GlobalTableVersion`.
    pub global_table_version: Option<String>,
    /// `GlobalTableSettingsReplicationMode`.
    pub global_table_settings_replication_mode: Option<String>,
    /// `DeletionProtectionEnabled`.
    pub deletion_protection_enabled: Option<bool>,
    /// `OnDemandThroughput`.
    pub on_demand_throughput: Option<OnDemandThroughput>,
    /// `MultiRegionConsistency`.
    pub multi_region_consistency: Option<String>,
}

impl TableDescription {
    /// `getAttributeDefinitions()`.
    #[must_use]
    pub fn get_attribute_definitions(&self) -> &[AttributeDefinition] {
        self.attribute_definitions.as_deref().unwrap_or_default()
    }

    /// `getCreationDateTime()`.
    #[must_use]
    pub const fn get_creation_date_time(&self) -> Option<&DateTimeImmutable> {
        self.creation_date_time.as_ref()
    }

    /// `getKeySchema()`.
    #[must_use]
    pub fn get_key_schema(&self) -> &[KeySchemaElement] {
        self.key_schema.as_deref().unwrap_or_default()
    }

    /// `getTableName()`.
    #[must_use]
    pub fn get_table_name(&self) -> Option<&str> {
        self.table_name.as_deref()
    }

    /// `getTableStatus()`.
    #[must_use]
    pub fn get_table_status(&self) -> Option<&str> {
        self.table_status.as_deref()
    }
}
