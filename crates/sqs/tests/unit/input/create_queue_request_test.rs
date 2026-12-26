//! Upstream: async-aws/sqs tests/Unit/Input/CreateQueueRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::input::CreateQueueRequest;

#[test]
fn testRequest() {
    let input = CreateQueueRequest {
        queue_name: Some("MyQueue".to_owned()),
        attributes: Some(vec![("DelaySeconds".to_owned(), "45".to_owned())]),
        tags: Some(vec![("team".to_owned(), "Engineering".to_owned())]),
        ..CreateQueueRequest::default()
    };
    let expected = r#"
    POST / HTTP/1.0
    Content-Type: application/x-amz-json-1.0
    x-amz-target: AmazonSQS.CreateQueue
    Accept: application/json

    {
        "QueueName":"MyQueue",
        "Attributes": {
            "DelaySeconds": "45"
        },
        "tags": {
            "team": "Engineering"
        }
    }"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
