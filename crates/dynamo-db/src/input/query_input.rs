//! The input of `Query`.
//!
//! Upstream: async-aws/dynamo-db src/Input/QueryInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::{conditional_operator, return_consumed_capacity, select};
use crate::value_object::{AttributeMap, Condition};

/// `QueryInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QueryInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TableName`.
    pub table_name: Option<String>,
    /// `IndexName`.
    pub index_name: Option<String>,
    /// `Select`.
    pub select: Option<String>,
    /// `AttributesToGet`.
    pub attributes_to_get: Option<Vec<String>>,
    /// `Limit`.
    pub limit: Option<i64>,
    /// `ConsistentRead`.
    pub consistent_read: Option<bool>,
    /// `KeyConditions`.
    pub key_conditions: Option<Vec<(String, Condition)>>,
    /// `QueryFilter`.
    pub query_filter: Option<Vec<(String, Condition)>>,
    /// `ConditionalOperator`.
    pub conditional_operator: Option<String>,
    /// `ScanIndexForward`.
    pub scan_index_forward: Option<bool>,
    /// `ExclusiveStartKey`.
    pub exclusive_start_key: Option<AttributeMap>,
    /// `ReturnConsumedCapacity`.
    pub return_consumed_capacity: Option<String>,
    /// `ProjectionExpression`.
    pub projection_expression: Option<String>,
    /// `FilterExpression`.
    pub filter_expression: Option<String>,
    /// `KeyConditionExpression`.
    pub key_condition_expression: Option<String>,
    /// `ExpressionAttributeNames`.
    pub expression_attribute_names: Option<Vec<(String, String)>>,
    /// `ExpressionAttributeValues`.
    pub expression_attribute_values: Option<AttributeMap>,
}

impl QueryInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\QueryInput";

    #[expect(
        clippy::too_many_lines,
        reason = "one entry per field, in the order of the PHP method"
    )]
    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.table_name.as_deref(), "TableName", Self::CLASS)?;
        body.insert(Key::from("TableName"), Value::from(value));
        if let Some(value) = &self.index_name {
            body.insert(Key::from("IndexName"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.select {
            body.insert(
                Key::from("Select"),
                payload::enumeration(
                    value,
                    "Select",
                    Self::CLASS,
                    Enum {
                        name: "Select",
                        exists: select::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.attributes_to_get {
            body.insert(Key::from("AttributesToGet"), payload::strings(value));
        }
        if let Some(value) = self.limit {
            body.insert(Key::from("Limit"), Value::from(value));
        }
        if let Some(value) = self.consistent_read {
            body.insert(Key::from("ConsistentRead"), Value::from(value));
        }
        if let Some(value) = &self.key_conditions {
            body.insert(
                Key::from("KeyConditions"),
                payload::map(value, |value| value.request_body().map(Value::Array))?,
            );
        }
        if let Some(value) = &self.query_filter {
            body.insert(
                Key::from("QueryFilter"),
                payload::map(value, |value| value.request_body().map(Value::Array))?,
            );
        }
        if let Some(value) = &self.conditional_operator {
            body.insert(
                Key::from("ConditionalOperator"),
                payload::enumeration(
                    value,
                    "ConditionalOperator",
                    Self::CLASS,
                    Enum {
                        name: "ConditionalOperator",
                        exists: conditional_operator::exists,
                    },
                )?,
            );
        }
        if let Some(value) = self.scan_index_forward {
            body.insert(Key::from("ScanIndexForward"), Value::from(value));
        }
        if let Some(value) = &self.exclusive_start_key {
            body.insert(
                Key::from("ExclusiveStartKey"),
                payload::map_of(value, |value| Value::Array(value.request_body())),
            );
        }
        if let Some(value) = &self.return_consumed_capacity {
            body.insert(
                Key::from("ReturnConsumedCapacity"),
                payload::enumeration(
                    value,
                    "ReturnConsumedCapacity",
                    Self::CLASS,
                    Enum {
                        name: "ReturnConsumedCapacity",
                        exists: return_consumed_capacity::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.projection_expression {
            body.insert(
                Key::from("ProjectionExpression"),
                Value::from(value.as_str()),
            );
        }
        if let Some(value) = &self.filter_expression {
            body.insert(Key::from("FilterExpression"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.key_condition_expression {
            body.insert(
                Key::from("KeyConditionExpression"),
                Value::from(value.as_str()),
            );
        }
        if let Some(value) = &self.expression_attribute_names {
            body.insert(
                Key::from("ExpressionAttributeNames"),
                payload::map_of(value, |value| Value::from(value.as_str())),
            );
        }
        if let Some(value) = &self.expression_attribute_values {
            body.insert(
                Key::from("ExpressionAttributeValues"),
                payload::map_of(value, |value| Value::Array(value.request_body())),
            );
        }
        Ok(body)
    }
}

impl Input for QueryInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("DynamoDB_20120810.Query", &self.request_body()?)
    }
}
