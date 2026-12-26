//! `DeleteRequest`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/DeleteRequest.php

use async_aws_core::payload;
use php_value::{Key, PhpArray, Value};

use super::{AttributeMap, AttributeValue};

/// `DeleteRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteRequest {
    /// `Key`.
    pub key: AttributeMap,
}

impl DeleteRequest {
    /// `getKey()`.
    #[must_use]
    pub fn get_key(&self) -> &[(String, AttributeValue)] {
        &self.key
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("Key"),
            payload::map_of(&self.key, |value| Value::Array(value.request_body())),
        );
        body
    }
}
