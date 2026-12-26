//! Upstream: async-aws/sqs tests/Integration/SqsClientTest.php

use std::env;

use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::Credentials;
use php2rs_async_aws_sqs::SqsClient;
use php2rs_async_aws_sqs::enums::queue_attribute_name;
use php2rs_async_aws_sqs::input::{
    ChangeMessageVisibilityBatchRequest, ChangeMessageVisibilityRequest, CreateQueueRequest,
    DeleteMessageBatchRequest, DeleteMessageRequest, DeleteQueueRequest, GetQueueAttributesRequest,
    GetQueueUrlRequest, ListQueuesRequest, PurgeQueueRequest, ReceiveMessageRequest,
    SendMessageBatchRequest, SendMessageRequest,
};
use php2rs_async_aws_sqs::value_object::{
    ChangeMessageVisibilityBatchRequestEntry, DeleteMessageBatchRequestEntry,
    MessageAttributeValue, SendMessageBatchRequestEntry,
};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `getClient()`, or `None` without a server.
fn client() -> Option<SqsClient> {
    let Ok(endpoint) = env::var("ASYNC_AWS_TEST_ENDPOINT") else {
        eprintln!("skipped: ASYNC_AWS_TEST_ENDPOINT is not set");
        return None;
    };
    let mut configuration = PhpArray::new();
    configuration.insert(Key::from("endpoint"), Value::from(endpoint.as_str()));
    let client = SqsClient::new(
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

/// A queue. The upstream tests share the queue `foo`; here each test has
/// its own, because they run at the same time.
struct Queue {
    client: SqsClient,
    url: String,
}

fn url_request(name: &str) -> GetQueueUrlRequest {
    GetQueueUrlRequest {
        queue_name: Some(name.to_owned()),
        ..GetQueueUrlRequest::default()
    }
}

impl Queue {
    /// `createQueue()`, `getQueueUrl()` and `purgeQueue()`.
    fn create(name: &str) -> Option<Self> {
        let client = client()?;
        let input = CreateQueueRequest {
            queue_name: Some(name.to_owned()),
            ..CreateQueueRequest::default()
        };
        let created = client.create_queue(&input).unwrap();
        created.base().resolve(None).unwrap();
        assert_eq!(created.base().info().unwrap().status, 200);
        let url = client
            .get_queue_url(&url_request(name))
            .unwrap()
            .get_queue_url()
            .unwrap()
            .unwrap();
        let queue = Self { client, url };
        queue.purge();
        Some(queue)
    }

    fn purge(&self) {
        let input = PurgeQueueRequest {
            queue_url: Some(self.url.clone()),
            ..PurgeQueueRequest::default()
        };
        let result = self.client.purge_queue(&input).unwrap();
        result.resolve(None).unwrap();
    }

    fn send(&self, attributes: Option<Vec<(String, MessageAttributeValue)>>) {
        let input = SendMessageRequest {
            queue_url: Some(self.url.clone()),
            message_body: Some("foo".to_owned()),
            message_attributes: attributes,
            ..SendMessageRequest::default()
        };
        let result = self.client.send_message(&input).unwrap();
        result.base().resolve(None).unwrap();
    }

    fn attributes(&self) -> Vec<(String, String)> {
        let input = GetQueueAttributesRequest {
            queue_url: Some(self.url.clone()),
            attribute_names: Some(vec![queue_attribute_name::ALL.to_owned()]),
            ..GetQueueAttributesRequest::default()
        };
        let result = self.client.get_queue_attributes(&input).unwrap();
        result.get_attributes().unwrap()
    }

    /// Checks `ApproximateNumberOfMessages` and
    /// `ApproximateNumberOfMessagesNotVisible`.
    fn assert_messages(&self, visible: &str, not_visible: &str) {
        let attributes = self.attributes();
        let value = |wanted: &str| {
            let entry = attributes.iter().find(|(name, _)| name == wanted);
            entry.unwrap().1.clone()
        };
        assert_eq!(value("ApproximateNumberOfMessages"), visible);
        assert_eq!(value("ApproximateNumberOfMessagesNotVisible"), not_visible);
    }

    /// Sends a message and receives it: its receipt handle.
    fn receipt_handle(&self) -> String {
        self.send(None);
        self.assert_messages("1", "0");
        let input = ReceiveMessageRequest {
            queue_url: Some(self.url.clone()),
            max_number_of_messages: Some(1),
            wait_time_seconds: Some(2),
            ..ReceiveMessageRequest::default()
        };
        let result = self.client.receive_message(&input).unwrap();
        let messages = result.get_messages().unwrap();
        assert_eq!(messages.len(), 1);
        self.assert_messages("0", "1");
        messages[0].get_receipt_handle().unwrap().to_owned()
    }

    fn urls(&self, prefix: Option<&str>) -> Vec<String> {
        let input = ListQueuesRequest {
            queue_name_prefix: prefix.map(str::to_owned),
            ..ListQueuesRequest::default()
        };
        let result = self.client.list_queues(&input).unwrap();
        result.get_iterator().collect::<Result<_, _>>().unwrap()
    }
}

#[test]
fn testChangeMessageVisibility() {
    let Some(queue) = Queue::create("visibility") else {
        return;
    };
    let input = ChangeMessageVisibilityRequest {
        queue_url: Some(queue.url.clone()),
        receipt_handle: Some(queue.receipt_handle()),
        visibility_timeout: Some(0),
        ..ChangeMessageVisibilityRequest::default()
    };
    let result = queue.client.change_message_visibility(&input).unwrap();
    result.resolve(None).unwrap();
    queue.assert_messages("1", "0");
}

#[test]
fn testChangeMessageVisibilityBatch() {
    let Some(queue) = Queue::create("visibility-batch") else {
        return;
    };
    let input = ChangeMessageVisibilityBatchRequest {
        queue_url: Some(queue.url.clone()),
        entries: Some(vec![ChangeMessageVisibilityBatchRequestEntry {
            id: "qwertyio".to_owned(),
            receipt_handle: queue.receipt_handle(),
            visibility_timeout: Some(0),
        }]),
        ..ChangeMessageVisibilityBatchRequest::default()
    };
    let result = queue.client.change_message_visibility_batch(&input);
    result.unwrap().base().resolve(None).unwrap();
    queue.assert_messages("1", "0");
}

#[test]
fn testCreateQueue() {
    let Some(client) = client() else {
        return;
    };
    // Upstream sets ApproximateNumberOfMessagesDelayed, which a real
    // server refuses: it is read-only.
    let input = CreateQueueRequest {
        queue_name: Some("baz".to_owned()),
        attributes: Some(vec![(
            queue_attribute_name::DELAY_SECONDS.to_owned(),
            "10".to_owned(),
        )]),
        ..CreateQueueRequest::default()
    };
    let result = client.create_queue(&input).unwrap();
    let url = result.get_queue_url().unwrap().unwrap();
    assert!(url.contains("http"));
    assert!(url.contains("baz"));
}

#[test]
fn testDeleteMessage() {
    let Some(queue) = Queue::create("delete-message") else {
        return;
    };
    let input = DeleteMessageRequest {
        queue_url: Some(queue.url.clone()),
        receipt_handle: Some(queue.receipt_handle()),
        ..DeleteMessageRequest::default()
    };
    let result = queue.client.delete_message(&input).unwrap();
    result.resolve(None).unwrap();
    queue.assert_messages("0", "0");
}

#[test]
fn testDeleteMessageBatch() {
    let Some(queue) = Queue::create("delete-message-batch") else {
        return;
    };
    let input = DeleteMessageBatchRequest {
        queue_url: Some(queue.url.clone()),
        entries: Some(vec![DeleteMessageBatchRequestEntry {
            id: "qwertyop".to_owned(),
            receipt_handle: queue.receipt_handle(),
        }]),
        ..DeleteMessageBatchRequest::default()
    };
    let result = queue.client.delete_message_batch(&input).unwrap();
    result.base().resolve(None).unwrap();
    queue.assert_messages("0", "0");
}

#[test]
fn testDeleteQueue() {
    let Some(queue) = Queue::create("delete-queue") else {
        return;
    };
    assert!(queue.urls(None).contains(&queue.url));

    let input = DeleteQueueRequest {
        queue_url: Some(queue.url.clone()),
        ..DeleteQueueRequest::default()
    };
    let result = queue.client.delete_queue(&input).unwrap();
    result.resolve(None).unwrap();

    assert!(!queue.urls(None).contains(&queue.url));
}

#[test]
fn testGetQueueAttributes() {
    let Some(queue) = Queue::create("attributes") else {
        return;
    };
    let attributes = queue.attributes();
    let has = |wanted: &str| attributes.iter().any(|(name, _)| name == wanted);
    assert!(has("ApproximateNumberOfMessages"));
    assert!(has("ApproximateNumberOfMessagesNotVisible"));
}

#[test]
fn testGetQueueUrl() {
    let Some(queue) = Queue::create("queue-url") else {
        return;
    };
    assert!(queue.url.contains("http"));
    assert!(queue.url.contains("queue-url"));
}

#[test]
fn testListQueues() {
    let Some(foo) = Queue::create("list-foo") else {
        return;
    };
    let bar = Queue::create("list-bar").unwrap();

    let urls = foo.urls(None);
    assert!(urls.contains(&foo.url));
    assert!(urls.contains(&bar.url));

    let urls = foo.urls(Some("list-fo"));
    assert!(urls.contains(&foo.url));
    assert!(!urls.contains(&bar.url));
}

#[test]
fn testPurgeQueue() {
    let Some(queue) = Queue::create("purge") else {
        return;
    };
    queue.send(None);
    queue.assert_messages("1", "0");
    queue.purge();
    queue.assert_messages("0", "0");
}

#[test]
fn testQueueExists() {
    let Some(queue) = Queue::create("exists") else {
        return;
    };
    let waiter = queue.client.queue_exists(&url_request("exists")).unwrap();
    assert!(waiter.wait(None, None).unwrap());
    assert!(waiter.is_success().unwrap());

    let input = url_request("does-not-exists");
    let waiter = queue.client.queue_exists(&input).unwrap();
    assert!(!waiter.is_success().unwrap());
}

#[test]
fn testReceiveMessage() {
    let Some(queue) = Queue::create("receive") else {
        return;
    };
    queue.send(Some(vec![(
        "foo".to_owned(),
        MessageAttributeValue {
            data_type: "String".to_owned(),
            string_value: Some("bar".to_owned()),
            ..MessageAttributeValue::default()
        },
    )]));
    queue.assert_messages("1", "0");

    let input = ReceiveMessageRequest {
        queue_url: Some(queue.url.clone()),
        max_number_of_messages: Some(1),
        wait_time_seconds: Some(1),
        message_attribute_names: Some(vec!["All".to_owned()]),
        ..ReceiveMessageRequest::default()
    };
    let result = queue.client.receive_message(&input).unwrap();
    let messages = result.get_messages().unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].get_body(), Some("foo"));
    let attributes = messages[0].message_attributes.as_ref().unwrap();
    assert_eq!(attributes.len(), 1);
    assert_eq!(attributes[0].0, "foo");
    assert_eq!(attributes[0].1.string_value.as_deref(), Some("bar"));
}

#[test]
fn testSendMessage() {
    let Some(queue) = Queue::create("send-message") else {
        return;
    };
    let input = SendMessageRequest {
        queue_url: Some(queue.url.clone()),
        message_body: Some("foobar".to_owned()),
        ..SendMessageRequest::default()
    };
    let result = queue.client.send_message(&input).unwrap();
    assert!(result.get_message_id().unwrap().is_some());
}

#[test]
fn testSendMessageBatch() {
    let Some(queue) = Queue::create("send-message-batch") else {
        return;
    };
    let input = SendMessageBatchRequest {
        queue_url: Some(queue.url.clone()),
        entries: Some(vec![SendMessageBatchRequestEntry {
            id: "qwertyui".to_owned(),
            message_body: "foobar".to_owned(),
            ..SendMessageBatchRequestEntry::default()
        }]),
        ..SendMessageBatchRequest::default()
    };
    let result = queue.client.send_message_batch(&input).unwrap();
    assert_eq!(
        result.get_failed().unwrap(),
        [] as [php2rs_async_aws_sqs::value_object::BatchResultErrorEntry; 0]
    );
    let successful = result.get_successful().unwrap();
    assert_eq!(successful.len(), 1);
    assert_ne!(successful[0].get_message_id(), "");
}
