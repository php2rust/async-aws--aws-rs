//! `DeleteMessageBatchRequestEntry`.
//!
//! Upstream: async-aws/sqs src/ValueObject/DeleteMessageBatchRequestEntry.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `DeleteMessageBatchRequestEntry`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteMessageBatchRequestEntry {
    /// `Id`.
    pub id: String,
    /// `ReceiptHandle`.
    pub receipt_handle: String,
}

impl DeleteMessageBatchRequestEntry {
    /// `getId()`.
    #[must_use]
    pub fn get_id(&self) -> &str {
        &self.id
    }

    /// `getReceiptHandle()`.
    #[must_use]
    pub fn get_receipt_handle(&self) -> &str {
        &self.receipt_handle
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert(Key::from("Id"), Value::from(self.id.as_str()));
        body.insert(
            Key::from("ReceiptHandle"),
            Value::from(self.receipt_handle.as_str()),
        );
        body
    }
}
