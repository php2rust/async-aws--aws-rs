//! The input of `ListTopics`.
//!
//! Upstream: async-aws/sns src/Input/ListTopicsInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::Request;
use php2rs_compatibility_tools::value::{PhpArray, Value};

/// `ListTopicsInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListTopicsInput {
    /// `@region`.
    pub region: Option<String>,
    /// `NextToken`.
    pub next_token: Option<String>,
}

impl ListTopicsInput {
    fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        if let Some(value) = &self.next_token {
            body.insert("NextToken", Value::from(value.as_str()));
        }
        body
    }
}

impl Input for ListTopicsInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        Ok(payload::query_request(
            "ListTopics",
            "2010-03-31",
            &self.request_body(),
        ))
    }
}
