//! `Tag`.
//!
//! Upstream: async-aws/kms src/ValueObject/Tag.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `Tag`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tag {
    /// `TagKey`.
    pub tag_key: String,
    /// `TagValue`.
    pub tag_value: String,
}

impl Tag {
    /// `getTagKey()`.
    #[must_use]
    pub fn get_tag_key(&self) -> &str {
        &self.tag_key
    }

    /// `getTagValue()`.
    #[must_use]
    pub fn get_tag_value(&self) -> &str {
        &self.tag_value
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert(Key::from("TagKey"), Value::from(self.tag_key.as_str()));
        body.insert(Key::from("TagValue"), Value::from(self.tag_value.as_str()));
        body
    }
}
