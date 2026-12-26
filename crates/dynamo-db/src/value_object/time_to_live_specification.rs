//! `TimeToLiveSpecification`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/TimeToLiveSpecification.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `TimeToLiveSpecification`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimeToLiveSpecification {
    /// `Enabled`.
    pub enabled: bool,
    /// `AttributeName`.
    pub attribute_name: String,
}

impl TimeToLiveSpecification {
    /// `getAttributeName()`.
    #[must_use]
    pub fn get_attribute_name(&self) -> &str {
        &self.attribute_name
    }

    /// `getEnabled()`.
    #[must_use]
    pub const fn get_enabled(&self) -> bool {
        self.enabled
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert(Key::from("Enabled"), Value::from(self.enabled));
        body.insert(
            Key::from("AttributeName"),
            Value::from(self.attribute_name.as_str()),
        );
        body
    }
}
