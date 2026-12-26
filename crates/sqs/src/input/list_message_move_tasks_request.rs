//! The input of `ListMessageMoveTasks`.
//!
//! Upstream: async-aws/sqs src/Input/ListMessageMoveTasksRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `ListMessageMoveTasksRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListMessageMoveTasksRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `SourceArn`.
    pub source_arn: Option<String>,
    /// `MaxResults`.
    pub max_results: Option<i64>,
}

impl ListMessageMoveTasksRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\ListMessageMoveTasksRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.source_arn.as_deref(), "SourceArn", Self::CLASS)?;
        body.insert(Key::from("SourceArn"), Value::from(value));
        if let Some(value) = self.max_results {
            body.insert(Key::from("MaxResults"), Value::from(value));
        }
        Ok(body)
    }
}

impl Input for ListMessageMoveTasksRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("AmazonSQS.ListMessageMoveTasks", &self.request_body()?)
    }
}
