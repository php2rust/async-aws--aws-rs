//! The input of `DeleteEndpoint`.
//!
//! Upstream: async-aws/sns src/Input/DeleteEndpointInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::Request;
use php2rs_compatibility_tools::value::{PhpArray, Value};

/// `DeleteEndpointInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteEndpointInput {
    /// `@region`.
    pub region: Option<String>,
    /// `EndpointArn`.
    pub endpoint_arn: Option<String>,
}

impl DeleteEndpointInput {
    const CLASS: &'static str = "AsyncAws\\Sns\\Input\\DeleteEndpointInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.endpoint_arn.as_deref(), "EndpointArn", Self::CLASS)?;
        body.insert("EndpointArn", Value::from(value));
        Ok(body)
    }
}

impl Input for DeleteEndpointInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        Ok(payload::query_request(
            "DeleteEndpoint",
            "2010-03-31",
            &self.request_body()?,
        ))
    }
}
