//! The input of `Unsubscribe`.
//!
//! Upstream: async-aws/sns src/Input/UnsubscribeInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::Request;
use php2rs_compatibility_tools::value::{PhpArray, Value};

/// `UnsubscribeInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnsubscribeInput {
    /// `@region`.
    pub region: Option<String>,
    /// `SubscriptionArn`.
    pub subscription_arn: Option<String>,
}

impl UnsubscribeInput {
    const CLASS: &'static str = "AsyncAws\\Sns\\Input\\UnsubscribeInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(
            self.subscription_arn.as_deref(),
            "SubscriptionArn",
            Self::CLASS,
        )?;
        body.insert("SubscriptionArn", Value::from(value));
        Ok(body)
    }
}

impl Input for UnsubscribeInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        Ok(payload::query_request(
            "Unsubscribe",
            "2010-03-31",
            &self.request_body()?,
        ))
    }
}
