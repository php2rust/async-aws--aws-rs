//! The input of `SendMessageBatch`.
//!
//! Upstream: async-aws/sqs src/Input/SendMessageBatchRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::value_object::SendMessageBatchRequestEntry;

/// `SendMessageBatchRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SendMessageBatchRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueUrl`.
    pub queue_url: Option<String>,
    /// `Entries`.
    pub entries: Option<Vec<SendMessageBatchRequestEntry>>,
}

impl SendMessageBatchRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\SendMessageBatchRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.queue_url.as_deref(), "QueueUrl", Self::CLASS)?;
        body.insert(Key::from("QueueUrl"), Value::from(value));
        let value = payload::required(self.entries.as_deref(), "Entries", Self::CLASS)?;
        body.insert(
            Key::from("Entries"),
            payload::list(value, |value| value.request_body().map(Value::Array))?,
        );
        Ok(body)
    }
}

impl Input for SendMessageBatchRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("AmazonSQS.SendMessageBatch", &self.request_body()?)
    }
}
