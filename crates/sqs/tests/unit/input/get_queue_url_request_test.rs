//! Upstream: async-aws/sqs tests/Unit/Input/GetQueueUrlRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::input::GetQueueUrlRequest;

#[test]
fn testRequest() {
    let input = GetQueueUrlRequest {
        queue_name: Some("MyQueue".to_owned()),
        queue_owner_aws_account_id: Some("123456".to_owned()),
        ..GetQueueUrlRequest::default()
    };
    let expected = r#"
    POST / HTTP/1.0
    Content-Type: application/x-amz-json-1.0
    x-amz-target: AmazonSQS.GetQueueUrl
    Accept: application/json

    {
        "QueueName": "MyQueue",
        "QueueOwnerAWSAccountId": "123456"
    }"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
