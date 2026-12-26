//! Upstream: async-aws/sqs tests/Unit/SqsClientTest.php

use php2rs_async_aws_sqs::input::{
    AddPermissionRequest, CancelMessageMoveTaskRequest, ChangeMessageVisibilityBatchRequest,
    ChangeMessageVisibilityRequest, CreateQueueRequest, DeleteMessageBatchRequest,
    DeleteMessageRequest, DeleteQueueRequest, GetQueueAttributesRequest, GetQueueUrlRequest,
    ListDeadLetterSourceQueuesRequest, ListMessageMoveTasksRequest, ListQueuesRequest,
    PurgeQueueRequest, ReceiveMessageRequest, SendMessageBatchRequest, SendMessageRequest,
    StartMessageMoveTaskRequest,
};
use php2rs_async_aws_sqs::value_object::{
    ChangeMessageVisibilityBatchRequestEntry, DeleteMessageBatchRequestEntry,
    SendMessageBatchRequestEntry,
};

use crate::support::client;

fn change_me() -> String {
    "change me".to_owned()
}

#[test]
fn testChangeMessageVisibility() {
    let input = ChangeMessageVisibilityRequest {
        queue_url: Some(change_me()),
        receipt_handle: Some(change_me()),
        visibility_timeout: Some(1337),
        ..ChangeMessageVisibilityRequest::default()
    };
    let result = client().change_message_visibility(&input).unwrap();
    assert!(!result.info().unwrap().resolved);
}

#[test]
fn testCreateQueue() {
    let input = CreateQueueRequest {
        queue_name: Some(change_me()),
        ..CreateQueueRequest::default()
    };
    let result = client().create_queue(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testDeleteMessage() {
    let input = DeleteMessageRequest {
        queue_url: Some(change_me()),
        receipt_handle: Some(change_me()),
        ..DeleteMessageRequest::default()
    };
    let result = client().delete_message(&input).unwrap();
    assert!(!result.info().unwrap().resolved);
}

#[test]
fn testGetQueueAttributes() {
    let input = GetQueueAttributesRequest {
        queue_url: Some(change_me()),
        ..GetQueueAttributesRequest::default()
    };
    let result = client().get_queue_attributes(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testGetQueueUrl() {
    let input = GetQueueUrlRequest {
        queue_name: Some(change_me()),
        ..GetQueueUrlRequest::default()
    };
    let result = client().get_queue_url(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testPurgeQueue() {
    let input = PurgeQueueRequest {
        queue_url: Some(change_me()),
        ..PurgeQueueRequest::default()
    };
    let result = client().purge_queue(&input).unwrap();
    assert!(!result.info().unwrap().resolved);
}

#[test]
fn testReceiveMessage() {
    let input = ReceiveMessageRequest {
        queue_url: Some(change_me()),
        ..ReceiveMessageRequest::default()
    };
    let result = client().receive_message(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testSendMessage() {
    let input = SendMessageRequest {
        queue_url: Some(change_me()),
        message_body: Some(change_me()),
        ..SendMessageRequest::default()
    };
    let result = client().send_message(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testAddPermission() {
    let input = AddPermissionRequest {
        queue_url: Some("change me".to_owned()),
        label: Some("change me".to_owned()),
        aws_account_ids: Some(vec!["change me".to_owned()]),
        actions: Some(vec!["change me".to_owned()]),
        ..AddPermissionRequest::default()
    };
    let result = client().add_permission(&input).unwrap();
    assert!(!result.info().unwrap().resolved);
}

#[test]
fn testCancelMessageMoveTask() {
    let input = CancelMessageMoveTaskRequest {
        task_handle: Some("eyJ0YXNrSWQiOiJkYz".to_owned()),
        ..CancelMessageMoveTaskRequest::default()
    };
    let result = client().cancel_message_move_task(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testChangeMessageVisibilityBatch() {
    let input = ChangeMessageVisibilityBatchRequest {
        queue_url: Some("change me".to_owned()),
        entries: Some(vec![ChangeMessageVisibilityBatchRequestEntry {
            id: "change me".to_owned(),
            receipt_handle: "change me".to_owned(),
            ..ChangeMessageVisibilityBatchRequestEntry::default()
        }]),
        ..ChangeMessageVisibilityBatchRequest::default()
    };
    let result = client().change_message_visibility_batch(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testDeleteMessageBatch() {
    let input = DeleteMessageBatchRequest {
        queue_url: Some("change me".to_owned()),
        entries: Some(vec![DeleteMessageBatchRequestEntry {
            id: "change me".to_owned(),
            receipt_handle: "change me".to_owned(),
        }]),
        ..DeleteMessageBatchRequest::default()
    };
    let result = client().delete_message_batch(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testDeleteQueue() {
    let input = DeleteQueueRequest {
        queue_url: Some("change me".to_owned()),
        ..DeleteQueueRequest::default()
    };
    let result = client().delete_queue(&input).unwrap();
    assert!(!result.info().unwrap().resolved);
}

#[test]
fn testListDeadLetterSourceQueues() {
    let input = ListDeadLetterSourceQueuesRequest {
        queue_url: Some("https://sqs.us-east-1.amazonaws.com/177715257436/MyQueue".to_owned()),
        ..ListDeadLetterSourceQueuesRequest::default()
    };
    let result = client().list_dead_letter_source_queues(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testListMessageMoveTasks() {
    let input = ListMessageMoveTasksRequest {
        source_arn: Some("arn:aws:sqs:us-east-1:555555555555:MyDeadLetterQueue".to_owned()),
        ..ListMessageMoveTasksRequest::default()
    };
    let result = client().list_message_move_tasks(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testListQueues() {
    let input = ListQueuesRequest::default();
    let result = client().list_queues(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testSendMessageBatch() {
    let input = SendMessageBatchRequest {
        queue_url: Some("change me".to_owned()),
        entries: Some(vec![SendMessageBatchRequestEntry {
            id: "change me".to_owned(),
            message_body: "change me".to_owned(),
            ..SendMessageBatchRequestEntry::default()
        }]),
        ..SendMessageBatchRequest::default()
    };
    let result = client().send_message_batch(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testStartMessageMoveTask() {
    let input = StartMessageMoveTaskRequest {
        source_arn: Some("arn:aws:sqs:us-east-1:555555555555:MyDeadLetterQueue".to_owned()),
        ..StartMessageMoveTaskRequest::default()
    };
    let result = client().start_message_move_task(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}
