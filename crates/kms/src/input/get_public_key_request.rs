//! The input of `GetPublicKey`.
//!
//! Upstream: async-aws/kms src/Input/GetPublicKeyRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::{Request, json_rpc_1_1_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `GetPublicKeyRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetPublicKeyRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `KeyId`.
    pub key_id: Option<String>,
    /// `GrantTokens`.
    pub grant_tokens: Option<Vec<String>>,
}

impl GetPublicKeyRequest {
    const CLASS: &'static str = "AsyncAws\\Kms\\Input\\GetPublicKeyRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.key_id.as_deref(), "KeyId", Self::CLASS)?;
        body.insert(Key::from("KeyId"), Value::from(value));
        if let Some(value) = &self.grant_tokens {
            body.insert(Key::from("GrantTokens"), payload::strings(value));
        }
        Ok(body)
    }
}

impl Input for GetPublicKeyRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_1_1_request("TrentService.GetPublicKey", &self.request_body()?)
    }
}
