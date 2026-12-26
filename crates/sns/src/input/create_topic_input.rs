//! The input of `CreateTopic`.
//!
//! Upstream: async-aws/sns src/Input/CreateTopicInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::Request;
use php2rs_compatibility_tools::value::{PhpArray, Value};

use crate::value_object::Tag;

/// `CreateTopicInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateTopicInput {
    /// `@region`.
    pub region: Option<String>,
    /// `Name`.
    pub name: Option<String>,
    /// `Attributes`.
    pub attributes: Option<Vec<(String, String)>>,
    /// `Tags`.
    pub tags: Option<Vec<Tag>>,
    /// `DataProtectionPolicy`.
    pub data_protection_policy: Option<String>,
}

impl CreateTopicInput {
    const CLASS: &'static str = "AsyncAws\\Sns\\Input\\CreateTopicInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(self.name.as_deref(), "Name", Self::CLASS)?;
        body.insert("Name", Value::from(value));
        if let Some(value) = &self.attributes {
            payload::query_map(&mut body, "Attributes", value);
        }
        if let Some(value) = &self.tags {
            for (index, item) in value.iter().enumerate() {
                payload::nest(
                    &mut body,
                    &format!("Tags.member.{}", index + 1),
                    &item.request_body(),
                );
            }
        }
        if let Some(value) = &self.data_protection_policy {
            body.insert("DataProtectionPolicy", Value::from(value.as_str()));
        }
        Ok(body)
    }
}

impl Input for CreateTopicInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        Ok(payload::query_request(
            "CreateTopic",
            "2010-03-31",
            &self.request_body()?,
        ))
    }
}
