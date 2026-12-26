//! `Condition`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/Condition.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::AttributeValue;
use crate::enums::comparison_operator;

/// `Condition`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Condition {
    /// `AttributeValueList`.
    pub attribute_value_list: Option<Vec<AttributeValue>>,
    /// `ComparisonOperator`.
    pub comparison_operator: String,
}

impl Condition {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\ValueObject\\Condition";

    /// `getAttributeValueList()`.
    #[must_use]
    pub fn get_attribute_value_list(&self) -> &[AttributeValue] {
        self.attribute_value_list.as_deref().unwrap_or_default()
    }

    /// `getComparisonOperator()`.
    #[must_use]
    pub fn get_comparison_operator(&self) -> &str {
        &self.comparison_operator
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.attribute_value_list {
            body.insert(
                Key::from("AttributeValueList"),
                payload::list_of(value, |value| Value::Array(value.request_body())),
            );
        }
        body.insert(
            Key::from("ComparisonOperator"),
            payload::enumeration(
                &self.comparison_operator,
                "ComparisonOperator",
                Self::CLASS,
                Enum {
                    name: "ComparisonOperator",
                    exists: comparison_operator::exists,
                },
            )?,
        );
        Ok(body)
    }
}
