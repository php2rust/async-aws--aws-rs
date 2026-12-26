//! Upstream: async-aws/sqs tests/Unit/Input/DeleteQueueRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::input::DeleteQueueRequest;

#[test]
fn testRequest() {
    let input = DeleteQueueRequest {
        queue_url: Some("queueUrl".to_owned()),
        ..DeleteQueueRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.0
            x-amz-target: AmazonSQS.DeleteQueue
            Accept: application/json

            {
                "QueueUrl":"queueUrl"
            }"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
