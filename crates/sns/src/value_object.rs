//! The SNS value object `Publish` sends.
//!
//! Upstream: async-aws/sns src/ValueObject/MessageAttributeValue.php

use php_value::{PhpArray, Value, base64};

/// `MessageAttributeValue`: a typed message attribute (`String`,
/// `String.Array`, `Number` or `Binary`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MessageAttributeValue {
    /// `DataType` (required).
    pub data_type: String,
    /// `StringValue`.
    pub string_value: Option<String>,
    /// `BinaryValue`: raw bytes, base64 on the wire.
    pub binary_value: Option<Vec<u8>>,
}

impl MessageAttributeValue {
    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        payload.insert("DataType", Value::from(self.data_type.as_str()));
        if let Some(value) = &self.string_value {
            payload.insert("StringValue", Value::from(value.as_str()));
        }
        if let Some(value) = &self.binary_value {
            payload.insert("BinaryValue", Value::from(base64::encode(value)));
        }
        payload
    }
}
