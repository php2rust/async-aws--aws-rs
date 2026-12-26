//! The input of `DeleteTopic`.
//!
//! Upstream: async-aws/sns src/Input/DeleteTopicInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::Request;
use php2rs_compatibility_tools::value::{PhpArray, Value};

/// `DeleteTopicInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteTopicInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TopicArn`.
    pub topic_arn: Option<String>,
}

impl DeleteTopicInput {
    const CLASS: &'static str = "AsyncAws\\Sns\\Input\\DeleteTopicInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.topic_arn.as_deref(), "TopicArn", Self::CLASS)?;
        body.insert("TopicArn", Value::from(value));
        Ok(body)
    }
}

impl Input for DeleteTopicInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        Ok(payload::query_request(
            "DeleteTopic",
            "2010-03-31",
            &self.request_body()?,
        ))
    }
}
