//! Upstream: async-aws/ses tests/Unit/Input/GetEmailIdentityRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_ses::input::GetEmailIdentityRequest;

#[test]
fn testRequest() {
    let input = GetEmailIdentityRequest {
        email_identity: Some("example.com".to_owned()),
        ..GetEmailIdentityRequest::default()
    };
    let expected = r"
            GET /v2/email/identities/example.com HTTP/1.1
            Content-Type: application/json
            Accept: application/json
        ";

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
