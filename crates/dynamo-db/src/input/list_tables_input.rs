//! The input of `ListTables`.
//!
//! Upstream: async-aws/dynamo-db src/Input/ListTablesInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `ListTablesInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListTablesInput {
    /// `@region`.
    pub region: Option<String>,
    /// `ExclusiveStartTableName`.
    pub exclusive_start_table_name: Option<String>,
    /// `Limit`.
    pub limit: Option<i64>,
}

impl ListTablesInput {
    fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        if let Some(value) = &self.exclusive_start_table_name {
            body.insert(
                Key::from("ExclusiveStartTableName"),
                Value::from(value.as_str()),
            );
        }
        if let Some(value) = self.limit {
            body.insert(Key::from("Limit"), Value::from(value));
        }
        body
    }
}

impl Input for ListTablesInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("DynamoDB_20120810.ListTables", &self.request_body())
    }
}
