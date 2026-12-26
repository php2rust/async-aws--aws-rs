//! `ChangeMessageVisibilityBatchRequestEntry`.
//!
//! Upstream: async-aws/sqs src/ValueObject/ChangeMessageVisibilityBatchRequestEntry.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `ChangeMessageVisibilityBatchRequestEntry`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeMessageVisibilityBatchRequestEntry {
    /// `Id`.
    pub id: String,
    /// `ReceiptHandle`.
    pub receipt_handle: String,
    /// `VisibilityTimeout`.
    pub visibility_timeout: Option<i64>,
}

impl ChangeMessageVisibilityBatchRequestEntry {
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

    /// `getVisibilityTimeout()`.
    #[must_use]
    pub const fn get_visibility_timeout(&self) -> Option<i64> {
        self.visibility_timeout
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
        if let Some(value) = self.visibility_timeout {
            body.insert(Key::from("VisibilityTimeout"), Value::from(value));
        }
        body
    }
}
