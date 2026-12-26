//! The input of `Subscribe`.
//!
//! Upstream: async-aws/sns src/Input/SubscribeInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::Request;
use php2rs_compatibility_tools::value::{PhpArray, Value};

/// `SubscribeInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubscribeInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TopicArn`.
    pub topic_arn: Option<String>,
    /// `Protocol`.
    pub protocol: Option<String>,
    /// `Endpoint`.
    pub endpoint: Option<String>,
    /// `Attributes`.
    pub attributes: Option<Vec<(String, String)>>,
    /// `ReturnSubscriptionArn`.
    pub return_subscription_arn: Option<bool>,
}

impl SubscribeInput {
    const CLASS: &'static str = "AsyncAws\\Sns\\Input\\SubscribeInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.topic_arn.as_deref(), "TopicArn", Self::CLASS)?;
        body.insert("TopicArn", Value::from(value));
        let value = payload::required(self.protocol.as_deref(), "Protocol", Self::CLASS)?;
        body.insert("Protocol", Value::from(value));
        if let Some(value) = &self.endpoint {
            body.insert("Endpoint", Value::from(value.as_str()));
        }
        if let Some(value) = &self.attributes {
            payload::query_map(&mut body, "Attributes", value);
        }
        if let Some(value) = self.return_subscription_arn {
            body.insert(
                "ReturnSubscriptionArn",
                Value::from(if value { "true" } else { "false" }),
            );
        }
        Ok(body)
    }
}

impl Input for SubscribeInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        Ok(payload::query_request(
            "Subscribe",
            "2010-03-31",
            &self.request_body()?,
        ))
    }
}
