//! The SNS value object `Publish` sends.
//!
//! Upstream: async-aws/sns src/ValueObject/MessageAttributeValue.php

mod batch_result_error_entry;
mod publish_batch_request_entry;
mod publish_batch_result_entry;
mod subscription;
mod tag;
mod topic;

pub use batch_result_error_entry::BatchResultErrorEntry;
pub use publish_batch_request_entry::PublishBatchRequestEntry;
pub use publish_batch_result_entry::PublishBatchResultEntry;
pub use subscription::Subscription;
pub use tag::Tag;
pub use topic::Topic;

use php2rs_compatibility_tools::value::{PhpArray, Value, base64};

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

    /// `getBinaryValue()`.
    #[must_use]
    pub fn get_binary_value(&self) -> Option<&[u8]> {
        self.binary_value.as_deref()
    }

    /// `getDataType()`.
    #[must_use]
    pub fn get_data_type(&self) -> &str {
        &self.data_type
    }

    /// `getStringValue()`.
    #[must_use]
    pub fn get_string_value(&self) -> Option<&str> {
        self.string_value.as_deref()
    }
}
