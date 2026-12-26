//! Upstream: async-aws/core tests/Unit/Input/GetCallerIdentityRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::sts::GetCallerIdentityRequest;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;

#[test]
fn testRequest() {
    let input = GetCallerIdentityRequest::default();

    // See https://docs.aws.amazon.com/STS/latest/APIReference/API_GetCallerIdentity.html
    let expected = "
            POST / HTTP/1.0
            Content-Type: application/x-www-form-urlencoded

            Action=GetCallerIdentity
            &Version=2011-06-15
        ";
    assert_request_equals_http_request(expected, &input.request().unwrap());
}
