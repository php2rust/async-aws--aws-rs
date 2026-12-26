//! The input of `CancelMessageMoveTask`.
//!
//! Upstream: async-aws/sqs src/Input/CancelMessageMoveTaskRequest.php

use async_aws_core::exception::Result;
use async_aws_core::input::Input;
use async_aws_core::payload;
use async_aws_core::request::{Request, json_rpc_request};
use php_value::{Key, PhpArray, Value};

/// `CancelMessageMoveTaskRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CancelMessageMoveTaskRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `TaskHandle`.
    pub task_handle: Option<String>,
}

impl CancelMessageMoveTaskRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\CancelMessageMoveTaskRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.task_handle.as_deref(), "TaskHandle", Self::CLASS)?;
        body.insert(Key::from("TaskHandle"), Value::from(value));
        Ok(body)
    }
}

impl Input for CancelMessageMoveTaskRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("AmazonSQS.CancelMessageMoveTask", &self.request_body()?)
    }
}
