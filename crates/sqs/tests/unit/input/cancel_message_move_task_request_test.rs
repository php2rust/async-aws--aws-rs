//! Upstream: async-aws/sqs tests/Unit/Input/CancelMessageMoveTaskRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sqs::input::CancelMessageMoveTaskRequest;

#[test]
fn testRequest() {
    let input = CancelMessageMoveTaskRequest { task_handle: Some("eyJ0YXNrSWQiOiJkYzE2OWUwNC0wZTU1LTQ0ZDItYWE5MC1jMDgwY2ExZjM2ZjciLCJzb3VyY2VBcm4iOiJhcm46YXdzOnNxczp1cy1lYXN0LTE6MTc3NzE1MjU3NDM2Ok15RGVhZExldHRlclF1ZXVlIn0=".to_owned()), ..CancelMessageMoveTaskRequest::default() };
    let expected = r#"
            POST / HTTP/1.1
            Content-Type: application/x-amz-json-1.0
            x-amz-target: AmazonSQS.CancelMessageMoveTask
            accept: application/json

            {
                "TaskHandle": "eyJ0YXNrSWQiOiJkYzE2OWUwNC0wZTU1LTQ0ZDItYWE5MC1jMDgwY2ExZjM2ZjciLCJzb3VyY2VBcm4iOiJhcm46YXdzOnNxczp1cy1lYXN0LTE6MTc3NzE1MjU3NDM2Ok15RGVhZExldHRlclF1ZXVlIn0="
            }
        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
