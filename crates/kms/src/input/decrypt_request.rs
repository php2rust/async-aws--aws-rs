//! The input of `Decrypt`.
//!
//! Upstream: async-aws/kms src/Input/DecryptRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_async_aws_core::request::{Request, json_rpc_1_1_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::{dry_run_modifier_type, encryption_algorithm_spec};
use crate::value_object::RecipientInfo;

/// `DecryptRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DecryptRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `CiphertextBlob`.
    pub ciphertext_blob: Option<Vec<u8>>,
    /// `EncryptionContext`.
    pub encryption_context: Option<Vec<(String, String)>>,
    /// `GrantTokens`.
    pub grant_tokens: Option<Vec<String>>,
    /// `KeyId`.
    pub key_id: Option<String>,
    /// `EncryptionAlgorithm`.
    pub encryption_algorithm: Option<String>,
    /// `Recipient`.
    pub recipient: Option<RecipientInfo>,
    /// `DryRun`.
    pub dry_run: Option<bool>,
    /// `DryRunModifiers`.
    pub dry_run_modifiers: Option<Vec<String>>,
}

impl DecryptRequest {
    const CLASS: &'static str = "AsyncAws\\Kms\\Input\\DecryptRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.ciphertext_blob {
            body.insert(Key::from("CiphertextBlob"), payload::base64(value));
        }
        if let Some(value) = &self.encryption_context {
            body.insert(
                Key::from("EncryptionContext"),
                payload::map_of(value, |value| Value::from(value.as_str())),
            );
        }
        if let Some(value) = &self.grant_tokens {
            body.insert(Key::from("GrantTokens"), payload::strings(value));
        }
        if let Some(value) = &self.key_id {
            body.insert(Key::from("KeyId"), Value::from(value.as_str()));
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
        if let Some(value) = &self.recipient {
            body.insert(
                Key::from("Recipient"),
                value.request_body().map(Value::Array)?,
            );
        }
        if let Some(value) = self.dry_run {
            body.insert(Key::from("DryRun"), Value::from(value));
        }
        if let Some(value) = &self.dry_run_modifiers {
            body.insert(
                Key::from("DryRunModifiers"),
                payload::list(value, |value| {
                    payload::enumeration(
                        value,
                        "DryRunModifiers",
                        Self::CLASS,
                        Enum {
                            name: "DryRunModifierType",
                            exists: dry_run_modifier_type::exists,
                        },
                    )
                })?,
            );
        }
        Ok(body)
    }
}

impl Input for DecryptRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_1_1_request("TrentService.Decrypt", &self.request_body()?)
    }
}
