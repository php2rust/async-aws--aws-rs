//! The input of `GenerateDataKey`.
//!
//! Upstream: async-aws/kms src/Input/GenerateDataKeyRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_async_aws_core::request::{Request, json_rpc_1_1_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::data_key_spec;
use crate::value_object::RecipientInfo;

/// `GenerateDataKeyRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GenerateDataKeyRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `KeyId`.
    pub key_id: Option<String>,
    /// `EncryptionContext`.
    pub encryption_context: Option<Vec<(String, String)>>,
    /// `NumberOfBytes`.
    pub number_of_bytes: Option<i64>,
    /// `KeySpec`.
    pub key_spec: Option<String>,
    /// `GrantTokens`.
    pub grant_tokens: Option<Vec<String>>,
    /// `Recipient`.
    pub recipient: Option<RecipientInfo>,
    /// `DryRun`.
    pub dry_run: Option<bool>,
}

impl GenerateDataKeyRequest {
    const CLASS: &'static str = "AsyncAws\\Kms\\Input\\GenerateDataKeyRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.key_id.as_deref(), "KeyId", Self::CLASS)?;
        body.insert(Key::from("KeyId"), Value::from(value));
        if let Some(value) = &self.encryption_context {
            body.insert(
                Key::from("EncryptionContext"),
                payload::map_of(value, |value| Value::from(value.as_str())),
            );
        }
        if let Some(value) = self.number_of_bytes {
            body.insert(Key::from("NumberOfBytes"), Value::from(value));
        }
        if let Some(value) = &self.key_spec {
            body.insert(
                Key::from("KeySpec"),
                payload::enumeration(
                    value,
                    "KeySpec",
                    Self::CLASS,
                    Enum {
                        name: "DataKeySpec",
                        exists: data_key_spec::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.grant_tokens {
            body.insert(Key::from("GrantTokens"), payload::strings(value));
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
        Ok(body)
    }
}

impl Input for GenerateDataKeyRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_1_1_request("TrentService.GenerateDataKey", &self.request_body()?)
    }
}
