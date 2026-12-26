//! `VectorIndexDescription`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/VectorIndexDescription.php

use super::{Projection, SearchSchemaElement, VectorAttributeDefinition};

/// `VectorIndexDescription`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VectorIndexDescription {
    /// `IndexName`.
    pub index_name: Option<String>,
    /// `SearchSchema`.
    pub search_schema: Option<Vec<SearchSchemaElement>>,
    /// `Projection`.
    pub projection: Option<Projection>,
    /// `VectorAttribute`.
    pub vector_attribute: Option<VectorAttributeDefinition>,
    /// `Dimensions`.
    pub dimensions: Option<i64>,
    /// `DistanceFunction`.
    pub distance_function: Option<String>,
    /// `IndexStatus`.
    pub index_status: Option<String>,
    /// `Backfilling`.
    pub backfilling: Option<bool>,
    /// `IndexSizeBytes`.
    pub index_size_bytes: Option<i64>,
    /// `ItemCount`.
    pub item_count: Option<i64>,
    /// `IndexArn`.
    pub index_arn: Option<String>,
}

impl VectorIndexDescription {
    /// `getBackfilling()`.
    #[must_use]
    pub const fn get_backfilling(&self) -> Option<bool> {
        self.backfilling
    }

    /// `getDimensions()`.
    #[must_use]
    pub const fn get_dimensions(&self) -> Option<i64> {
        self.dimensions
    }

    /// `getDistanceFunction()`.
    #[must_use]
    pub fn get_distance_function(&self) -> Option<&str> {
        self.distance_function.as_deref()
    }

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

    /// `getIndexStatus()`.
    #[must_use]
    pub fn get_index_status(&self) -> Option<&str> {
        self.index_status.as_deref()
    }

    /// `getItemCount()`.
    #[must_use]
    pub const fn get_item_count(&self) -> Option<i64> {
        self.item_count
    }

    /// `getProjection()`.
    #[must_use]
    pub const fn get_projection(&self) -> Option<&Projection> {
        self.projection.as_ref()
    }

    /// `getSearchSchema()`.
    #[must_use]
    pub fn get_search_schema(&self) -> &[SearchSchemaElement] {
        self.search_schema.as_deref().unwrap_or_default()
    }

    /// `getVectorAttribute()`.
    #[must_use]
    pub const fn get_vector_attribute(&self) -> Option<&VectorAttributeDefinition> {
        self.vector_attribute.as_ref()
    }
}
