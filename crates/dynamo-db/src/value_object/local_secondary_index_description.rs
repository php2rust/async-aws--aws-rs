//! `LocalSecondaryIndexDescription`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/LocalSecondaryIndexDescription.php

use super::{KeySchemaElement, Projection};

/// `LocalSecondaryIndexDescription`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocalSecondaryIndexDescription {
    /// `IndexName`.
    pub index_name: Option<String>,
    /// `KeySchema`.
    pub key_schema: Option<Vec<KeySchemaElement>>,
    /// `Projection`.
    pub projection: Option<Projection>,
    /// `IndexSizeBytes`.
    pub index_size_bytes: Option<i64>,
    /// `ItemCount`.
    pub item_count: Option<i64>,
    /// `IndexArn`.
    pub index_arn: Option<String>,
}

impl LocalSecondaryIndexDescription {
    /// `getIndexArn()`.
    #[must_use]
    pub fn get_index_arn(&self) -> Option<&str> {
        self.index_arn.as_deref()
    }

    /// `getIndexName()`.
    #[must_use]
    pub fn get_index_name(&self) -> Option<&str> {
        self.index_name.as_deref()
    }

    /// `getIndexSizeBytes()`.
    #[must_use]
    pub const fn get_index_size_bytes(&self) -> Option<i64> {
        self.index_size_bytes
    }

    /// `getItemCount()`.
    #[must_use]
    pub const fn get_item_count(&self) -> Option<i64> {
        self.item_count
    }

    /// `getKeySchema()`.
    #[must_use]
    pub fn get_key_schema(&self) -> &[KeySchemaElement] {
        self.key_schema.as_deref().unwrap_or_default()
    }

    /// `getProjection()`.
    #[must_use]
    pub const fn get_projection(&self) -> Option<&Projection> {
        self.projection.as_ref()
    }
}
