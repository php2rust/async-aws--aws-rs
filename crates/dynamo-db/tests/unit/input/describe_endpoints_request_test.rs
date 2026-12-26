//! Upstream: async-aws/dynamo-db tests/Unit/Input/DescribeEndpointsRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::DescribeEndpointsRequest;

#[test]
fn testRequest() {
    let input = DescribeEndpointsRequest::default();
    let expected = r"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.0
            x-amz-target: DynamoDB_20120810.DescribeEndpoints
            Accept: application/json

            {
            }
        ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
