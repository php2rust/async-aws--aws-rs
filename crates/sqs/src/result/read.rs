//! The value objects of the results, read from a response: what the
//! `populateResult*()` methods that every result class repeats do.
//!
//! Upstream: none

use php2rs_async_aws_core::json;
use php2rs_compatibility_tools::value::PhpArray;

use crate::value_object::{
    BatchResultErrorEntry, ChangeMessageVisibilityBatchResultEntry, DeleteMessageBatchResultEntry,
    ListMessageMoveTasksResultEntry, SendMessageBatchResultEntry,
};

/// `populateResultBatchResultErrorEntry()`.
pub(super) fn batch_result_error_entry(json: &PhpArray) -> BatchResultErrorEntry {
    BatchResultErrorEntry {
        id: json::string(json, "Id").unwrap_or_default(),
        sender_fault: json::boolean(json, "SenderFault").unwrap_or_default(),
        code: json::string(json, "Code").unwrap_or_default(),
        message: json::string(json, "Message"),
    }
}

/// `populateResultChangeMessageVisibilityBatchResultEntry()`.
pub(super) fn change_message_visibility_batch_result_entry(
    json: &PhpArray,
) -> ChangeMessageVisibilityBatchResultEntry {
    ChangeMessageVisibilityBatchResultEntry {
        id: json::string(json, "Id").unwrap_or_default(),
    }
}

/// `populateResultDeleteMessageBatchResultEntry()`.
pub(super) fn delete_message_batch_result_entry(json: &PhpArray) -> DeleteMessageBatchResultEntry {
    DeleteMessageBatchResultEntry {
        id: json::string(json, "Id").unwrap_or_default(),
    }
}

/// `populateResultListMessageMoveTasksResultEntry()`.
pub(super) fn list_message_move_tasks_result_entry(
    json: &PhpArray,
) -> ListMessageMoveTasksResultEntry {
    ListMessageMoveTasksResultEntry {
        task_handle: json::string(json, "TaskHandle"),
        status: json::string(json, "Status"),
        source_arn: json::string(json, "SourceArn"),
        destination_arn: json::string(json, "DestinationArn"),
        max_number_of_messages_per_second: json::int(json, "MaxNumberOfMessagesPerSecond"),
        approximate_number_of_messages_moved: json::int(json, "ApproximateNumberOfMessagesMoved"),
        approximate_number_of_messages_to_move: json::int(
            json,
            "ApproximateNumberOfMessagesToMove",
        ),
        failure_reason: json::string(json, "FailureReason"),
        started_timestamp: json::int(json, "StartedTimestamp"),
    }
}

/// `populateResultSendMessageBatchResultEntry()`.
pub(super) fn send_message_batch_result_entry(json: &PhpArray) -> SendMessageBatchResultEntry {
    SendMessageBatchResultEntry {
        id: json::string(json, "Id").unwrap_or_default(),
        message_id: json::string(json, "MessageId").unwrap_or_default(),
        md5_of_message_body: json::string(json, "MD5OfMessageBody").unwrap_or_default(),
        md5_of_message_attributes: json::string(json, "MD5OfMessageAttributes"),
        md5_of_message_system_attributes: json::string(json, "MD5OfMessageSystemAttributes"),
        sequence_number: json::string(json, "SequenceNumber"),
    }
}
