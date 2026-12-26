//! Upstream: async-aws/ses tests/Unit/Input/GetSuppressedDestinationRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_ses::input::GetSuppressedDestinationRequest;

#[test]
fn testRequest() {
    let input = GetSuppressedDestinationRequest {
        email_address: Some("test@example.org".to_owned()),
        ..GetSuppressedDestinationRequest::default()
    };
    let expected = r"
            GET /v2/email/suppression/addresses/test%40example.org HTTP/1.1
            Content-Type: application/json
            Accept: application/json
        ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
