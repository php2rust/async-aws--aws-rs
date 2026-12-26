//! `CancellationReason`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/CancellationReason.php

use super::{AttributeMap, AttributeValue};

/// `CancellationReason`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CancellationReason {
    /// `Item`.
    pub item: Option<AttributeMap>,
    /// `Code`.
    pub code: Option<String>,
    /// `Message`.
    pub message: Option<String>,
}

impl CancellationReason {
    /// `getCode()`.
    #[must_use]
    pub fn get_code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// `getItem()`.
    #[must_use]
    pub fn get_item(&self) -> &[(String, AttributeValue)] {
        self.item.as_deref().unwrap_or_default()
    }

    /// `getMessage()`.
    #[must_use]
    pub fn get_message(&self) -> Option<&str> {
        self.message.as_deref()
    }
}
