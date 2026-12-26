//! Upstream: async-aws/sqs tests/Unit/Input/StartMessageMoveTaskRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::input::StartMessageMoveTaskRequest;

#[test]
fn testRequest() {
    let input = StartMessageMoveTaskRequest {
        source_arn: Some("arn:aws:sqs:us-east-1:555555555555:MyDeadLetterQueue".to_owned()),
        destination_arn: Some("arn:aws:sqs:us-east-1:555555555555:MyQueue".to_owned()),
        max_number_of_messages_per_second: Some(5),
        ..StartMessageMoveTaskRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            X-Amz-Target: AmazonSQS.StartMessageMoveTask
            Content-Type: application/x-amz-json-1.0
            accept: application/json

            {
                "SourceArn": "arn:aws:sqs:us-east-1:555555555555:MyDeadLetterQueue",
                "DestinationArn": "arn:aws:sqs:us-east-1:555555555555:MyQueue",
                "MaxNumberOfMessagesPerSecond": 5
            }
        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
