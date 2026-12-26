//! The SQS value objects the ported operations send and read.
//!
//! Upstream: async-aws/sqs src/ValueObject/Message.php src/ValueObject/MessageAttributeValue.php src/ValueObject/MessageSystemAttributeValue.php

mod batch_result_error_entry;
mod change_message_visibility_batch_request_entry;
mod change_message_visibility_batch_result_entry;
mod delete_message_batch_request_entry;
mod delete_message_batch_result_entry;
mod list_message_move_tasks_result_entry;
mod send_message_batch_request_entry;
mod send_message_batch_result_entry;

pub use batch_result_error_entry::BatchResultErrorEntry;
pub use change_message_visibility_batch_request_entry::ChangeMessageVisibilityBatchRequestEntry;
pub use change_message_visibility_batch_result_entry::ChangeMessageVisibilityBatchResultEntry;
pub use delete_message_batch_request_entry::DeleteMessageBatchRequestEntry;
pub use delete_message_batch_result_entry::DeleteMessageBatchResultEntry;
pub use list_message_move_tasks_result_entry::ListMessageMoveTasksResultEntry;
pub use send_message_batch_request_entry::SendMessageBatchRequestEntry;
pub use send_message_batch_result_entry::SendMessageBatchResultEntry;

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, base64};

/// `MessageAttributeValue`: a typed message attribute (`String`,
/// `Number`, `Binary` or a custom type), with a string or binary value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MessageAttributeValue {
    /// `StringValue`.
    pub string_value: Option<String>,
    /// `BinaryValue`: raw bytes, base64 on the wire.
    pub binary_value: Option<Vec<u8>>,
    /// `StringListValues`.
    pub string_list_values: Option<Vec<String>>,
    /// `BinaryListValues`.
    pub binary_list_values: Option<Vec<Vec<u8>>>,
    /// `DataType` (required).
    pub data_type: String,
}

/// `MessageSystemAttributeValue`: the same fields as
/// [`MessageAttributeValue`], for a system attribute.
pub type MessageSystemAttributeValue = MessageAttributeValue;

impl MessageAttributeValue {
    /// `getStringValue()`.
    #[must_use]
    pub fn get_string_value(&self) -> Option<&str> {
        self.string_value.as_deref()
    }

    /// `getBinaryValue()`.
    #[must_use]
    pub fn get_binary_value(&self) -> Option<&[u8]> {
        self.binary_value.as_deref()
    }

    /// `getStringListValues()`.
    #[must_use]
    pub fn get_string_list_values(&self) -> &[String] {
        self.string_list_values.as_deref().unwrap_or_default()
    }

    /// `getBinaryListValues()`.
    #[must_use]
    pub fn get_binary_list_values(&self) -> &[Vec<u8>] {
        self.binary_list_values.as_deref().unwrap_or_default()
    }

    /// `getDataType()`.
    #[must_use]
    pub fn get_data_type(&self) -> &str {
        &self.data_type
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut payload = PhpArray::new();
        if let Some(value) = &self.string_value {
            payload.insert(Key::from("StringValue"), Value::from(value.as_str()));
        }
        if let Some(value) = &self.binary_value {
            payload.insert(Key::from("BinaryValue"), Value::from(base64::encode(value)));
        }
        if let Some(values) = &self.string_list_values {
            payload.insert(
                Key::from("StringListValues"),
                Value::Array(PhpArray::list(
                    values.iter().map(|value| Value::from(value.as_str())),
                )),
            );
        }
        if let Some(values) = &self.binary_list_values {
            payload.insert(
                Key::from("BinaryListValues"),
                Value::Array(PhpArray::list(
                    values
                        .iter()
                        .map(|value| Value::from(base64::encode(value))),
                )),
            );
        }
        payload.insert(Key::from("DataType"), Value::from(self.data_type.as_str()));
        payload
    }
}

/// `Message`: a message `ReceiveMessage` gives.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_field_names,
    reason = "the fields keep the upstream names MessageId and MessageAttributes"
)]
pub struct Message {
    /// `MessageId`.
    pub message_id: Option<String>,
    /// `ReceiptHandle`: what deletes the message or changes its
    /// visibility.
    pub receipt_handle: Option<String>,
    /// `MD5OfBody`.
    pub md5_of_body: Option<String>,
    /// `Body`.
    pub body: Option<String>,
    /// `Attributes`: system attribute name => value.
    pub attributes: Option<Vec<(String, String)>>,
    /// `MD5OfMessageAttributes`.
    pub md5_of_message_attributes: Option<String>,
    /// `MessageAttributes`: name => value.
    pub message_attributes: Option<Vec<(String, MessageAttributeValue)>>,
}

impl Message {
    /// `getAttributes()`.
    #[must_use]
    pub fn get_attributes(&self) -> &[(String, String)] {
        self.attributes.as_deref().unwrap_or_default()
    }

    /// `getAttributes()[$name]`.
    #[must_use]
    pub fn get_attribute(&self, name: &str) -> Option<&str> {
        self.get_attributes()
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// `getBody()`.
    #[must_use]
    pub fn get_body(&self) -> Option<&str> {
        self.body.as_deref()
    }

    /// `getMd5OfBody()`.
    #[must_use]
    pub fn get_md5_of_body(&self) -> Option<&str> {
        self.md5_of_body.as_deref()
    }

    /// `getMd5OfMessageAttributes()`.
    #[must_use]
    pub fn get_md5_of_message_attributes(&self) -> Option<&str> {
        self.md5_of_message_attributes.as_deref()
    }

    /// `getMessageAttributes()`.
    #[must_use]
    pub fn get_message_attributes(&self) -> &[(String, MessageAttributeValue)] {
        self.message_attributes.as_deref().unwrap_or_default()
    }

    /// `getMessageId()`.
    #[must_use]
    pub fn get_message_id(&self) -> Option<&str> {
        self.message_id.as_deref()
    }

    /// `getReceiptHandle()`.
    #[must_use]
    pub fn get_receipt_handle(&self) -> Option<&str> {
        self.receipt_handle.as_deref()
    }
}
