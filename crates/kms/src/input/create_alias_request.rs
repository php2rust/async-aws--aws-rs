//! The input of `CreateAlias`.
//!
//! Upstream: async-aws/kms src/Input/CreateAliasRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::{Request, json_rpc_1_1_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `CreateAliasRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateAliasRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `AliasName`.
    pub alias_name: Option<String>,
    /// `TargetKeyId`.
    pub target_key_id: Option<String>,
}

impl CreateAliasRequest {
    const CLASS: &'static str = "AsyncAws\\Kms\\Input\\CreateAliasRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.alias_name.as_deref(), "AliasName", Self::CLASS)?;
        body.insert(Key::from("AliasName"), Value::from(value));
        let value = payload::required(self.target_key_id.as_deref(), "TargetKeyId", Self::CLASS)?;
        body.insert(Key::from("TargetKeyId"), Value::from(value));
        Ok(body)
    }
}

impl Input for CreateAliasRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_1_1_request("TrentService.CreateAlias", &self.request_body()?)
    }
}
