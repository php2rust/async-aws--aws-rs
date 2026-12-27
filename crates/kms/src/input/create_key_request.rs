//! The input of `CreateKey`.
//!
//! Upstream: async-aws/kms src/Input/CreateKeyRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_async_aws_core::request::{Request, json_rpc_1_1_request};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::{customer_master_key_spec, key_spec, key_usage_type, origin_type};
use crate::value_object::Tag;

/// `CreateKeyRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateKeyRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `Policy`.
    pub policy: Option<String>,
    /// `Description`.
    pub description: Option<String>,
    /// `KeyUsage`.
    pub key_usage: Option<String>,
    /// `CustomerMasterKeySpec`.
    pub customer_master_key_spec: Option<String>,
    /// `KeySpec`.
    pub key_spec: Option<String>,
    /// `Origin`.
    pub origin: Option<String>,
    /// `CustomKeyStoreId`.
    pub custom_key_store_id: Option<String>,
    /// `BypassPolicyLockoutSafetyCheck`.
    pub bypass_policy_lockout_safety_check: Option<bool>,
    /// `Tags`.
    pub tags: Option<Vec<Tag>>,
    /// `MultiRegion`.
    pub multi_region: Option<bool>,
    /// `XksKeyId`.
    pub xks_key_id: Option<String>,
}

impl CreateKeyRequest {
    const CLASS: &'static str = "AsyncAws\\Kms\\Input\\CreateKeyRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.policy {
            body.insert(Key::from("Policy"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.description {
            body.insert(Key::from("Description"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.key_usage {
            body.insert(
                Key::from("KeyUsage"),
                payload::enumeration(
                    value,
                    "KeyUsage",
                    Self::CLASS,
                    Enum {
                        name: "KeyUsageType",
                        exists: key_usage_type::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.customer_master_key_spec {
            body.insert(
                Key::from("CustomerMasterKeySpec"),
                payload::enumeration(
                    value,
                    "CustomerMasterKeySpec",
                    Self::CLASS,
                    Enum {
                        name: "CustomerMasterKeySpec",
                        exists: customer_master_key_spec::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.key_spec {
            body.insert(
                Key::from("KeySpec"),
                payload::enumeration(
                    value,
                    "KeySpec",
                    Self::CLASS,
                    Enum {
                        name: "KeySpec",
                        exists: key_spec::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.origin {
            body.insert(
                Key::from("Origin"),
                payload::enumeration(
                    value,
                    "Origin",
                    Self::CLASS,
                    Enum {
                        name: "OriginType",
                        exists: origin_type::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.custom_key_store_id {
            body.insert(Key::from("CustomKeyStoreId"), Value::from(value.as_str()));
        }
        if let Some(value) = self.bypass_policy_lockout_safety_check {
            body.insert(
                Key::from("BypassPolicyLockoutSafetyCheck"),
                Value::from(value),
            );
        }
        if let Some(value) = &self.tags {
            body.insert(
                Key::from("Tags"),
                payload::list_of(value, |value| Value::Array(value.request_body())),
            );
        }
        if let Some(value) = self.multi_region {
            body.insert(Key::from("MultiRegion"), Value::from(value));
        }
        if let Some(value) = &self.xks_key_id {
            body.insert(Key::from("XksKeyId"), Value::from(value.as_str()));
        }
        Ok(body)
    }
}

impl Input for CreateKeyRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        json_rpc_1_1_request("TrentService.CreateKey", &self.request_body()?)
    }
}
