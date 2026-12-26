//! Upstream: async-aws/sqs tests/Unit/Input/ChangeMessageVisibilityRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::input::ChangeMessageVisibilityRequest;

#[test]
fn testRequest() {
    let input = ChangeMessageVisibilityRequest {
        queue_url: Some("queueUrl".to_owned()),
        receipt_handle: Some("MbZj6wDWli+JvwwJaBV+3dcjk2YW2vA3+STFFljT".to_owned()),
        visibility_timeout: Some(60),
        ..ChangeMessageVisibilityRequest::default()
    };
    let expected = r#"
    POST / HTTP/1.0
    Content-Type: application/x-amz-json-1.0
    x-amz-target: AmazonSQS.ChangeMessageVisibility
    Accept: application/json

    {
        "QueueUrl": "queueUrl",
        "ReceiptHandle": "MbZj6wDWli+JvwwJaBV+3dcjk2YW2vA3+STFFljT",
        "VisibilityTimeout": 60
    }"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
