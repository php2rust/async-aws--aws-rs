//! The input of `StartMessageMoveTask`.
//!
//! Upstream: async-aws/sqs src/Input/StartMessageMoveTaskRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `StartMessageMoveTaskRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StartMessageMoveTaskRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `SourceArn`.
    pub source_arn: Option<String>,
    /// `DestinationArn`.
    pub destination_arn: Option<String>,
    /// `MaxNumberOfMessagesPerSecond`.
    pub max_number_of_messages_per_second: Option<i64>,
}

impl StartMessageMoveTaskRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\StartMessageMoveTaskRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.source_arn.as_deref(), "SourceArn", Self::CLASS)?;
        body.insert(Key::from("SourceArn"), Value::from(value));
        if let Some(value) = &self.destination_arn {
            body.insert(Key::from("DestinationArn"), Value::from(value.as_str()));
        }
        if let Some(value) = self.max_number_of_messages_per_second {
            body.insert(
                Key::from("MaxNumberOfMessagesPerSecond"),
                Value::from(value),
            );
        }
        Ok(body)
    }
}

impl Input for StartMessageMoveTaskRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("AmazonSQS.StartMessageMoveTask", &self.request_body()?)
    }
}
