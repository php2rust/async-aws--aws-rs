//! `PutRequest`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/PutRequest.php

use async_aws_core::payload;
use php_value::{Key, PhpArray, Value};

use super::{AttributeMap, AttributeValue};

/// `PutRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PutRequest {
    /// `Item`.
    pub item: AttributeMap,
}

impl PutRequest {
    /// `getItem()`.
    #[must_use]
    pub fn get_item(&self) -> &[(String, AttributeValue)] {
        &self.item
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("Item"),
            payload::map_of(&self.item, |value| Value::Array(value.request_body())),
        );
        body
    }
}
