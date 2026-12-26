//! `KeysAndAttributes`.
//!
//! Upstream: async-aws/dynamo-db src/ValueObject/KeysAndAttributes.php

use php2rs_async_aws_core::payload;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::AttributeMap;

/// `KeysAndAttributes`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeysAndAttributes {
    /// `Keys`.
    pub keys: Vec<AttributeMap>,
    /// `AttributesToGet`.
    pub attributes_to_get: Option<Vec<String>>,
    /// `ConsistentRead`.
    pub consistent_read: Option<bool>,
    /// `ProjectionExpression`.
    pub projection_expression: Option<String>,
    /// `ExpressionAttributeNames`.
    pub expression_attribute_names: Option<Vec<(String, String)>>,
}

impl KeysAndAttributes {
    /// `getAttributesToGet()`.
    #[must_use]
    pub fn get_attributes_to_get(&self) -> &[String] {
        self.attributes_to_get.as_deref().unwrap_or_default()
    }

    /// `getConsistentRead()`.
    #[must_use]
    pub const fn get_consistent_read(&self) -> Option<bool> {
        self.consistent_read
    }

    /// `getExpressionAttributeNames()`.
    #[must_use]
    pub fn get_expression_attribute_names(&self) -> &[(String, String)] {
        self.expression_attribute_names
            .as_deref()
            .unwrap_or_default()
    }

    /// `getKeys()`.
    #[must_use]
    pub fn get_keys(&self) -> &[AttributeMap] {
        &self.keys
    }

    /// `getProjectionExpression()`.
    #[must_use]
    pub fn get_projection_expression(&self) -> Option<&str> {
        self.projection_expression.as_deref()
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert(
            Key::from("Keys"),
            payload::list_of(&self.keys, |value| {
                payload::map_of(value, |value| Value::Array(value.request_body()))
            }),
        );
        if let Some(value) = &self.attributes_to_get {
            body.insert(Key::from("AttributesToGet"), payload::strings(value));
        }
        if let Some(value) = self.consistent_read {
            body.insert(Key::from("ConsistentRead"), Value::from(value));
        }
        if let Some(value) = &self.projection_expression {
            body.insert(
                Key::from("ProjectionExpression"),
                Value::from(value.as_str()),
            );
        }
        if let Some(value) = &self.expression_attribute_names {
            body.insert(
                Key::from("ExpressionAttributeNames"),
                payload::map_of(value, |value| Value::from(value.as_str())),
            );
        }
        body
    }
}
