//! `SendMessageBatchRequestEntry`.
//!
//! Upstream: async-aws/sqs src/ValueObject/SendMessageBatchRequestEntry.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::{MessageAttributeValue, MessageSystemAttributeValue};
use crate::enums::message_system_attribute_name_for_sends;

/// `SendMessageBatchRequestEntry`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SendMessageBatchRequestEntry {
    /// `Id`.
    pub id: String,
    /// `MessageBody`.
    pub message_body: String,
    /// `DelaySeconds`.
    pub delay_seconds: Option<i64>,
    /// `MessageAttributes`.
    pub message_attributes: Option<Vec<(String, MessageAttributeValue)>>,
    /// `MessageSystemAttributes`.
    pub message_system_attributes: Option<Vec<(String, MessageSystemAttributeValue)>>,
    /// `MessageDeduplicationId`.
    pub message_deduplication_id: Option<String>,
    /// `MessageGroupId`.
    pub message_group_id: Option<String>,
}

impl SendMessageBatchRequestEntry {
    const CLASS: &'static str = "AsyncAws\\Sqs\\ValueObject\\SendMessageBatchRequestEntry";

    /// `getDelaySeconds()`.
    #[must_use]
    pub const fn get_delay_seconds(&self) -> Option<i64> {
        self.delay_seconds
    }

    /// `getId()`.
    #[must_use]
    pub fn get_id(&self) -> &str {
        &self.id
    }

    /// `getMessageAttributes()`.
    #[must_use]
    pub fn get_message_attributes(&self) -> &[(String, MessageAttributeValue)] {
        self.message_attributes.as_deref().unwrap_or_default()
    }

    /// `getMessageBody()`.
    #[must_use]
    pub fn get_message_body(&self) -> &str {
        &self.message_body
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

    /// `getMessageSystemAttributes()`.
    #[must_use]
    pub fn get_message_system_attributes(&self) -> &[(String, MessageSystemAttributeValue)] {
        self.message_system_attributes
            .as_deref()
            .unwrap_or_default()
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        body.insert(Key::from("Id"), Value::from(self.id.as_str()));
        body.insert(
            Key::from("MessageBody"),
            Value::from(self.message_body.as_str()),
        );
        if let Some(value) = self.delay_seconds {
            body.insert(Key::from("DelaySeconds"), Value::from(value));
        }
        if let Some(value) = &self.message_attributes {
            body.insert(
                Key::from("MessageAttributes"),
                payload::map_of(value, |value| Value::Array(value.request_body())),
            );
        }
        if let Some(value) = &self.message_system_attributes {
            payload::check_keys(
                value,
                Self::CLASS,
                Enum {
                    name: "MessageSystemAttributeNameForSends",
                    exists: message_system_attribute_name_for_sends::exists,
                },
            )?;
            body.insert(
                Key::from("MessageSystemAttributes"),
                payload::map_of(value, |value| Value::Array(value.request_body())),
            );
        }
        if let Some(value) = &self.message_deduplication_id {
            body.insert(
                Key::from("MessageDeduplicationId"),
                Value::from(value.as_str()),
            );
        }
        if let Some(value) = &self.message_group_id {
            body.insert(Key::from("MessageGroupId"), Value::from(value.as_str()));
        }
        Ok(body)
    }
}
