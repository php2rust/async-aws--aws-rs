//! `SendMessageBatchResultEntry`.
//!
//! Upstream: async-aws/sqs src/ValueObject/SendMessageBatchResultEntry.php

/// `SendMessageBatchResultEntry`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SendMessageBatchResultEntry {
    /// `Id`.
    pub id: String,
    /// `MessageId`.
    pub message_id: String,
    /// `MD5OfMessageBody`.
    pub md5_of_message_body: String,
    /// `MD5OfMessageAttributes`.
    pub md5_of_message_attributes: Option<String>,
    /// `MD5OfMessageSystemAttributes`.
    pub md5_of_message_system_attributes: Option<String>,
    /// `SequenceNumber`.
    pub sequence_number: Option<String>,
}

impl SendMessageBatchResultEntry {
    /// `getId()`.
    #[must_use]
    pub fn get_id(&self) -> &str {
        &self.id
    }

    /// `getMD5OfMessageAttributes()`.
    #[must_use]
    pub fn get_md5_of_message_attributes(&self) -> Option<&str> {
        self.md5_of_message_attributes.as_deref()
    }

    /// `getMD5OfMessageBody()`.
    #[must_use]
    pub fn get_md5_of_message_body(&self) -> &str {
        &self.md5_of_message_body
    }

    /// `getMD5OfMessageSystemAttributes()`.
    #[must_use]
    pub fn get_md5_of_message_system_attributes(&self) -> Option<&str> {
        self.md5_of_message_system_attributes.as_deref()
    }

    /// `getMessageId()`.
    #[must_use]
    pub fn get_message_id(&self) -> &str {
        &self.message_id
    }

    /// `getSequenceNumber()`.
    #[must_use]
    pub fn get_sequence_number(&self) -> Option<&str> {
        self.sequence_number.as_deref()
    }
}
