//! `ThrottlingReason`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/ThrottlingReason.php

/// `ThrottlingReason`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ThrottlingReason {
    /// `reason`.
    pub reason: Option<String>,
    /// `resource`.
    pub resource: Option<String>,
}

impl ThrottlingReason {
    /// `getReason()`.
    #[must_use]
    pub fn get_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }

    /// `getResource()`.
    #[must_use]
    pub fn get_resource(&self) -> Option<&str> {
        self.resource.as_deref()
    }
}
