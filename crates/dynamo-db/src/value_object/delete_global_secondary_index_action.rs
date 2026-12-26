//! `DeleteGlobalSecondaryIndexAction`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/DeleteGlobalSecondaryIndexAction.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `DeleteGlobalSecondaryIndexAction`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteGlobalSecondaryIndexAction {
    /// `IndexName`.
    pub index_name: String,
}

impl DeleteGlobalSecondaryIndexAction {
    /// `getIndexName()`.
    #[must_use]
    pub fn get_index_name(&self) -> &str {
        &self.index_name
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("IndexName"),
            Value::from(self.index_name.as_str()),
        );
        body
    }
}
