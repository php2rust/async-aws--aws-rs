//! The input of `DeleteTable`.
//!
//! Upstream: async-aws/dynamo-db src/Input/DeleteTableInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `DeleteTableInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteTableInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TableName`.
    pub table_name: Option<String>,
}

impl DeleteTableInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\DeleteTableInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.table_name.as_deref(), "TableName", Self::CLASS)?;
        body.insert(Key::from("TableName"), Value::from(value));
        Ok(body)
    }
}

impl Input for DeleteTableInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("DynamoDB_20120810.DeleteTable", &self.request_body()?)
    }
}
