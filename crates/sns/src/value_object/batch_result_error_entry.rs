//! `BatchResultErrorEntry`.
//!
//! Upstream: async-aws/sns src/ValueObject/BatchResultErrorEntry.php

/// `BatchResultErrorEntry`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BatchResultErrorEntry {
    /// `Id`.
    pub id: String,
    /// `Code`.
    pub code: String,
    /// `Message`.
    pub message: Option<String>,
    /// `SenderFault`.
    pub sender_fault: bool,
}

impl BatchResultErrorEntry {
    /// `getCode()`.
    #[must_use]
    pub fn get_code(&self) -> &str {
        &self.code
    }

    /// `getId()`.
    #[must_use]
    pub fn get_id(&self) -> &str {
        &self.id
    }

    /// `getMessage()`.
    #[must_use]
    pub fn get_message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// `getSenderFault()`.
    #[must_use]
    pub const fn get_sender_fault(&self) -> bool {
        self.sender_fault
    }
}
