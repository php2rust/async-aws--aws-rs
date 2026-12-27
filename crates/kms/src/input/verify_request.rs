//! The input of `Verify`.
//!
//! Upstream: async-aws/kms src/Input/VerifyRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_async_aws_core::request::{Request, json_rpc_1_1_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::{message_type, signing_algorithm_spec};

/// `VerifyRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VerifyRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `KeyId`.
    pub key_id: Option<String>,
    /// `Message`.
    pub message: Option<Vec<u8>>,
    /// `MessageType`.
    pub message_type: Option<String>,
    /// `Signature`.
    pub signature: Option<Vec<u8>>,
    /// `SigningAlgorithm`.
    pub signing_algorithm: Option<String>,
    /// `GrantTokens`.
    pub grant_tokens: Option<Vec<String>>,
    /// `DryRun`.
    pub dry_run: Option<bool>,
}

impl VerifyRequest {
    const CLASS: &'static str = "AsyncAws\\Kms\\Input\\VerifyRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.key_id.as_deref(), "KeyId", Self::CLASS)?;
        body.insert(Key::from("KeyId"), Value::from(value));
        let value = payload::required(self.message.as_deref(), "Message", Self::CLASS)?;
        body.insert(Key::from("Message"), payload::base64(value));
        if let Some(value) = &self.message_type {
            body.insert(
                Key::from("MessageType"),
                payload::enumeration(
                    value,
                    "MessageType",
                    Self::CLASS,
                    Enum {
                        name: "MessageType",
                        exists: message_type::exists,
                    },
                )?,
            );
        }
        let value = payload::required(self.signature.as_deref(), "Signature", Self::CLASS)?;
        body.insert(Key::from("Signature"), payload::base64(value));
        let value = payload::required(
            self.signing_algorithm.as_deref(),
            "SigningAlgorithm",
            Self::CLASS,
        )?;
        body.insert(
            Key::from("SigningAlgorithm"),
            payload::enumeration(
                value,
                "SigningAlgorithm",
                Self::CLASS,
                Enum {
                    name: "SigningAlgorithmSpec",
                    exists: signing_algorithm_spec::exists,
                },
            )?,
        );
        if let Some(value) = &self.grant_tokens {
            body.insert(Key::from("GrantTokens"), payload::strings(value));
        }
        if let Some(value) = self.dry_run {
            body.insert(Key::from("DryRun"), Value::from(value));
        }
        Ok(body)
    }
}

impl Input for VerifyRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_1_1_request("TrentService.Verify", &self.request_body()?)
    }
}
