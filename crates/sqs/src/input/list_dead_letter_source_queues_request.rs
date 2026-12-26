//! The input of `ListDeadLetterSourceQueues`.
//!
//! Upstream: async-aws/sqs src/Input/ListDeadLetterSourceQueuesRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `ListDeadLetterSourceQueuesRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListDeadLetterSourceQueuesRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueUrl`.
    pub queue_url: Option<String>,
    /// `NextToken`.
    pub next_token: Option<String>,
    /// `MaxResults`.
    pub max_results: Option<i64>,
}

impl ListDeadLetterSourceQueuesRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\ListDeadLetterSourceQueuesRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.queue_url.as_deref(), "QueueUrl", Self::CLASS)?;
        body.insert(Key::from("QueueUrl"), Value::from(value));
        if let Some(value) = &self.next_token {
            body.insert(Key::from("NextToken"), Value::from(value.as_str()));
        }
        if let Some(value) = self.max_results {
            body.insert(Key::from("MaxResults"), Value::from(value));
        }
        Ok(body)
    }
}

impl Input for ListDeadLetterSourceQueuesRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request(
            "AmazonSQS.ListDeadLetterSourceQueues",
            &self.request_body()?,
        )
    }
}
