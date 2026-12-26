//! Upstream: async-aws/sns tests/Unit/SnsClientTest.php

use php2rs_async_aws_sns::input::{
    CreatePlatformEndpointInput, CreateTopicInput, DeleteEndpointInput, DeleteTopicInput,
    ListSubscriptionsByTopicInput, ListTopicsInput, PublishBatchInput, PublishInput,
    SubscribeInput, UnsubscribeInput,
};
use php2rs_async_aws_sns::value_object::PublishBatchRequestEntry;

use crate::support::client;

#[test]
fn testPublish() {
    let input = PublishInput {
        message: Some("change me".to_owned()),
        ..PublishInput::default()
    };
    let result = client().publish(&input).unwrap();

    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testCreatePlatformEndpoint() {
    let input = CreatePlatformEndpointInput {
        platform_application_arn: Some("change me".to_owned()),
        token: Some("change me".to_owned()),
        ..CreatePlatformEndpointInput::default()
    };
    let result = client().create_platform_endpoint(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testCreateTopic() {
    let input = CreateTopicInput {
        name: Some("change me".to_owned()),
        ..CreateTopicInput::default()
    };
    let result = client().create_topic(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testDeleteEndpoint() {
    let input = DeleteEndpointInput {
        endpoint_arn: Some("change me".to_owned()),
        ..DeleteEndpointInput::default()
    };
    let result = client().delete_endpoint(&input).unwrap();
    assert!(!result.info().unwrap().resolved);
}

#[test]
fn testDeleteTopic() {
    let input = DeleteTopicInput {
        topic_arn: Some("change me".to_owned()),
        ..DeleteTopicInput::default()
    };
    let result = client().delete_topic(&input).unwrap();
    assert!(!result.info().unwrap().resolved);
}

#[test]
fn testListSubscriptionsByTopic() {
    let input = ListSubscriptionsByTopicInput {
        topic_arn: Some("change me".to_owned()),
        ..ListSubscriptionsByTopicInput::default()
    };
    let result = client().list_subscriptions_by_topic(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testListTopics() {
    let input = ListTopicsInput::default();
    let result = client().list_topics(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testPublishBatch() {
    let input = PublishBatchInput {
        topic_arn: Some("change me".to_owned()),
        publish_batch_request_entries: Some(vec![PublishBatchRequestEntry {
            id: "change me".to_owned(),
            message: "change me".to_owned(),
            ..PublishBatchRequestEntry::default()
        }]),
        ..PublishBatchInput::default()
    };
    let result = client().publish_batch(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testSubscribe() {
    let input = SubscribeInput {
        topic_arn: Some("change me".to_owned()),
        protocol: Some("change me".to_owned()),
        ..SubscribeInput::default()
    };
    let result = client().subscribe(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testUnsubscribe() {
    let input = UnsubscribeInput {
        subscription_arn: Some("change me".to_owned()),
        ..UnsubscribeInput::default()
    };
    let result = client().unsubscribe(&input).unwrap();
    assert!(!result.info().unwrap().resolved);
}
