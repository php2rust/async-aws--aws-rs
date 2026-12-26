//! Upstream: async-aws/sqs tests/Unit/Input/SendMessageBatchRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::input::SendMessageBatchRequest;
use php2rs_async_aws_sqs::value_object::{MessageAttributeValue, SendMessageBatchRequestEntry};

#[test]
fn testRequest() {
    let input = SendMessageBatchRequest {
        queue_url: Some("queueUrl".to_owned()),
        entries: Some(vec![SendMessageBatchRequestEntry {
            id: "qwertyuiop".to_owned(),
            message_body: "This is a test message".to_owned(),
            delay_seconds: Some(45),
            message_attributes: Some(vec![(
                "my_attribute_name_1".to_owned(),
                MessageAttributeValue {
                    string_value: Some("my_attribute_value_1".to_owned()),
                    data_type: "String".to_owned(),
                    ..MessageAttributeValue::default()
                },
            )]),
            message_deduplication_id: Some("abcdef".to_owned()),
            message_group_id: Some("abcdef01".to_owned()),
            ..SendMessageBatchRequestEntry::default()
        }]),
        ..SendMessageBatchRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.0
            x-amz-target: AmazonSQS.SendMessageBatch
            Accept: application/json

            {
                "QueueUrl": "queueUrl",
                "Entries": [
                    {
                        "Id": "qwertyuiop",
                        "MessageBody": "This is a test message",
                        "DelaySeconds": 45,
                        "MessageAttributes": {
                            "my_attribute_name_1": {
                                "DataType": "String",
                                "StringValue": "my_attribute_value_1"
                            }
                        },
                        "MessageDeduplicationId": "abcdef",
                        "MessageGroupId": "abcdef01"
                    }
                ]
            }"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
