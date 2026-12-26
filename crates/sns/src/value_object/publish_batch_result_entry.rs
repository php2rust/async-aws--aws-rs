//! `PublishBatchResultEntry`.
//!
//! Upstream: async-aws/sns src/ValueObject/PublishBatchResultEntry.php

/// `PublishBatchResultEntry`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PublishBatchResultEntry {
    /// `Id`.
    pub id: Option<String>,
    /// `MessageId`.
    pub message_id: Option<String>,
    /// `SequenceNumber`.
    pub sequence_number: Option<String>,
}

impl PublishBatchResultEntry {
    /// `getId()`.
    #[must_use]
    pub fn get_id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// `getMessageId()`.
    #[must_use]
    pub fn get_message_id(&self) -> Option<&str> {
        self.message_id.as_deref()
    }

    /// `getSequenceNumber()`.
    #[must_use]
    pub fn get_sequence_number(&self) -> Option<&str> {
        self.sequence_number.as_deref()
    }
}
