//! The input of `DescribeEndpoints`.
//!
//! Upstream: async-aws/dynamo-db src/Input/DescribeEndpointsRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::PhpArray;

/// `DescribeEndpointsRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DescribeEndpointsRequest {
    /// `@region`.
    pub region: Option<String>,
}

impl Input for DescribeEndpointsRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_request("DynamoDB_20120810.DescribeEndpoints", &PhpArray::new())
    }
}
