//! The results of the ported SQS operations, and the `queueExists`
//! waiter.
//!
//! Upstream: async-aws/sqs src/Result/CreateQueueResult.php src/Result/GetQueueAttributesResult.php src/Result/GetQueueUrlResult.php src/Result/ReceiveMessageResult.php src/Result/SendMessageResult.php src/Result/QueueExistsWaiter.php

mod cancel_message_move_task_result;
mod change_message_visibility_batch_result;
mod delete_message_batch_result;
mod list_dead_letter_source_queues_result;
mod list_message_move_tasks_result;
mod list_queues_result;
mod read;
mod send_message_batch_result;
mod start_message_move_task_result;

pub use cancel_message_move_task_result::{CancelMessageMoveTaskData, CancelMessageMoveTaskResult};
pub use change_message_visibility_batch_result::{
    ChangeMessageVisibilityBatchData, ChangeMessageVisibilityBatchResult,
};
pub use delete_message_batch_result::{DeleteMessageBatchData, DeleteMessageBatchResult};
pub use list_dead_letter_source_queues_result::{
    ListDeadLetterSourceQueuesData, ListDeadLetterSourceQueuesResult,
};
pub use list_message_move_tasks_result::{ListMessageMoveTasksData, ListMessageMoveTasksResult};
pub use list_queues_result::{ListQueuesData, ListQueuesResult};
pub use send_message_batch_result::{SendMessageBatchData, SendMessageBatchResult};
pub use start_message_move_task_result::{StartMessageMoveTaskData, StartMessageMoveTaskResult};

use std::ops::Deref;

use php2rs_async_aws_core::exception::{HttpException, Result};
use php2rs_async_aws_core::php;
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;
use php2rs_async_aws_core::waiter::{Waiter, WaiterDefinition, WaiterState};
use php2rs_compatibility_tools::value::{PhpArray, base64};

use crate::enums::{message_system_attribute_name, queue_attribute_name};
use crate::input::GetQueueUrlRequest;
use crate::sqs_client::SqsClient;
use crate::value_object::{Message, MessageAttributeValue};

/// `$data[$key]` as an array, or an empty one (`empty($data[$key]) ? []`).
fn array_field(data: &PhpArray, key: &str) -> PhpArray {
    php::get(data, key)
        .and_then(php::as_array)
        .cloned()
        .unwrap_or_default()
}

/// A map of names to strings, with the names an enum does not know as
/// `UNKNOWN_TO_SDK`.
fn enum_map(json: &PhpArray, exists: fn(&str) -> bool, unknown: &str) -> Vec<(String, String)> {
    let mut items: Vec<(String, String)> = Vec::new();
    for (name, value) in json.iter() {
        let mut name = String::from_utf8_lossy(&name.bytes()).into_owned();
        if !exists(&name) {
            unknown.clone_into(&mut name);
        }
        let value = php::to_string(value).unwrap_or_default();
        if let Some(entry) = items.iter_mut().find(|(key, _)| *key == name) {
            entry.1 = value;
        } else {
            items.push((name, value));
        }
    }
    items
}

/// The fields of `CreateQueueResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateQueueData {
    /// `QueueUrl`.
    pub queue_url: Option<String>,
}

/// `CreateQueueResult`.
#[derive(Debug)]
pub struct CreateQueueResult(LazyResult<CreateQueueData>);

result_type!(
    CreateQueueResult,
    CreateQueueData,
    "AsyncAws\\Sqs\\Result\\CreateQueueResult"
);

impl CreateQueueResult {
    /// `getQueueUrl()`.
    pub fn get_queue_url(&self) -> Result<Option<String>> {
        let data = self.0.data(|response| {
            Ok(CreateQueueData {
                queue_url: php::get_string(&response.to_array()?, "QueueUrl"),
            })
        })?;
        Ok(data.queue_url.clone())
    }
}

/// The fields of `GetQueueAttributesResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetQueueAttributesData {
    /// `Attributes`: `QueueAttributeName` => value.
    pub attributes: Vec<(String, String)>,
}

/// `GetQueueAttributesResult`.
#[derive(Debug)]
pub struct GetQueueAttributesResult(LazyResult<GetQueueAttributesData>);

result_type!(
    GetQueueAttributesResult,
    GetQueueAttributesData,
    "AsyncAws\\Sqs\\Result\\GetQueueAttributesResult"
);

impl GetQueueAttributesResult {
    /// `getAttributes()`.
    pub fn get_attributes(&self) -> Result<Vec<(String, String)>> {
        let data = self.0.data(|response| {
            let data = response.to_array()?;
            Ok(GetQueueAttributesData {
                attributes: enum_map(
                    &array_field(&data, "Attributes"),
                    queue_attribute_name::exists,
                    queue_attribute_name::UNKNOWN_TO_SDK,
                ),
            })
        })?;
        Ok(data.attributes.clone())
    }
}

/// The fields of `GetQueueUrlResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetQueueUrlData {
    /// `QueueUrl`.
    pub queue_url: Option<String>,
}

/// `GetQueueUrlResult`.
#[derive(Debug)]
pub struct GetQueueUrlResult(LazyResult<GetQueueUrlData>);

result_type!(
    GetQueueUrlResult,
    GetQueueUrlData,
    "AsyncAws\\Sqs\\Result\\GetQueueUrlResult"
);

impl GetQueueUrlResult {
    /// `getQueueUrl()`.
    pub fn get_queue_url(&self) -> Result<Option<String>> {
        let data = self.0.data(|response| {
            Ok(GetQueueUrlData {
                queue_url: php::get_string(&response.to_array()?, "QueueUrl"),
            })
        })?;
        Ok(data.queue_url.clone())
    }
}

/// The fields of `ReceiveMessageResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReceiveMessageData {
    /// `Messages`.
    pub messages: Vec<Message>,
}

/// `ReceiveMessageResult`.
#[derive(Debug)]
pub struct ReceiveMessageResult(LazyResult<ReceiveMessageData>);

result_type!(
    ReceiveMessageResult,
    ReceiveMessageData,
    "AsyncAws\\Sqs\\Result\\ReceiveMessageResult"
);

/// The strings of a list, without its nulls.
fn string_list(json: &PhpArray) -> Vec<String> {
    json.values().filter_map(php::to_string).collect()
}

/// `base64_decode((string) $value)`.
fn decode(value: &str) -> Vec<u8> {
    base64::decode(value.as_bytes())
}

fn message_attribute_value(json: &PhpArray) -> MessageAttributeValue {
    MessageAttributeValue {
        string_value: php::get_string(json, "StringValue"),
        binary_value: php::get_string(json, "BinaryValue").map(|value| decode(&value)),
        string_list_values: php::get(json, "StringListValues")
            .and_then(php::as_array)
            .map(string_list),
        binary_list_values: php::get(json, "BinaryListValues")
            .and_then(php::as_array)
            .map(|values| {
                string_list(values)
                    .iter()
                    .map(|value| decode(value))
                    .collect()
            }),
        data_type: php::get_string(json, "DataType").unwrap_or_default(),
    }
}

fn message(json: &PhpArray) -> Message {
    Message {
        message_id: php::get_string(json, "MessageId"),
        receipt_handle: php::get_string(json, "ReceiptHandle"),
        md5_of_body: php::get_string(json, "MD5OfBody"),
        body: php::get_string(json, "Body"),
        attributes: php::get(json, "Attributes")
            .and_then(php::as_array)
            .map(|attributes| {
                enum_map(
                    attributes,
                    message_system_attribute_name::exists,
                    message_system_attribute_name::UNKNOWN_TO_SDK,
                )
            }),
        md5_of_message_attributes: php::get_string(json, "MD5OfMessageAttributes"),
        message_attributes: php::get(json, "MessageAttributes")
            .and_then(php::as_array)
            .map(|attributes| {
                attributes
                    .iter()
                    .map(|(name, value)| {
                        let value = php::as_array(value).cloned().unwrap_or_default();
                        (
                            String::from_utf8_lossy(&name.bytes()).into_owned(),
                            message_attribute_value(&value),
                        )
                    })
                    .collect()
            }),
    }
}

impl ReceiveMessageResult {
    /// `getMessages()`.
    pub fn get_messages(&self) -> Result<Vec<Message>> {
        let data = self.0.data(|response| {
            let data = response.to_array()?;
            Ok(ReceiveMessageData {
                messages: array_field(&data, "Messages")
                    .values()
                    .map(|item| message(&php::as_array(item).cloned().unwrap_or_default()))
                    .collect(),
            })
        })?;
        Ok(data.messages.clone())
    }
}

/// The fields of `SendMessageResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SendMessageData {
    /// `MD5OfMessageBody`.
    pub md5_of_message_body: Option<String>,
    /// `MD5OfMessageAttributes`.
    pub md5_of_message_attributes: Option<String>,
    /// `MD5OfMessageSystemAttributes`.
    pub md5_of_message_system_attributes: Option<String>,
    /// `MessageId`.
    pub message_id: Option<String>,
    /// `SequenceNumber`.
    pub sequence_number: Option<String>,
}

/// `SendMessageResult`.
#[derive(Debug)]
pub struct SendMessageResult(LazyResult<SendMessageData>);

result_type!(
    SendMessageResult,
    SendMessageData,
    "AsyncAws\\Sqs\\Result\\SendMessageResult"
);

impl SendMessageResult {
    fn data(&self) -> Result<&SendMessageData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(SendMessageData {
                md5_of_message_body: php::get_string(&data, "MD5OfMessageBody"),
                md5_of_message_attributes: php::get_string(&data, "MD5OfMessageAttributes"),
                md5_of_message_system_attributes: php::get_string(
                    &data,
                    "MD5OfMessageSystemAttributes",
                ),
                message_id: php::get_string(&data, "MessageId"),
                sequence_number: php::get_string(&data, "SequenceNumber"),
            })
        })
    }

    /// `getMd5OfMessageAttributes()`.
    pub fn get_md5_of_message_attributes(&self) -> Result<Option<String>> {
        Ok(self.data()?.md5_of_message_attributes.clone())
    }

    /// `getMd5OfMessageBody()`.
    pub fn get_md5_of_message_body(&self) -> Result<Option<String>> {
        Ok(self.data()?.md5_of_message_body.clone())
    }

    /// `getMd5OfMessageSystemAttributes()`.
    pub fn get_md5_of_message_system_attributes(&self) -> Result<Option<String>> {
        Ok(self.data()?.md5_of_message_system_attributes.clone())
    }

    /// `getMessageId()`.
    pub fn get_message_id(&self) -> Result<Option<String>> {
        Ok(self.data()?.message_id.clone())
    }

    /// `getSequenceNumber()`.
    pub fn get_sequence_number(&self) -> Result<Option<String>> {
        Ok(self.data()?.sequence_number.clone())
    }
}

/// `QueueExistsWaiter`'s state logic: the queue URL request, sent again
/// until the queue exists.
struct QueueExists {
    client: SqsClient,
    input: GetQueueUrlRequest,
}

impl WaiterDefinition for QueueExists {
    fn wait_timeout(&self) -> f64 {
        200.0
    }

    fn wait_delay(&self) -> f64 {
        5.0
    }

    fn extract_state(
        &self,
        response: &Response,
        exception: Option<&HttpException>,
    ) -> Result<WaiterState> {
        if response.get_status_code()? == 200 {
            return Ok(WaiterState::Success);
        }
        if exception.is_some_and(|exception| exception.get_aws_code() == Some("QueueDoesNotExist"))
        {
            return Ok(WaiterState::Pending);
        }
        Ok(if exception.is_none() {
            WaiterState::Pending
        } else {
            WaiterState::Failure
        })
    }

    fn refresh_state(&self) -> Result<Response> {
        self.client.get_queue_url_response(&self.input)
    }
}

/// `QueueExistsWaiter`.
pub struct QueueExistsWaiter(Waiter);

impl QueueExistsWaiter {
    /// `new QueueExistsWaiter($response, $client, $input)`.
    #[must_use]
    pub(crate) fn new(response: Response, client: SqsClient, input: GetQueueUrlRequest) -> Self {
        Self(Waiter::new(
            response,
            Box::new(QueueExists { client, input }),
        ))
    }
}

impl From<Waiter> for QueueExistsWaiter {
    fn from(waiter: Waiter) -> Self {
        Self(waiter)
    }
}

impl Deref for QueueExistsWaiter {
    type Target = Waiter;

    fn deref(&self) -> &Waiter {
        &self.0
    }
}
