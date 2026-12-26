//! Upstream: async-aws/sns tests/Unit/Input/DeleteEndpointInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_sns::input::DeleteEndpointInput;

#[test]
fn testRequest() {
    let input = DeleteEndpointInput { endpoint_arn: Some("arn:aws:sns:us-west-2:123456789012:endpoint/GCM/gcmpushapp/5e3e9847-3183-3f18-a7e8-671c3a57d4b3".to_owned()), ..DeleteEndpointInput::default() };
    let expected = r"
    POST / HTTP/1.0
    Content-Type: application/x-www-form-urlencoded

    Action=DeleteEndpoint
    &EndpointArn=arn%3Aaws%3Asns%3Aus-west-2%3A123456789012%3Aendpoint%2FGCM%2Fgcmpushapp%2F5e3e9847-3183-3f18-a7e8-671c3a57d4b3
    &Version=2010-03-31
        ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
