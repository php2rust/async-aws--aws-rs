//! The input of `UpdateTimeToLive`.
//!
//! Upstream: async-aws/dynamo-db src/Input/UpdateTimeToLiveInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::value_object::TimeToLiveSpecification;

/// `UpdateTimeToLiveInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateTimeToLiveInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TableName`.
    pub table_name: Option<String>,
    /// `TimeToLiveSpecification`.
    pub time_to_live_specification: Option<TimeToLiveSpecification>,
}

impl UpdateTimeToLiveInput {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Input\\UpdateTimeToLiveInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.table_name.as_deref(), "TableName", Self::CLASS)?;
        body.insert(Key::from("TableName"), Value::from(value));
        let value = payload::required(
            self.time_to_live_specification.as_ref(),
            "TimeToLiveSpecification",
            Self::CLASS,
        )?;
        body.insert(
            Key::from("TimeToLiveSpecification"),
            Value::Array(value.request_body()),
        );
        Ok(body)
    }
}

impl Input for UpdateTimeToLiveInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("DynamoDB_20120810.UpdateTimeToLive", &self.request_body()?)
    }
}
