//! Upstream: async-aws/kms tests/Unit/Input/SignRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_kms::enums::{message_type, signing_algorithm_spec};
use php2rs_async_aws_kms::input::SignRequest;

#[test]
fn testRequest() {
    let input = SignRequest {
        key_id: Some("alias/ECC_signing_key".to_owned()),
        message: Some(b"<message to be signed>".to_vec()),
        message_type: Some(message_type::RAW.to_owned()),
        signing_algorithm: Some(signing_algorithm_spec::RSASSA_PSS_SHA_512.to_owned()),
        ..SignRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.1
            x-amz-target: TrentService.Sign
            Accept: application/json

            {
            "KeyId": "alias\/ECC_signing_key",
            "Message": "PG1lc3NhZ2UgdG8gYmUgc2lnbmVkPg==",
            "MessageType": "RAW",
            "SigningAlgorithm": "RSASSA_PSS_SHA_512"
        }
                "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
