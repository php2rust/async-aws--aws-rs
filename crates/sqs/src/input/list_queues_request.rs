//! The input of `ListQueues`.
//!
//! Upstream: async-aws/sqs src/Input/ListQueuesRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `ListQueuesRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListQueuesRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueNamePrefix`.
    pub queue_name_prefix: Option<String>,
    /// `NextToken`.
    pub next_token: Option<String>,
    /// `MaxResults`.
    pub max_results: Option<i64>,
}

impl ListQueuesRequest {
    fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        if let Some(value) = &self.queue_name_prefix {
            body.insert(Key::from("QueueNamePrefix"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.next_token {
            body.insert(Key::from("NextToken"), Value::from(value.as_str()));
        }
        if let Some(value) = self.max_results {
            body.insert(Key::from("MaxResults"), Value::from(value));
        }
        body
    }
}

impl Input for ListQueuesRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("AmazonSQS.ListQueues", &self.request_body())
    }
}
