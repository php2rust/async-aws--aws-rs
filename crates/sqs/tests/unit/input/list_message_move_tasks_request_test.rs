//! Upstream: async-aws/sqs tests/Unit/Input/ListMessageMoveTasksRequestTest.php

use async_aws_core::input::Input as _;
use async_aws_core::test::test_case::assert_request_equals_http_request;
use async_aws_sqs::input::ListMessageMoveTasksRequest;

#[test]
fn testRequest() {
    let input = ListMessageMoveTasksRequest {
        source_arn: Some("arn:aws:sqs:us-east-1:555555555555:MyDeadLetterQueue".to_owned()),
        max_results: Some(5),
        ..ListMessageMoveTasksRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            X-Amz-Target: AmazonSQS.ListMessageMoveTasks
            Content-Type: application/x-amz-json-1.0
            accept: application/json

            {
                "SourceArn": "arn:aws:sqs:us-east-1:555555555555:MyDeadLetterQueue",
                "MaxResults": 5
            }
        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
