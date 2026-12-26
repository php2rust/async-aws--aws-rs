//! Upstream: async-aws/sns tests/Integration/SnsClientTest.php

use std::env;

use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::Credentials;
use php2rs_async_aws_sns::SnsClient;
use php2rs_async_aws_sns::input::{
    CreateTopicInput, DeleteTopicInput, ListSubscriptionsByTopicInput, ListTopicsInput,
    PublishBatchInput, PublishInput, SubscribeInput, UnsubscribeInput,
};
use php2rs_async_aws_sns::value_object::{PublishBatchRequestEntry, Subscription, Tag, Topic};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `getClient()`, or `None` without a server.
fn client() -> Option<SnsClient> {
    let Ok(endpoint) = env::var("ASYNC_AWS_TEST_ENDPOINT") else {
        eprintln!("skipped: ASYNC_AWS_TEST_ENDPOINT is not set");
        return None;
    };
    let mut configuration = PhpArray::new();
    configuration.insert(Key::from("endpoint"), Value::from(endpoint.as_str()));
    let client = SnsClient::new(
        Configuration::create(&configuration).unwrap(),
        Some(Box::new(Credentials::new(
            "aws_id",
            "aws_secret",
            None,
            None,
        ))),
        None,
        None,
    );
    Some(client.unwrap())
}

/// The topic of `setUp()`; `tearDown()` deletes it. Each test has its
/// own, because they run at the same time.
struct Fixture {
    client: SnsClient,
    arn: String,
}

impl Fixture {
    fn create(name: &str) -> Option<Self> {
        let client = client()?;
        let input = CreateTopicInput {
            name: Some(name.to_owned()),
            ..CreateTopicInput::default()
        };
        let created = client.create_topic(&input).unwrap();
        let arn = created.get_topic_arn().unwrap().unwrap();
        Some(Self { client, arn })
    }

    /// Subscribes a URL: the ARN of the subscription.
    fn subscribe(&self) -> String {
        let input = SubscribeInput {
            topic_arn: Some(self.arn.clone()),
            protocol: Some("http".to_owned()),
            endpoint: Some("http://async-aws.com".to_owned()),
            return_subscription_arn: Some(true),
            ..SubscribeInput::default()
        };
        let result = self.client.subscribe(&input).unwrap();
        result.get_subscription_arn().unwrap().unwrap()
    }

    fn subscriptions(&self) -> Vec<Subscription> {
        let input = ListSubscriptionsByTopicInput {
            topic_arn: Some(self.arn.clone()),
            ..ListSubscriptionsByTopicInput::default()
        };
        let result = self.client.list_subscriptions_by_topic(&input).unwrap();
        result.get_iterator().collect::<Result<_, _>>().unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let input = DeleteTopicInput {
            topic_arn: Some(self.arn.clone()),
            ..DeleteTopicInput::default()
        };
        if let Ok(result) = self.client.delete_topic(&input) {
            let _deleted = result.resolve(None);
        }
    }
}

#[test]
fn testCreateTopic() {
    let Some(client) = client() else {
        return;
    };
    let input = CreateTopicInput {
        name: Some("my-topic".to_owned()),
        attributes: Some(vec![("attribute1".to_owned(), "value 1".to_owned())]),
        tags: Some(vec![Tag {
            key: "group".to_owned(),
            value: "demo".to_owned(),
        }]),
        ..CreateTopicInput::default()
    };
    let result = client.create_topic(&input).unwrap();
    assert_eq!(
        result.get_topic_arn().unwrap().as_deref(),
        Some("arn:aws:sns:us-east-1:000000000000:my-topic")
    );
}

#[test]
fn testDeleteTopic() {
    let Some(fixture) = Fixture::create("delete-topic") else {
        return;
    };
    let input = DeleteTopicInput {
        topic_arn: Some(fixture.arn.clone()),
        ..DeleteTopicInput::default()
    };
    let result = fixture.client.delete_topic(&input).unwrap();
    result.resolve(None).unwrap();
}

#[test]
fn testListSubscriptionsByTopic() {
    let Some(fixture) = Fixture::create("list-subscriptions") else {
        return;
    };
    fixture.subscribe();
    let subscriptions = fixture.subscriptions();
    assert_eq!(subscriptions.len(), 1);
    assert_eq!(
        subscriptions[0].get_endpoint(),
        Some("http://async-aws.com")
    );
}

#[test]
fn testListTopics() {
    let Some(fixture) = Fixture::create("list-topics") else {
        return;
    };
    let result = fixture
        .client
        .list_topics(&ListTopicsInput::default())
        .unwrap();
    result.base().resolve(None).unwrap();
    assert_eq!(result.get_next_token().unwrap(), None);
    let topics: Vec<Topic> = result.get_topics(false).collect::<Result<_, _>>().unwrap();
    assert!(topics.contains(&Topic {
        topic_arn: Some("arn:aws:sns:us-east-1:000000000000:list-topics".to_owned()),
    }));
}

#[test]
fn testPublish() {
    let Some(fixture) = Fixture::create("publish") else {
        return;
    };
    let input = PublishInput {
        topic_arn: Some(fixture.arn.clone()),
        message: Some("Hello world".to_owned()),
        subject: Some("Read this".to_owned()),
        ..PublishInput::default()
    };
    let result = fixture.client.publish(&input).unwrap();
    assert_ne!(result.get_message_id().unwrap().unwrap(), "");
}

/// Upstream does not run this test ("not yet implemented" in its
/// server); the version of the server that the port uses has the action.
#[test]
fn testPublishBatch() {
    let Some(fixture) = Fixture::create("publish-batch") else {
        return;
    };
    let input = PublishBatchInput {
        topic_arn: Some(fixture.arn.clone()),
        publish_batch_request_entries: Some(vec![PublishBatchRequestEntry {
            id: "qwertyuiop".to_owned(),
            message: "Hello world".to_owned(),
            subject: Some("Read this".to_owned()),
            ..PublishBatchRequestEntry::default()
        }]),
        ..PublishBatchInput::default()
    };
    let result = fixture.client.publish_batch(&input).unwrap();
    assert_eq!(
        result.get_failed().unwrap(),
        [] as [php2rs_async_aws_sns::value_object::BatchResultErrorEntry; 0]
    );
    let successful = result.get_successful().unwrap();
    assert_eq!(successful.len(), 1);
    assert_ne!(successful[0].get_message_id().unwrap(), "");
}

#[test]
fn testSubscribe() {
    let Some(fixture) = Fixture::create("subscribe") else {
        return;
    };
    let arn = fixture.subscribe();
    assert!(arn.contains("arn:aws:sns:us-east-1:000000000000:subscribe:"));
    assert_eq!(fixture.subscriptions().len(), 1);
}

#[test]
fn testUnsubscribe() {
    let Some(fixture) = Fixture::create("unsubscribe") else {
        return;
    };
    let arn = fixture.subscribe();
    assert_eq!(fixture.subscriptions().len(), 1);

    let input = UnsubscribeInput {
        subscription_arn: Some(arn),
        ..UnsubscribeInput::default()
    };
    let result = fixture.client.unsubscribe(&input).unwrap();
    result.resolve(None).unwrap();
    assert_eq!(fixture.subscriptions().len(), 0);
}
