//! Upstream: async-aws/kms tests/Unit/Input/GetPublicKeyRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_kms::input::GetPublicKeyRequest;

#[test]
fn testRequest() {
    let input = GetPublicKeyRequest {
        key_id: Some(
            "arn:aws:kms:us-west-2:111122223333:key/0987dcba-09fe-87dc-65ba-ab0987654321"
                .to_owned(),
        ),
        ..GetPublicKeyRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.1
            X-AMZ-TARGET: TrentService.GetPublicKey
            Accept: application/json

            {
            "KeyId": "arn:aws:kms:us-west-2:111122223333:key\/0987dcba-09fe-87dc-65ba-ab0987654321"
        }"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
