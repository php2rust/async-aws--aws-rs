//! Upstream: async-aws/sqs tests/Unit/Input/ReceiveMessageRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::enums::message_system_attribute_name;
use php2rs_async_aws_sqs::input::ReceiveMessageRequest;

#[test]
fn testRequest() {
    let input = ReceiveMessageRequest {
        queue_url: Some("queueUrl".to_owned()),
        message_system_attribute_names: Some(vec![
            message_system_attribute_name::MESSAGE_GROUP_ID.to_owned(),
            message_system_attribute_name::MESSAGE_DEDUPLICATION_ID.to_owned(),
        ]),
        message_attribute_names: Some(vec!["Attribute1".to_owned()]),
        max_number_of_messages: Some(5),
        visibility_timeout: Some(15),
        wait_time_seconds: Some(20),
        receive_request_attempt_id: Some("abcdef".to_owned()),
        ..ReceiveMessageRequest::default()
    };
    let expected = r#"
    POST / HTTP/1.0
    Content-Type: application/x-amz-json-1.0
    x-amz-target: AmazonSQS.ReceiveMessage
    Accept: application/json

    {
        "QueueUrl": "queueUrl",
        "MessageSystemAttributeNames": ["MessageGroupId", "MessageDeduplicationId"],
        "MessageAttributeNames": ["Attribute1"],
        "MaxNumberOfMessages": 5,
        "VisibilityTimeout": 15,
        "WaitTimeSeconds": 20,
        "ReceiveRequestAttemptId": "abcdef"
    }"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
