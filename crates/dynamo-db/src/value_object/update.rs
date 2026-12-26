//! `Update`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/Update.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{AttributeMap, AttributeValue};
use crate::enums::return_values_on_condition_check_failure;

/// `Update`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_field_names,
    reason = "the fields keep the upstream names"
)]
pub struct Update {
    /// `Key`.
    pub key: AttributeMap,
    /// `UpdateExpression`.
    pub update_expression: String,
    /// `TableName`.
    pub table_name: String,
    /// `ConditionExpression`.
    pub condition_expression: Option<String>,
    /// `ExpressionAttributeNames`.
    pub expression_attribute_names: Option<Vec<(String, String)>>,
    /// `ExpressionAttributeValues`.
    pub expression_attribute_values: Option<AttributeMap>,
    /// `ReturnValuesOnConditionCheckFailure`.
    pub return_values_on_condition_check_failure: Option<String>,
}

impl Update {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\ValueObject\\Update";

    /// `getConditionExpression()`.
    #[must_use]
    pub fn get_condition_expression(&self) -> Option<&str> {
        self.condition_expression.as_deref()
    }

    /// `getExpressionAttributeNames()`.
    #[must_use]
    pub fn get_expression_attribute_names(&self) -> &[(String, String)] {
        self.expression_attribute_names
            .as_deref()
            .unwrap_or_default()
    }

    /// `getExpressionAttributeValues()`.
    #[must_use]
    pub fn get_expression_attribute_values(&self) -> &[(String, AttributeValue)] {
        self.expression_attribute_values
            .as_deref()
            .unwrap_or_default()
    }

    /// `getKey()`.
    #[must_use]
    pub fn get_key(&self) -> &[(String, AttributeValue)] {
        &self.key
    }

    /// `getReturnValuesOnConditionCheckFailure()`.
    #[must_use]
    pub fn get_return_values_on_condition_check_failure(&self) -> Option<&str> {
        self.return_values_on_condition_check_failure.as_deref()
    }

    /// `getTableName()`.
    #[must_use]
    pub fn get_table_name(&self) -> &str {
        &self.table_name
    }

    /// `getUpdateExpression()`.
    #[must_use]
    pub fn get_update_expression(&self) -> &str {
        &self.update_expression
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("Key"),
            payload::map_of(&self.key, |value| Value::Array(value.request_body())),
        );
        body.insert(
            Key::from("UpdateExpression"),
            Value::from(self.update_expression.as_str()),
        );
        body.insert(
            Key::from("TableName"),
            Value::from(self.table_name.as_str()),
        );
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
