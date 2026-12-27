//! `XksKeyConfigurationType`.
//!
//! Upstream: async-aws/kms src/ValueObject/XksKeyConfigurationType.php

/// `XksKeyConfigurationType`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct XksKeyConfigurationType {
    /// `Id`.
    pub id: Option<String>,
}

impl XksKeyConfigurationType {
    /// `getId()`.
    #[must_use]
    pub fn get_id(&self) -> Option<&str> {
        self.id.as_deref()
    }
}
