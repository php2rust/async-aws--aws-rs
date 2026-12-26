//! `DeleteVectorIndexAction`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/DeleteVectorIndexAction.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `DeleteVectorIndexAction`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteVectorIndexAction {
    /// `IndexName`.
    pub index_name: String,
}

impl DeleteVectorIndexAction {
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
