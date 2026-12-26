//! `VectorAttributeDefinition`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/VectorAttributeDefinition.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `VectorAttributeDefinition`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VectorAttributeDefinition {
    /// `AttributeName`.
    pub attribute_name: String,
}

impl VectorAttributeDefinition {
    /// `getAttributeName()`.
    #[must_use]
    pub fn get_attribute_name(&self) -> &str {
        &self.attribute_name
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("AttributeName"),
            Value::from(self.attribute_name.as_str()),
        );
        body
    }
}
