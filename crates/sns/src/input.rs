//! The input of `Publish`: a query-protocol request
//! (`application/x-www-form-urlencoded`).
//!
//! Upstream: async-aws/sns src/Input/PublishInput.php

mod create_platform_endpoint_input;
mod create_topic_input;
mod delete_endpoint_input;
mod delete_topic_input;
mod list_subscriptions_by_topic_input;
mod list_topics_input;
mod publish_batch_input;
mod subscribe_input;
mod unsubscribe_input;

pub use create_platform_endpoint_input::CreatePlatformEndpointInput;
pub use create_topic_input::CreateTopicInput;
pub use delete_endpoint_input::DeleteEndpointInput;
pub use delete_topic_input::DeleteTopicInput;
pub use list_subscriptions_by_topic_input::ListSubscriptionsByTopicInput;
pub use list_topics_input::ListTopicsInput;
pub use publish_batch_input::PublishBatchInput;
pub use subscribe_input::SubscribeInput;
pub use unsubscribe_input::UnsubscribeInput;

use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::request::Request;
use php2rs_async_aws_core::stream;
use php2rs_compatibility_tools::value::{PhpArray, Value, url};

use crate::value_object::MessageAttributeValue;

/// `PublishInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PublishInput {
    /// `@region`.
    pub region: Option<String>,
    /// `TopicArn`.
    pub topic_arn: Option<String>,
    /// `TargetArn`.
    pub target_arn: Option<String>,
    /// `PhoneNumber`.
    pub phone_number: Option<String>,
    /// `Message` (required).
    pub message: Option<String>,
    /// `Subject`.
    pub subject: Option<String>,
    /// `MessageStructure`.
    pub message_structure: Option<String>,
    /// `MessageAttributes`: name => value.
    pub message_attributes: Option<Vec<(String, MessageAttributeValue)>>,
    /// `MessageDeduplicationId`.
    pub message_deduplication_id: Option<String>,
    /// `MessageGroupId`.
    pub message_group_id: Option<String>,
}

impl PublishInput {
    const CLASS: &'static str = "AsyncAws\\Sns\\Input\\PublishInput";

    /// `requestBody()`, after `Action` and `Version`.
    fn request_body(&self, payload: &mut PhpArray) -> Result<()> {
        let string = |payload: &mut PhpArray, name: &str, value: Option<&String>| {
            if let Some(value) = value {
                payload.insert(name, Value::from(value.as_str()));
            }
        };
        string(payload, "TopicArn", self.topic_arn.as_ref());
        string(payload, "TargetArn", self.target_arn.as_ref());
        string(payload, "PhoneNumber", self.phone_number.as_ref());
        let message = self.message.as_ref().ok_or_else(|| {
            Error::invalid_argument(format!(
                "Missing parameter \"Message\" for \"{}\". The value cannot be null.",
                Self::CLASS
            ))
        })?;
        payload.insert("Message", Value::from(message.as_str()));
        string(payload, "Subject", self.subject.as_ref());
        string(payload, "MessageStructure", self.message_structure.as_ref());
        for (index, (name, value)) in self.message_attributes.iter().flatten().enumerate() {
            let index = index + 1;
            payload.insert(
                format!("MessageAttributes.entry.{index}.Name"),
                Value::from(name.as_str()),
            );
            for (key, value) in value.request_body().iter() {
                let key = String::from_utf8_lossy(&key.bytes()).into_owned();
                payload.insert(
                    format!("MessageAttributes.entry.{index}.Value.{key}"),
                    value.clone(),
                );
            }
        }
        string(
            payload,
            "MessageDeduplicationId",
            self.message_deduplication_id.as_ref(),
        );
        string(payload, "MessageGroupId", self.message_group_id.as_ref());
        Ok(())
    }
}

impl Input for PublishInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let mut payload = PhpArray::new();
        payload.insert("Action", Value::from("Publish"));
        payload.insert("Version", Value::from("2010-03-31"));
        self.request_body(&mut payload)?;
        let body = url::http_build_query(&payload, b"&").unwrap_or_default();
        Ok(Request::new(
            "POST",
            "/",
            Vec::new(),
            vec![(
                "content-type".to_owned(),
                "application/x-www-form-urlencoded".to_owned(),
            )],
            stream::create(Some(&body)),
            "",
        ))
    }
}
