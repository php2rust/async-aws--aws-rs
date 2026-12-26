//! The input of `ExecuteStatement`.
//!
//! Upstream: async-aws/dynamo-db src/Input/ExecuteStatementInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::{return_consumed_capacity, return_values_on_condition_check_failure};
use crate::value_object::AttributeValue;

/// `ExecuteStatementInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExecuteStatementInput {
    /// `@region`.
    pub region: Option<String>,
    /// `Statement`.
    pub statement: Option<String>,
    /// `Parameters`.
    pub parameters: Option<Vec<AttributeValue>>,
    /// `ConsistentRead`.
    pub consistent_read: Option<bool>,
    /// `NextToken`.
    pub next_token: Option<String>,
    /// `ReturnConsumedCapacity`.
    pub return_consumed_capacity: Option<String>,
    /// `Limit`.
    pub limit: Option<i64>,
    /// `ReturnValuesOnConditionCheckFailure`.
    pub return_values_on_condition_check_failure: Option<String>,
}

impl ExecuteStatementInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\ExecuteStatementInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.statement.as_deref(), "Statement", Self::CLASS)?;
        body.insert(Key::from("Statement"), Value::from(value));
        if let Some(value) = &self.parameters {
            body.insert(
                Key::from("Parameters"),
                payload::list_of(value, |value| Value::Array(value.request_body())),
            );
        }
        if let Some(value) = self.consistent_read {
            body.insert(Key::from("ConsistentRead"), Value::from(value));
        }
        if let Some(value) = &self.next_token {
            body.insert(Key::from("NextToken"), Value::from(value.as_str()));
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
        if let Some(value) = self.limit {
            body.insert(Key::from("Limit"), Value::from(value));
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

impl Input for ExecuteStatementInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("DynamoDB_20120810.ExecuteStatement", &self.request_body()?)
    }
}
