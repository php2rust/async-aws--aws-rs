//! The input of `Encrypt`.
//!
//! Upstream: async-aws/kms src/Input/EncryptRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_async_aws_core::request::{Request, json_rpc_1_1_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::encryption_algorithm_spec;

/// `EncryptRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EncryptRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `KeyId`.
    pub key_id: Option<String>,
    /// `Plaintext`.
    pub plaintext: Option<Vec<u8>>,
    /// `EncryptionContext`.
    pub encryption_context: Option<Vec<(String, String)>>,
    /// `GrantTokens`.
    pub grant_tokens: Option<Vec<String>>,
    /// `EncryptionAlgorithm`.
    pub encryption_algorithm: Option<String>,
    /// `DryRun`.
    pub dry_run: Option<bool>,
}

impl EncryptRequest {
    const CLASS: &'static str = "AsyncAws\\Kms\\Input\\EncryptRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.key_id.as_deref(), "KeyId", Self::CLASS)?;
        body.insert(Key::from("KeyId"), Value::from(value));
        let value = payload::required(self.plaintext.as_deref(), "Plaintext", Self::CLASS)?;
        body.insert(Key::from("Plaintext"), payload::base64(value));
        if let Some(value) = &self.encryption_context {
            body.insert(
                Key::from("EncryptionContext"),
                payload::map_of(value, |value| Value::from(value.as_str())),
            );
        }
        if let Some(value) = &self.grant_tokens {
            body.insert(Key::from("GrantTokens"), payload::strings(value));
        }
        if let Some(value) = &self.encryption_algorithm {
            body.insert(
                Key::from("EncryptionAlgorithm"),
                payload::enumeration(
                    value,
                    "EncryptionAlgorithm",
                    Self::CLASS,
                    Enum {
                        name: "EncryptionAlgorithmSpec",
                        exists: encryption_algorithm_spec::exists,
                    },
                )?,
            );
        }
        if let Some(value) = self.dry_run {
            body.insert(Key::from("DryRun"), Value::from(value));
        }
        Ok(body)
    }
}

impl Input for EncryptRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_1_1_request("TrentService.Encrypt", &self.request_body()?)
    }
}
