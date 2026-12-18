//! Upstream: async-aws/sqs tests/Unit/SqsClientTest.php

use async_aws_sqs::input::{
    ChangeMessageVisibilityRequest, CreateQueueRequest, DeleteMessageRequest,
    GetQueueAttributesRequest, GetQueueUrlRequest, PurgeQueueRequest, ReceiveMessageRequest,
    SendMessageRequest,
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
