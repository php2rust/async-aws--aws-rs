//! `ChangeMessageVisibilityBatchResultEntry`.
//!
//! Upstream: async-aws/sqs src/ValueObject/ChangeMessageVisibilityBatchResultEntry.php

/// `ChangeMessageVisibilityBatchResultEntry`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeMessageVisibilityBatchResultEntry {
    /// `Id`.
    pub id: String,
}

impl ChangeMessageVisibilityBatchResultEntry {
    /// `getId()`.
    #[must_use]
    pub fn get_id(&self) -> &str {
        &self.id
    }
}
