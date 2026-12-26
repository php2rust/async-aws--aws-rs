//! The input of `UpdateItem`.
//!
//! Upstream: async-aws/dynamo-db src/Input/UpdateItemInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::{
    conditional_operator, return_consumed_capacity, return_item_collection_metrics, return_value,
    return_values_on_condition_check_failure,
};
use crate::value_object::{AttributeMap, AttributeValueUpdate, ExpectedAttributeValue};

/// `UpdateItemInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateItemInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TableName`.
    pub table_name: Option<String>,
    /// `Key`.
    pub key: Option<AttributeMap>,
    /// `AttributeUpdates`.
    pub attribute_updates: Option<Vec<(String, AttributeValueUpdate)>>,
    /// `Expected`.
    pub expected: Option<Vec<(String, ExpectedAttributeValue)>>,
    /// `ConditionalOperator`.
    pub conditional_operator: Option<String>,
    /// `ReturnValues`.
    pub return_values: Option<String>,
    /// `ReturnConsumedCapacity`.
    pub return_consumed_capacity: Option<String>,
    /// `ReturnItemCollectionMetrics`.
    pub return_item_collection_metrics: Option<String>,
    /// `UpdateExpression`.
    pub update_expression: Option<String>,
    /// `ConditionExpression`.
    pub condition_expression: Option<String>,
    /// `ExpressionAttributeNames`.
    pub expression_attribute_names: Option<Vec<(String, String)>>,
    /// `ExpressionAttributeValues`.
    pub expression_attribute_values: Option<AttributeMap>,
    /// `ReturnValuesOnConditionCheckFailure`.
    pub return_values_on_condition_check_failure: Option<String>,
}

impl UpdateItemInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\UpdateItemInput";

    #[expect(
        clippy::too_many_lines,
        reason = "one entry per field, in the order of the PHP method"
    )]
    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.table_name.as_deref(), "TableName", Self::CLASS)?;
        body.insert(Key::from("TableName"), Value::from(value));
        let value = payload::required(self.key.as_deref(), "Key", Self::CLASS)?;
        body.insert(
            Key::from("Key"),
            payload::map_of(value, |value| Value::Array(value.request_body())),
        );
        if let Some(value) = &self.attribute_updates {
            body.insert(
                Key::from("AttributeUpdates"),
                payload::map(value, |value| value.request_body().map(Value::Array))?,
            );
        }
        if let Some(value) = &self.expected {
            body.insert(
                Key::from("Expected"),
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
        if let Some(value) = &self.return_values {
            body.insert(
                Key::from("ReturnValues"),
                payload::enumeration(
                    value,
                    "ReturnValues",
                    Self::CLASS,
                    Enum {
                        name: "ReturnValue",
                        exists: return_value::exists,
                    },
                )?,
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
        if let Some(value) = &self.return_item_collection_metrics {
            body.insert(
                Key::from("ReturnItemCollectionMetrics"),
                payload::enumeration(
                    value,
                    "ReturnItemCollectionMetrics",
                    Self::CLASS,
                    Enum {
                        name: "ReturnItemCollectionMetrics",
                        exists: return_item_collection_metrics::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.update_expression {
            body.insert(Key::from("UpdateExpression"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.condition_expression {
            body.insert(
                Key::from("ConditionExpression"),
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
        if let Some(value) = &self.return_values_on_condition_check_failure {
            body.insert(
                Key::from("ReturnValuesOnConditionCheckFailure"),
                payload::enumeration(
                    value,
                    "ReturnValuesOnConditionCheckFailure",
                    Self::CLASS,
                    Enum {
                        name: "ReturnValuesOnConditionCheckFailure",
                        exists: return_values_on_condition_check_failure::exists,
                    },
                )?,
            );
        }
        Ok(body)
    }
}

impl Input for UpdateItemInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("DynamoDB_20120810.UpdateItem", &self.request_body()?)
    }
}
