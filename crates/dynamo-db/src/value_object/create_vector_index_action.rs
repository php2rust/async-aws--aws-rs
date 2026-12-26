//! `CreateVectorIndexAction`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/CreateVectorIndexAction.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{Projection, SearchSchemaElement, VectorAttributeDefinition};
use crate::enums::vector_distance_function;

/// `CreateVectorIndexAction`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateVectorIndexAction {
    /// `IndexName`.
    pub index_name: String,
    /// `VectorAttribute`.
    pub vector_attribute: VectorAttributeDefinition,
    /// `SearchSchema`.
    pub search_schema: Option<Vec<SearchSchemaElement>>,
    /// `Projection`.
    pub projection: Projection,
    /// `Dimensions`.
    pub dimensions: i64,
    /// `DistanceFunction`.
    pub distance_function: String,
}

impl CreateVectorIndexAction {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\ValueObject\\CreateVectorIndexAction";

    /// `getDimensions()`.
    #[must_use]
    pub const fn get_dimensions(&self) -> i64 {
        self.dimensions
    }

    /// `getDistanceFunction()`.
    #[must_use]
    pub fn get_distance_function(&self) -> &str {
        &self.distance_function
    }

    /// `getIndexName()`.
    #[must_use]
    pub fn get_index_name(&self) -> &str {
        &self.index_name
    }

    /// `getProjection()`.
    #[must_use]
    pub const fn get_projection(&self) -> &Projection {
        &self.projection
    }

    /// `getSearchSchema()`.
    #[must_use]
    pub fn get_search_schema(&self) -> &[SearchSchemaElement] {
        self.search_schema.as_deref().unwrap_or_default()
    }

    /// `getVectorAttribute()`.
    #[must_use]
    pub const fn get_vector_attribute(&self) -> &VectorAttributeDefinition {
        &self.vector_attribute
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("IndexName"),
            Value::from(self.index_name.as_str()),
        );
        body.insert(
            Key::from("VectorAttribute"),
            Value::Array(self.vector_attribute.request_body()),
        );
        if let Some(value) = &self.search_schema {
            body.insert(
                Key::from("SearchSchema"),
                payload::list(value, |value| value.request_body().map(Value::Array))?,
            );
        }
        body.insert(
            Key::from("Projection"),
            self.projection.request_body().map(Value::Array)?,
        );
        body.insert(Key::from("Dimensions"), Value::from(self.dimensions));
        body.insert(
            Key::from("DistanceFunction"),
            payload::enumeration(
                &self.distance_function,
                "DistanceFunction",
                Self::CLASS,
                Enum {
                    name: "VectorDistanceFunction",
                    exists: vector_distance_function::exists,
                },
            )?,
        );
        Ok(body)
    }
}
