//! The inputs of the ported SQS operations. Each builds an
//! `application/x-amz-json-1.0` request whose `X-Amz-Target` names the
//! operation.
//!
//! Upstream: async-aws/sqs src/Input/ChangeMessageVisibilityRequest.php src/Input/CreateQueueRequest.php src/Input/DeleteMessageRequest.php src/Input/GetQueueAttributesRequest.php src/Input/GetQueueUrlRequest.php src/Input/PurgeQueueRequest.php src/Input/ReceiveMessageRequest.php src/Input/SendMessageRequest.php

mod add_permission_request;
mod cancel_message_move_task_request;
mod change_message_visibility_batch_request;
mod delete_message_batch_request;
mod delete_queue_request;
mod list_dead_letter_source_queues_request;
mod list_message_move_tasks_request;
mod list_queues_request;
mod send_message_batch_request;
mod start_message_move_task_request;

pub use add_permission_request::AddPermissionRequest;
pub use cancel_message_move_task_request::CancelMessageMoveTaskRequest;
pub use change_message_visibility_batch_request::ChangeMessageVisibilityBatchRequest;
pub use delete_message_batch_request::DeleteMessageBatchRequest;
pub use delete_queue_request::DeleteQueueRequest;
pub use list_dead_letter_source_queues_request::ListDeadLetterSourceQueuesRequest;
pub use list_message_move_tasks_request::ListMessageMoveTasksRequest;
pub use list_queues_request::ListQueuesRequest;
pub use send_message_batch_request::SendMessageBatchRequest;
pub use start_message_move_task_request::StartMessageMoveTaskRequest;

use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::request::{Request, json_rpc_request};
use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::{
    message_system_attribute_name, message_system_attribute_name_for_sends, queue_attribute_name,
};
use crate::value_object::{MessageAttributeValue, MessageSystemAttributeValue};

/// `InvalidArgument('Missing parameter "<name>" for "<class>". The value
/// cannot be null.')`.
fn missing(name: &str, class: &str) -> Error {
    Error::invalid_argument(format!(
        "Missing parameter \"{name}\" for \"{class}\". The value cannot be null."
    ))
}

/// A required field of the payload.
fn required<'a, T>(value: Option<&'a T>, name: &str, class: &str) -> Result<&'a T>
where
    T: ?Sized,
{
    value.ok_or_else(|| missing(name, class))
}

/// A map of the payload: `new \stdClass()` when it is empty, so that it
/// encodes as `{}`.
fn map(entries: PhpArray) -> Value {
    if entries.is_empty() {
        StdClass::object(PhpArray::new())
    } else {
        Value::Array(entries)
    }
}

/// A list of strings.
fn list<'a>(values: impl IntoIterator<Item = &'a String>) -> Value {
    Value::Array(PhpArray::list(
        values.into_iter().map(|value| Value::from(value.as_str())),
    ))
}

/// Checks each name of a list against an enum.
fn check_names(
    values: &[String],
    exists: fn(&str) -> bool,
    parameter: &str,
    class: &str,
    enum_name: &str,
) -> Result<()> {
    values.iter().find(|value| !exists(value)).map_or_else(
        || Ok(()),
        |value| {
            Err(Error::invalid_argument(format!(
                "Invalid parameter \"{parameter}\" for \"{class}\". The value \"{value}\" is not a valid \"{enum_name}\"."
            )))
        },
    )
}

/// An enum check: the `exists()` function and the enum's class name.
type EnumCheck<'a> = (fn(&str) -> bool, &'a str);

/// The payload of attribute values: name => `requestBody()`.
fn attribute_values(
    values: &[(String, MessageAttributeValue)],
    exists: Option<EnumCheck<'_>>,
    class: &str,
) -> Result<Value> {
    let mut payload = PhpArray::new();
    for (name, value) in values {
        if let Some((exists, enum_name)) = exists
            && !exists(name)
        {
            return Err(Error::invalid_argument(format!(
                "Invalid key for \"{class}\". The value \"{name}\" is not a valid \"{enum_name}\"."
            )));
        }
        payload.insert(Key::from(name.as_str()), Value::Array(value.request_body()));
    }
    Ok(map(payload))
}

/// `ChangeMessageVisibilityRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeMessageVisibilityRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueUrl` (required).
    pub queue_url: Option<String>,
    /// `ReceiptHandle` (required).
    pub receipt_handle: Option<String>,
    /// `VisibilityTimeout` (required).
    pub visibility_timeout: Option<i64>,
}

impl ChangeMessageVisibilityRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\ChangeMessageVisibilityRequest";
}

impl Input for ChangeMessageVisibilityRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let mut payload = PhpArray::new();
        let queue_url = required(self.queue_url.as_deref(), "QueueUrl", Self::CLASS)?;
        payload.insert(Key::from("QueueUrl"), Value::from(queue_url));
        let receipt_handle =
            required(self.receipt_handle.as_deref(), "ReceiptHandle", Self::CLASS)?;
        payload.insert(Key::from("ReceiptHandle"), Value::from(receipt_handle));
        let timeout = required(
            self.visibility_timeout.as_ref(),
            "VisibilityTimeout",
            Self::CLASS,
        )?;
        payload.insert(Key::from("VisibilityTimeout"), Value::Int(*timeout));
        json_rpc_request("AmazonSQS.ChangeMessageVisibility", &payload)
    }
}

/// `CreateQueueRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateQueueRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueName` (required).
    pub queue_name: Option<String>,
    /// `Attributes`: `QueueAttributeName` => value.
    pub attributes: Option<Vec<(String, String)>>,
    /// `tags`.
    pub tags: Option<Vec<(String, String)>>,
}

impl CreateQueueRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\CreateQueueRequest";
}

impl Input for CreateQueueRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let mut payload = PhpArray::new();
        let queue_name = required(self.queue_name.as_deref(), "QueueName", Self::CLASS)?;
        payload.insert(Key::from("QueueName"), Value::from(queue_name));
        if let Some(attributes) = &self.attributes {
            let mut entries = PhpArray::new();
            for (name, value) in attributes {
                if !queue_attribute_name::exists(name) {
                    return Err(Error::invalid_argument(format!(
                        "Invalid key for \"{}\". The value \"{name}\" is not a valid \"QueueAttributeName\".",
                        Self::CLASS
                    )));
                }
                entries.insert(Key::from(name.as_str()), Value::from(value.as_str()));
            }
            payload.insert(Key::from("Attributes"), map(entries));
        }
        if let Some(tags) = &self.tags {
            let mut entries = PhpArray::new();
            for (name, value) in tags {
                entries.insert(Key::from(name.as_str()), Value::from(value.as_str()));
            }
            payload.insert(Key::from("tags"), map(entries));
        }
        json_rpc_request("AmazonSQS.CreateQueue", &payload)
    }
}

/// `DeleteMessageRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteMessageRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueUrl` (required).
    pub queue_url: Option<String>,
    /// `ReceiptHandle` (required).
    pub receipt_handle: Option<String>,
}

impl DeleteMessageRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\DeleteMessageRequest";
}

impl Input for DeleteMessageRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let mut payload = PhpArray::new();
        let queue_url = required(self.queue_url.as_deref(), "QueueUrl", Self::CLASS)?;
        payload.insert(Key::from("QueueUrl"), Value::from(queue_url));
        let receipt_handle =
            required(self.receipt_handle.as_deref(), "ReceiptHandle", Self::CLASS)?;
        payload.insert(Key::from("ReceiptHandle"), Value::from(receipt_handle));
        json_rpc_request("AmazonSQS.DeleteMessage", &payload)
    }
}

/// `GetQueueAttributesRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetQueueAttributesRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueUrl` (required).
    pub queue_url: Option<String>,
    /// `AttributeNames`: `QueueAttributeName` values.
    pub attribute_names: Option<Vec<String>>,
}

impl GetQueueAttributesRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\GetQueueAttributesRequest";
}

impl Input for GetQueueAttributesRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let mut payload = PhpArray::new();
        let queue_url = required(self.queue_url.as_deref(), "QueueUrl", Self::CLASS)?;
        payload.insert(Key::from("QueueUrl"), Value::from(queue_url));
        if let Some(names) = &self.attribute_names {
            check_names(
                names,
                queue_attribute_name::exists,
                "AttributeNames",
                Self::CLASS,
                "QueueAttributeName",
            )?;
            payload.insert(Key::from("AttributeNames"), list(names));
        }
        json_rpc_request("AmazonSQS.GetQueueAttributes", &payload)
    }
}

/// `GetQueueUrlRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetQueueUrlRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueName` (required).
    pub queue_name: Option<String>,
    /// `QueueOwnerAWSAccountId`.
    pub queue_owner_aws_account_id: Option<String>,
}

impl GetQueueUrlRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\GetQueueUrlRequest";
}

impl Input for GetQueueUrlRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let mut payload = PhpArray::new();
        let queue_name = required(self.queue_name.as_deref(), "QueueName", Self::CLASS)?;
        payload.insert(Key::from("QueueName"), Value::from(queue_name));
        if let Some(account_id) = &self.queue_owner_aws_account_id {
            payload.insert(
                Key::from("QueueOwnerAWSAccountId"),
                Value::from(account_id.as_str()),
            );
        }
        json_rpc_request("AmazonSQS.GetQueueUrl", &payload)
    }
}

/// `PurgeQueueRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PurgeQueueRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueUrl` (required).
    pub queue_url: Option<String>,
}

impl PurgeQueueRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\PurgeQueueRequest";
}

impl Input for PurgeQueueRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let mut payload = PhpArray::new();
        let queue_url = required(self.queue_url.as_deref(), "QueueUrl", Self::CLASS)?;
        payload.insert(Key::from("QueueUrl"), Value::from(queue_url));
        json_rpc_request("AmazonSQS.PurgeQueue", &payload)
    }
}

/// `ReceiveMessageRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReceiveMessageRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueUrl` (required).
    pub queue_url: Option<String>,
    /// `AttributeNames` (deprecated by AWS): `MessageSystemAttributeName`
    /// values.
    pub attribute_names: Option<Vec<String>>,
    /// `MessageSystemAttributeNames`: `MessageSystemAttributeName` values.
    pub message_system_attribute_names: Option<Vec<String>>,
    /// `MessageAttributeNames`.
    pub message_attribute_names: Option<Vec<String>>,
    /// `MaxNumberOfMessages`.
    pub max_number_of_messages: Option<i64>,
    /// `VisibilityTimeout`.
    pub visibility_timeout: Option<i64>,
    /// `WaitTimeSeconds`.
    pub wait_time_seconds: Option<i64>,
    /// `ReceiveRequestAttemptId`.
    pub receive_request_attempt_id: Option<String>,
}

impl ReceiveMessageRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\ReceiveMessageRequest";
}

impl Input for ReceiveMessageRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let mut payload = PhpArray::new();
        let queue_url = required(self.queue_url.as_deref(), "QueueUrl", Self::CLASS)?;
        payload.insert(Key::from("QueueUrl"), Value::from(queue_url));
        // Upstream triggers an E_USER_DEPRECATED for `AttributeNames`,
        // silenced by `@`: nothing to report.
        for (field, name) in [
            (&self.attribute_names, "AttributeNames"),
            (
                &self.message_system_attribute_names,
                "MessageSystemAttributeNames",
            ),
        ] {
            if let Some(names) = field {
                check_names(
                    names,
                    message_system_attribute_name::exists,
                    name,
                    Self::CLASS,
                    "MessageSystemAttributeName",
                )?;
                payload.insert(Key::from(name), list(names));
            }
        }
        if let Some(names) = &self.message_attribute_names {
            payload.insert(Key::from("MessageAttributeNames"), list(names));
        }
        for (field, name) in [
            (self.max_number_of_messages, "MaxNumberOfMessages"),
            (self.visibility_timeout, "VisibilityTimeout"),
            (self.wait_time_seconds, "WaitTimeSeconds"),
        ] {
            if let Some(value) = field {
                payload.insert(Key::from(name), Value::Int(value));
            }
        }
        if let Some(attempt_id) = &self.receive_request_attempt_id {
            payload.insert(
                Key::from("ReceiveRequestAttemptId"),
                Value::from(attempt_id.as_str()),
            );
        }
        json_rpc_request("AmazonSQS.ReceiveMessage", &payload)
    }
}

/// `SendMessageRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SendMessageRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `QueueUrl` (required).
    pub queue_url: Option<String>,
    /// `MessageBody` (required).
    pub message_body: Option<String>,
    /// `DelaySeconds`.
    pub delay_seconds: Option<i64>,
    /// `MessageAttributes`: name => value.
    pub message_attributes: Option<Vec<(String, MessageAttributeValue)>>,
    /// `MessageSystemAttributes`: `MessageSystemAttributeNameForSends` =>
    /// value.
    pub message_system_attributes: Option<Vec<(String, MessageSystemAttributeValue)>>,
    /// `MessageDeduplicationId`.
    pub message_deduplication_id: Option<String>,
    /// `MessageGroupId`.
    pub message_group_id: Option<String>,
}

impl SendMessageRequest {
    const CLASS: &'static str = "AsyncAws\\Sqs\\Input\\SendMessageRequest";
}

impl Input for SendMessageRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let mut payload = PhpArray::new();
        let queue_url = required(self.queue_url.as_deref(), "QueueUrl", Self::CLASS)?;
        payload.insert(Key::from("QueueUrl"), Value::from(queue_url));
        let body = required(self.message_body.as_deref(), "MessageBody", Self::CLASS)?;
        payload.insert(Key::from("MessageBody"), Value::from(body));
        if let Some(delay) = self.delay_seconds {
            payload.insert(Key::from("DelaySeconds"), Value::Int(delay));
        }
        if let Some(attributes) = &self.message_attributes {
            payload.insert(
                Key::from("MessageAttributes"),
                attribute_values(attributes, None, Self::CLASS)?,
            );
        }
        if let Some(attributes) = &self.message_system_attributes {
            payload.insert(
                Key::from("MessageSystemAttributes"),
                attribute_values(
                    attributes,
                    Some((
                        message_system_attribute_name_for_sends::exists,
                        "MessageSystemAttributeNameForSends",
                    )),
                    Self::CLASS,
                )?,
            );
        }
        if let Some(id) = &self.message_deduplication_id {
            payload.insert(
                Key::from("MessageDeduplicationId"),
                Value::from(id.as_str()),
            );
        }
        if let Some(id) = &self.message_group_id {
            payload.insert(Key::from("MessageGroupId"), Value::from(id.as_str()));
        }
        json_rpc_request("AmazonSQS.SendMessage", &payload)
    }
}
