//! `SearchSchemaElement`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/SearchSchemaElement.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::search_schema_element_type;

/// `SearchSchemaElement`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchSchemaElement {
    /// `AttributeName`.
    pub attribute_name: String,
    /// `SearchSchemaElementType`.
    pub search_schema_element_type: String,
}

impl SearchSchemaElement {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\ValueObject\\SearchSchemaElement";

    /// `getAttributeName()`.
    #[must_use]
    pub fn get_attribute_name(&self) -> &str {
        &self.attribute_name
    }

    /// `getSearchSchemaElementType()`.
    #[must_use]
    pub fn get_search_schema_element_type(&self) -> &str {
        &self.search_schema_element_type
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("AttributeName"),
            Value::from(self.attribute_name.as_str()),
        );
        body.insert(
            Key::from("SearchSchemaElementType"),
            payload::enumeration(
                &self.search_schema_element_type,
                "SearchSchemaElementType",
                Self::CLASS,
                Enum {
                    name: "SearchSchemaElementType",
                    exists: search_schema_element_type::exists,
                },
            )?,
        );
        Ok(body)
    }
}
