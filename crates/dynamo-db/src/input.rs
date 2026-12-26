//! The inputs of the ported `DynamoDB` operations. Each builds an
//! `application/x-amz-json-1.0` request whose `X-Amz-Target` names the
//! operation.
//!
//! Upstream: async-aws/dynamo-db src/Input/CreateTableInput.php src/Input/DeleteItemInput.php src/Input/DescribeTableInput.php src/Input/GetItemInput.php src/Input/PutItemInput.php

mod batch_get_item_input;
mod batch_write_item_input;
mod delete_table_input;
mod describe_endpoints_request;
mod execute_statement_input;
mod list_tables_input;
mod query_input;
mod scan_input;
mod transact_write_items_input;
mod update_item_input;
mod update_table_input;
mod update_time_to_live_input;

pub use batch_get_item_input::BatchGetItemInput;
pub use batch_write_item_input::BatchWriteItemInput;
pub use delete_table_input::DeleteTableInput;
pub use describe_endpoints_request::DescribeEndpointsRequest;
pub use execute_statement_input::ExecuteStatementInput;
pub use list_tables_input::ListTablesInput;
pub use query_input::QueryInput;
pub use scan_input::ScanInput;
pub use transact_write_items_input::TransactWriteItemsInput;
pub use update_item_input::UpdateItemInput;
pub use update_table_input::UpdateTableInput;
pub use update_time_to_live_input::UpdateTimeToLiveInput;

use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::{
    billing_mode, conditional_operator, global_table_settings_replication_mode,
    return_consumed_capacity, return_item_collection_metrics, return_value,
    return_values_on_condition_check_failure, table_class,
};
use crate::value_object::{
    AttributeDefinition, AttributeMap, ExpectedAttributeValue, GlobalSecondaryIndex,
    KeySchemaElement, LocalSecondaryIndex, OnDemandThroughput, ProvisionedThroughput,
    SseSpecification, StreamSpecification, Tag, VectorIndex, WarmThroughput, attribute_map_body,
    body_list, check_enum, string_list, string_map_body,
};

/// The `X-Amz-Target` prefix of the `DynamoDB` operations.
const TARGET: &str = "DynamoDB_20120810";

/// `InvalidArgument('Missing parameter "<name>" for "<class>". The value
/// cannot be null.')`.
fn missing(name: &str, class: &str) -> Error {
    Error::invalid_argument(format!(
        "Missing parameter \"{name}\" for \"{class}\". The value cannot be null."
    ))
}

/// A required field of the payload.
fn required<'a, T>(value: Option<&'a T>, name: &str, class: &str) -> Result<&'a T>
where
    T: ?Sized,
{
    value.ok_or_else(|| missing(name, class))
}

/// An optional enum field: checked, then added.
fn enum_field(
    payload: &mut PhpArray,
    value: Option<&str>,
    exists: fn(&str) -> bool,
    name: &str,
    class: &str,
    enum_name: &str,
) -> Result<()> {
    if let Some(value) = value {
        check_enum(value, exists, name, class, enum_name)?;
        payload.insert(Key::from(name), Value::from(value));
    }
    Ok(())
}

/// The map of `Expected` conditions, `{}` when it is empty.
fn expected_body(expected: &[(String, ExpectedAttributeValue)]) -> Result<Value> {
    if expected.is_empty() {
        return Ok(StdClass::object(PhpArray::new()));
    }
    let mut payload = PhpArray::new();
    for (name, value) in expected {
        payload.insert(
            Key::from(name.as_str()),
            Value::Array(value.request_body()?),
        );
    }
    Ok(Value::Array(payload))
}

/// `CreateTableInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateTableInput {
    /// `@region`.
    pub region: Option<String>,
    /// `AttributeDefinitions`.
    pub attribute_definitions: Option<Vec<AttributeDefinition>>,
    /// `TableName` (required).
    pub table_name: Option<String>,
    /// `KeySchema`.
    pub key_schema: Option<Vec<KeySchemaElement>>,
    /// `LocalSecondaryIndexes`.
    pub local_secondary_indexes: Option<Vec<LocalSecondaryIndex>>,
    /// `GlobalSecondaryIndexes`.
    pub global_secondary_indexes: Option<Vec<GlobalSecondaryIndex>>,
    /// `BillingMode`: a `BillingMode`.
    pub billing_mode: Option<String>,
    /// `ProvisionedThroughput`.
    pub provisioned_throughput: Option<ProvisionedThroughput>,
    /// `StreamSpecification`.
    pub stream_specification: Option<StreamSpecification>,
    /// `SSESpecification`.
    pub sse_specification: Option<SseSpecification>,
    /// `Tags`.
    pub tags: Option<Vec<Tag>>,
    /// `TableClass`: a `TableClass`.
    pub table_class: Option<String>,
    /// `DeletionProtectionEnabled`.
    pub deletion_protection_enabled: Option<bool>,
    /// `WarmThroughput`.
    pub warm_throughput: Option<WarmThroughput>,
    /// `ResourcePolicy`.
    pub resource_policy: Option<String>,
    /// `OnDemandThroughput`.
    pub on_demand_throughput: Option<OnDemandThroughput>,
    /// `GlobalTableSourceArn`.
    pub global_table_source_arn: Option<String>,
    /// `GlobalTableSettingsReplicationMode`.
    pub global_table_settings_replication_mode: Option<String>,
    /// `VectorIndexes`.
    pub vector_indexes: Option<Vec<VectorIndex>>,
}

impl CreateTableInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\CreateTableInput";

    #[expect(
        clippy::too_many_lines,
        reason = "one entry per field, in the order of the PHP method"
    )]
    fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        if let Some(values) = &self.attribute_definitions {
            payload.insert(
                Key::from("AttributeDefinitions"),
                body_list(values, AttributeDefinition::request_body)?,
            );
        }
        let table_name = required(self.table_name.as_deref(), "TableName", Self::CLASS)?;
        payload.insert(Key::from("TableName"), Value::from(table_name));
        if let Some(values) = &self.key_schema {
            payload.insert(
                Key::from("KeySchema"),
                body_list(values, KeySchemaElement::request_body)?,
            );
        }
        if let Some(values) = &self.local_secondary_indexes {
            payload.insert(
                Key::from("LocalSecondaryIndexes"),
                body_list(values, LocalSecondaryIndex::request_body)?,
            );
        }
        if let Some(values) = &self.global_secondary_indexes {
            payload.insert(
                Key::from("GlobalSecondaryIndexes"),
                body_list(values, GlobalSecondaryIndex::request_body)?,
            );
        }
        enum_field(
            &mut payload,
            self.billing_mode.as_deref(),
            billing_mode::exists,
            "BillingMode",
            Self::CLASS,
            "BillingMode",
        )?;
        if let Some(value) = &self.provisioned_throughput {
            payload.insert(
                Key::from("ProvisionedThroughput"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.stream_specification {
            payload.insert(
                Key::from("StreamSpecification"),
                Value::Array(value.request_body()?),
            );
        }
        if let Some(value) = &self.sse_specification {
            payload.insert(
                Key::from("SSESpecification"),
                Value::Array(value.request_body()?),
            );
        }
        if let Some(values) = &self.tags {
            payload.insert(
                Key::from("Tags"),
                body_list(values, |tag| Ok(tag.request_body()))?,
            );
        }
        enum_field(
            &mut payload,
            self.table_class.as_deref(),
            table_class::exists,
            "TableClass",
            Self::CLASS,
            "TableClass",
        )?;
        if let Some(value) = self.deletion_protection_enabled {
            payload.insert(Key::from("DeletionProtectionEnabled"), Value::Bool(value));
        }
        if let Some(value) = &self.warm_throughput {
            payload.insert(
                Key::from("WarmThroughput"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.resource_policy {
            payload.insert(Key::from("ResourcePolicy"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.on_demand_throughput {
            payload.insert(
                Key::from("OnDemandThroughput"),
                Value::Array(value.request_body()),
            );
        }
        if let Some(value) = &self.global_table_source_arn {
            payload.insert(
                Key::from("GlobalTableSourceArn"),
                Value::from(value.as_str()),
            );
        }
        enum_field(
            &mut payload,
            self.global_table_settings_replication_mode.as_deref(),
            global_table_settings_replication_mode::exists,
            "GlobalTableSettingsReplicationMode",
            Self::CLASS,
            "GlobalTableSettingsReplicationMode",
        )?;
        if let Some(values) = &self.vector_indexes {
            payload.insert(
                Key::from("VectorIndexes"),
                body_list(values, VectorIndex::request_body)?,
            );
        }
        Ok(payload)
    }
}

impl Input for CreateTableInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request(&format!("{TARGET}.CreateTable"), &self.request_body()?)
    }
}

/// `DeleteItemInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteItemInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TableName` (required).
    pub table_name: Option<String>,
    /// `Key` (required).
    pub key: Option<AttributeMap>,
    /// `Expected`.
    pub expected: Option<Vec<(String, ExpectedAttributeValue)>>,
    /// `ConditionalOperator`: a `ConditionalOperator`.
    pub conditional_operator: Option<String>,
    /// `ReturnValues`: a `ReturnValue`.
    pub return_values: Option<String>,
    /// `ReturnConsumedCapacity`.
    pub return_consumed_capacity: Option<String>,
    /// `ReturnItemCollectionMetrics`.
    pub return_item_collection_metrics: Option<String>,
    /// `ConditionExpression`.
    pub condition_expression: Option<String>,
    /// `ExpressionAttributeNames`.
    pub expression_attribute_names: Option<Vec<(String, String)>>,
    /// `ExpressionAttributeValues`.
    pub expression_attribute_values: Option<AttributeMap>,
    /// `ReturnValuesOnConditionCheckFailure`.
    pub return_values_on_condition_check_failure: Option<String>,
}

impl DeleteItemInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\DeleteItemInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        let table_name = required(self.table_name.as_deref(), "TableName", Self::CLASS)?;
        payload.insert(Key::from("TableName"), Value::from(table_name));
        let key = required(self.key.as_ref(), "Key", Self::CLASS)?;
        payload.insert(Key::from("Key"), attribute_map_body(key));
        if let Some(expected) = &self.expected {
            payload.insert(Key::from("Expected"), expected_body(expected)?);
        }
        enum_field(
            &mut payload,
            self.conditional_operator.as_deref(),
            conditional_operator::exists,
            "ConditionalOperator",
            Self::CLASS,
            "ConditionalOperator",
        )?;
        enum_field(
            &mut payload,
            self.return_values.as_deref(),
            return_value::exists,
            "ReturnValues",
            Self::CLASS,
            "ReturnValue",
        )?;
        enum_field(
            &mut payload,
            self.return_consumed_capacity.as_deref(),
            return_consumed_capacity::exists,
            "ReturnConsumedCapacity",
            Self::CLASS,
            "ReturnConsumedCapacity",
        )?;
        enum_field(
            &mut payload,
            self.return_item_collection_metrics.as_deref(),
            return_item_collection_metrics::exists,
            "ReturnItemCollectionMetrics",
            Self::CLASS,
            "ReturnItemCollectionMetrics",
        )?;
        if let Some(value) = &self.condition_expression {
            payload.insert(
                Key::from("ConditionExpression"),
                Value::from(value.as_str()),
            );
        }
        if let Some(names) = &self.expression_attribute_names {
            payload.insert(
                Key::from("ExpressionAttributeNames"),
                string_map_body(names),
            );
        }
        if let Some(values) = &self.expression_attribute_values {
            payload.insert(
                Key::from("ExpressionAttributeValues"),
                attribute_map_body(values),
            );
        }
        enum_field(
            &mut payload,
            self.return_values_on_condition_check_failure.as_deref(),
            return_values_on_condition_check_failure::exists,
            "ReturnValuesOnConditionCheckFailure",
            Self::CLASS,
            "ReturnValuesOnConditionCheckFailure",
        )?;
        Ok(payload)
    }
}

impl Input for DeleteItemInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request(&format!("{TARGET}.DeleteItem"), &self.request_body()?)
    }
}

/// `DescribeTableInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DescribeTableInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TableName` (required).
    pub table_name: Option<String>,
}

impl DescribeTableInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\DescribeTableInput";
}

impl Input for DescribeTableInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let mut payload = PhpArray::new();
        let table_name = required(self.table_name.as_deref(), "TableName", Self::CLASS)?;
        payload.insert(Key::from("TableName"), Value::from(table_name));
        json_rpc_request(&format!("{TARGET}.DescribeTable"), &payload)
    }
}

/// `GetItemInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetItemInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TableName` (required).
    pub table_name: Option<String>,
    /// `Key` (required).
    pub key: Option<AttributeMap>,
    /// `AttributesToGet`.
    pub attributes_to_get: Option<Vec<String>>,
    /// `ConsistentRead`.
    pub consistent_read: Option<bool>,
    /// `ReturnConsumedCapacity`.
    pub return_consumed_capacity: Option<String>,
    /// `ProjectionExpression`.
    pub projection_expression: Option<String>,
    /// `ExpressionAttributeNames`.
    pub expression_attribute_names: Option<Vec<(String, String)>>,
}

impl GetItemInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\GetItemInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        let table_name = required(self.table_name.as_deref(), "TableName", Self::CLASS)?;
        payload.insert(Key::from("TableName"), Value::from(table_name));
        let key = required(self.key.as_ref(), "Key", Self::CLASS)?;
        payload.insert(Key::from("Key"), attribute_map_body(key));
        if let Some(values) = &self.attributes_to_get {
            payload.insert(Key::from("AttributesToGet"), string_list(values));
        }
        if let Some(value) = self.consistent_read {
            payload.insert(Key::from("ConsistentRead"), Value::Bool(value));
        }
        enum_field(
            &mut payload,
            self.return_consumed_capacity.as_deref(),
            return_consumed_capacity::exists,
            "ReturnConsumedCapacity",
            Self::CLASS,
            "ReturnConsumedCapacity",
        )?;
        if let Some(value) = &self.projection_expression {
            payload.insert(
                Key::from("ProjectionExpression"),
                Value::from(value.as_str()),
            );
        }
        if let Some(names) = &self.expression_attribute_names {
            payload.insert(
                Key::from("ExpressionAttributeNames"),
                string_map_body(names),
            );
        }
        Ok(payload)
    }
}

impl Input for GetItemInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request(&format!("{TARGET}.GetItem"), &self.request_body()?)
    }
}

/// `PutItemInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PutItemInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TableName` (required).
    pub table_name: Option<String>,
    /// `Item` (required).
    pub item: Option<AttributeMap>,
    /// `Expected`.
    pub expected: Option<Vec<(String, ExpectedAttributeValue)>>,
    /// `ReturnValues`: a `ReturnValue`.
    pub return_values: Option<String>,
    /// `ReturnConsumedCapacity`.
    pub return_consumed_capacity: Option<String>,
    /// `ReturnItemCollectionMetrics`.
    pub return_item_collection_metrics: Option<String>,
    /// `ConditionalOperator`: a `ConditionalOperator`.
    pub conditional_operator: Option<String>,
    /// `ConditionExpression`.
    pub condition_expression: Option<String>,
    /// `ExpressionAttributeNames`.
    pub expression_attribute_names: Option<Vec<(String, String)>>,
    /// `ExpressionAttributeValues`.
    pub expression_attribute_values: Option<AttributeMap>,
    /// `ReturnValuesOnConditionCheckFailure`.
    pub return_values_on_condition_check_failure: Option<String>,
}

impl PutItemInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\PutItemInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut payload = PhpArray::new();
        let table_name = required(self.table_name.as_deref(), "TableName", Self::CLASS)?;
        payload.insert(Key::from("TableName"), Value::from(table_name));
        let item = required(self.item.as_ref(), "Item", Self::CLASS)?;
        payload.insert(Key::from("Item"), attribute_map_body(item));
        if let Some(expected) = &self.expected {
            payload.insert(Key::from("Expected"), expected_body(expected)?);
        }
        enum_field(
            &mut payload,
            self.return_values.as_deref(),
            return_value::exists,
            "ReturnValues",
            Self::CLASS,
            "ReturnValue",
        )?;
        enum_field(
            &mut payload,
            self.return_consumed_capacity.as_deref(),
            return_consumed_capacity::exists,
            "ReturnConsumedCapacity",
            Self::CLASS,
            "ReturnConsumedCapacity",
        )?;
        enum_field(
            &mut payload,
            self.return_item_collection_metrics.as_deref(),
            return_item_collection_metrics::exists,
            "ReturnItemCollectionMetrics",
            Self::CLASS,
            "ReturnItemCollectionMetrics",
        )?;
        enum_field(
            &mut payload,
            self.conditional_operator.as_deref(),
            conditional_operator::exists,
            "ConditionalOperator",
            Self::CLASS,
            "ConditionalOperator",
        )?;
        if let Some(value) = &self.condition_expression {
            payload.insert(
                Key::from("ConditionExpression"),
                Value::from(value.as_str()),
            );
        }
        if let Some(names) = &self.expression_attribute_names {
            payload.insert(
                Key::from("ExpressionAttributeNames"),
                string_map_body(names),
            );
        }
        if let Some(values) = &self.expression_attribute_values {
            payload.insert(
                Key::from("ExpressionAttributeValues"),
                attribute_map_body(values),
            );
        }
        enum_field(
            &mut payload,
            self.return_values_on_condition_check_failure.as_deref(),
            return_values_on_condition_check_failure::exists,
            "ReturnValuesOnConditionCheckFailure",
            Self::CLASS,
            "ReturnValuesOnConditionCheckFailure",
        )?;
        Ok(payload)
    }
}

impl Input for PutItemInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request(&format!("{TARGET}.PutItem"), &self.request_body()?)
    }
}
