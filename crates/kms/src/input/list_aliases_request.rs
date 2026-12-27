//! The input of `ListAliases`.
//!
//! Upstream: async-aws/kms src/Input/ListAliasesRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::request::{Request, json_rpc_1_1_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `ListAliasesRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListAliasesRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `KeyId`.
    pub key_id: Option<String>,
    /// `Limit`.
    pub limit: Option<i64>,
    /// `Marker`.
    pub marker: Option<String>,
}

impl ListAliasesRequest {
    fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        if let Some(value) = &self.key_id {
            body.insert(Key::from("KeyId"), Value::from(value.as_str()));
        }
        if let Some(value) = self.limit {
            body.insert(Key::from("Limit"), Value::from(value));
        }
        if let Some(value) = &self.marker {
            body.insert(Key::from("Marker"), Value::from(value.as_str()));
        }
        body
    }
}

impl Input for ListAliasesRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_1_1_request("TrentService.ListAliases", &self.request_body())
    }
}
