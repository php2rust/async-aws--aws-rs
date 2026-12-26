//! `DeleteMessageBatchResultEntry`.
//!
//! Upstream: async-aws/sqs src/ValueObject/DeleteMessageBatchResultEntry.php

/// `DeleteMessageBatchResultEntry`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteMessageBatchResultEntry {
    /// `Id`.
    pub id: String,
}

impl DeleteMessageBatchResultEntry {
    /// `getId()`.
    #[must_use]
    pub fn get_id(&self) -> &str {
        &self.id
    }
}
