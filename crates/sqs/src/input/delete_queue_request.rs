//! The input of `DeleteQueue`.
//!
//! Upstream: async-aws/sqs src/Input/DeleteQueueRequest.php

use async_aws_core::exception::Result;
use async_aws_core::input::Input;
use async_aws_core::payload;
use async_aws_core::request::{Request, json_rpc_request};
use php_value::{Key, PhpArray, Value};

/// `DeleteQueueRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteQueueRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueUrl`.
    pub queue_url: Option<String>,
}

impl DeleteQueueRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\DeleteQueueRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.queue_url.as_deref(), "QueueUrl", Self::CLASS)?;
        body.insert(Key::from("QueueUrl"), Value::from(value));
        Ok(body)
    }
}

impl Input for DeleteQueueRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("AmazonSQS.DeleteQueue", &self.request_body()?)
    }
}
