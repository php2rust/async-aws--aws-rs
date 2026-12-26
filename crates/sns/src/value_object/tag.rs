//! `Tag`.
//!
//! Upstream: async-aws/sns src/ValueObject/Tag.php

use php2rs_compatibility_tools::value::{PhpArray, Value};

/// `Tag`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tag {
    /// `Key`.
    pub key: String,
    /// `Value`.
    pub value: String,
}

impl Tag {
    /// `getKey()`.
    #[must_use]
    pub fn get_key(&self) -> &str {
        &self.key
    }

    /// `getValue()`.
    #[must_use]
    pub fn get_value(&self) -> &str {
        &self.value
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert("Key", Value::from(self.key.as_str()));
        body.insert("Value", Value::from(self.value.as_str()));
        body
    }
}
