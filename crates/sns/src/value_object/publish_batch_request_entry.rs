//! `PublishBatchRequestEntry`.
//!
//! Upstream: async-aws/sns src/ValueObject/PublishBatchRequestEntry.php

use php2rs_async_aws_core::payload;
use php2rs_compatibility_tools::value::{PhpArray, Value};

use super::MessageAttributeValue;

/// `PublishBatchRequestEntry`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PublishBatchRequestEntry {
    /// `Id`.
    pub id: String,
    /// `Message`.
    pub message: String,
    /// `Subject`.
    pub subject: Option<String>,
    /// `MessageStructure`.
    pub message_structure: Option<String>,
    /// `MessageAttributes`.
    pub message_attributes: Option<Vec<(String, MessageAttributeValue)>>,
    /// `MessageDeduplicationId`.
    pub message_deduplication_id: Option<String>,
    /// `MessageGroupId`.
    pub message_group_id: Option<String>,
}

impl PublishBatchRequestEntry {
    /// `getId()`.
    #[must_use]
    pub fn get_id(&self) -> &str {
        &self.id
    }

    /// `getMessage()`.
    #[must_use]
    pub fn get_message(&self) -> &str {
        &self.message
    }

    /// `getMessageAttributes()`.
    #[must_use]
    pub fn get_message_attributes(&self) -> &[(String, MessageAttributeValue)] {
        self.message_attributes.as_deref().unwrap_or_default()
    }

    /// `getMessageDeduplicationId()`.
    #[must_use]
    pub fn get_message_deduplication_id(&self) -> Option<&str> {
        self.message_deduplication_id.as_deref()
    }

    /// `getMessageGroupId()`.
    #[must_use]
    pub fn get_message_group_id(&self) -> Option<&str> {
        self.message_group_id.as_deref()
    }

    /// `getMessageStructure()`.
    #[must_use]
    pub fn get_message_structure(&self) -> Option<&str> {
        self.message_structure.as_deref()
    }

    /// `getSubject()`.
    #[must_use]
    pub fn get_subject(&self) -> Option<&str> {
        self.subject.as_deref()
    }

    /// `requestBody()`.
    #[must_use]
    pub fn request_body(&self) -> PhpArray {
        let mut body = PhpArray::new();
        body.insert("Id", Value::from(self.id.as_str()));
        body.insert("Message", Value::from(self.message.as_str()));
        if let Some(value) = &self.subject {
            body.insert("Subject", Value::from(value.as_str()));
        }
        if let Some(value) = &self.message_structure {
            body.insert("MessageStructure", Value::from(value.as_str()));
        }
        if let Some(value) = &self.message_attributes {
            for (index, (name, item)) in value.iter().enumerate() {
                let index = index + 1;
                body.insert(
                    format!("MessageAttributes.entry.{index}.Name"),
                    Value::from(name.as_str()),
                );
                payload::nest(
                    &mut body,
                    &format!("MessageAttributes.entry.{index}.Value"),
                    &item.request_body(),
                );
            }
        }
        if let Some(value) = &self.message_deduplication_id {
            body.insert("MessageDeduplicationId", Value::from(value.as_str()));
        }
        if let Some(value) = &self.message_group_id {
            body.insert("MessageGroupId", Value::from(value.as_str()));
        }
        body
    }
}
