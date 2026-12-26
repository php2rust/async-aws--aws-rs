//! `AttributeValueUpdate`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/AttributeValueUpdate.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::AttributeValue;
use crate::enums::attribute_action;

/// `AttributeValueUpdate`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttributeValueUpdate {
    /// `Value`.
    pub value: Option<AttributeValue>,
    /// `Action`.
    pub action: Option<String>,
}

impl AttributeValueUpdate {
    const CLASS: &'static str = "AsyncAws\\DynamoDb\\ValueObject\\AttributeValueUpdate";

    /// `getAction()`.
    #[must_use]
    pub fn get_action(&self) -> Option<&str> {
        self.action.as_deref()
    }

    /// `getValue()`.
    #[must_use]
    pub const fn get_value(&self) -> Option<&AttributeValue> {
        self.value.as_ref()
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.value {
            body.insert(Key::from("Value"), Value::Array(value.request_body()));
        }
        if let Some(value) = &self.action {
            body.insert(
                Key::from("Action"),
                payload::enumeration(
                    value,
                    "Action",
                    Self::CLASS,
                    Enum {
                        name: "AttributeAction",
                        exists: attribute_action::exists,
                    },
                )?,
            );
        }
        Ok(body)
    }
}
