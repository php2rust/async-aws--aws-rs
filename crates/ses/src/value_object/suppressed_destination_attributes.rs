//! `SuppressedDestinationAttributes`.
//!
//! Upstream: async-aws/ses src/ValueObject/SuppressedDestinationAttributes.php

/// `SuppressedDestinationAttributes`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SuppressedDestinationAttributes {
    /// `MessageId`.
    pub message_id: Option<String>,
    /// `FeedbackId`.
    pub feedback_id: Option<String>,
}

impl SuppressedDestinationAttributes {
    /// `getFeedbackId()`.
    #[must_use]
    pub fn get_feedback_id(&self) -> Option<&str> {
        self.feedback_id.as_deref()
    }

    /// `getMessageId()`.
    #[must_use]
    pub fn get_message_id(&self) -> Option<&str> {
        self.message_id.as_deref()
    }
}
