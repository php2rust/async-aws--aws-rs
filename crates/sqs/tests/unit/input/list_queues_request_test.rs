//! Upstream: async-aws/sqs tests/Unit/Input/ListQueuesRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::input::ListQueuesRequest;

#[test]
fn testRequest() {
    let input = ListQueuesRequest {
        queue_name_prefix: Some("M".to_owned()),
        ..ListQueuesRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.0
            x-amz-target: AmazonSQS.ListQueues
            Accept: application/json

            {
                "QueueNamePrefix": "M"
            }"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
