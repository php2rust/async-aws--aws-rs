//! Upstream: async-aws/sqs tests/Unit/Input/SendMessageRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::enums::message_system_attribute_name_for_sends;
use php2rs_async_aws_sqs::input::SendMessageRequest;
use php2rs_async_aws_sqs::value_object::{MessageAttributeValue, MessageSystemAttributeValue};

#[test]
fn testRequest() {
    let input = SendMessageRequest {
        queue_url: Some("queueUrl".to_owned()),
        message_body: Some("This is a test message".to_owned()),
        delay_seconds: Some(45),
        message_attributes: Some(vec![(
            "my_attribute_name_1".to_owned(),
            MessageAttributeValue {
                string_value: Some("my_attribute_value_1".to_owned()),
                data_type: "String".to_owned(),
                ..MessageAttributeValue::default()
            },
        )]),
        message_system_attributes: Some(vec![(
            message_system_attribute_name_for_sends::AWSTRACE_HEADER.to_owned(),
            MessageSystemAttributeValue {
                string_list_values: Some(vec![
                    "my_attribute_value_2".to_owned(),
                    "my_attribute_value_3".to_owned(),
                ]),
                data_type: "String".to_owned(),
                ..MessageSystemAttributeValue::default()
            },
        )]),
        message_deduplication_id: Some("abcdef".to_owned()),
        message_group_id: Some("abcdef01".to_owned()),
        ..SendMessageRequest::default()
    };
    let expected = r#"
    POST / HTTP/1.0
    Content-Type: application/x-amz-json-1.0
    x-amz-target: AmazonSQS.SendMessage
    Accept: application/json

    {
        "QueueUrl": "queueUrl",
        "MessageBody": "This is a test message",
        "DelaySeconds": 45,
        "MessageAttributes": {
            "my_attribute_name_1": {
                "DataType": "String",
                "StringValue": "my_attribute_value_1"
            }
        },
        "MessageSystemAttributes": {
            "AWSTraceHeader": {
                "DataType": "String",
                "StringListValues": ["my_attribute_value_2", "my_attribute_value_3"]
            }
        },
        "MessageDeduplicationId": "abcdef",
        "MessageGroupId": "abcdef01"
    }"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
