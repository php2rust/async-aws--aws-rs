//! Upstream: async-aws/sqs tests/Unit/Input/ListDeadLetterSourceQueuesRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::input::ListDeadLetterSourceQueuesRequest;

#[test]
fn testRequest() {
    let input = ListDeadLetterSourceQueuesRequest {
        queue_url: Some("https://sqs.us-east-1.amazonaws.com/177715257436/MyQueue".to_owned()),
        max_results: Some(5),
        ..ListDeadLetterSourceQueuesRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.1
            X-Amz-Target: AmazonSQS.ListDeadLetterSourceQueues
            Content-Type: application/x-amz-json-1.0
            accept: application/json

            {
                "QueueUrl": "https://sqs.us-east-1.amazonaws.com/177715257436/MyQueue",
                "MaxResults": 5
            }
        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
