//! The input of `ListSubscriptionsByTopic`.
//!
//! Upstream: async-aws/sns src/Input/ListSubscriptionsByTopicInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::Request;
use php2rs_compatibility_tools::value::{PhpArray, Value};

/// `ListSubscriptionsByTopicInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListSubscriptionsByTopicInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TopicArn`.
    pub topic_arn: Option<String>,
    /// `NextToken`.
    pub next_token: Option<String>,
}

impl ListSubscriptionsByTopicInput {
    const CLASS: &'static str = "AsyncAws\\Sns\\Input\\ListSubscriptionsByTopicInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.topic_arn.as_deref(), "TopicArn", Self::CLASS)?;
        body.insert("TopicArn", Value::from(value));
        if let Some(value) = &self.next_token {
            body.insert("NextToken", Value::from(value.as_str()));
        }
        Ok(body)
    }
}

impl Input for ListSubscriptionsByTopicInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        Ok(payload::query_request(
            "ListSubscriptionsByTopic",
            "2010-03-31",
            &self.request_body()?,
        ))
    }
}
