//! Upstream: async-aws/kms tests/Unit/Input/VerifyRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_kms::enums::{message_type, signing_algorithm_spec};
use php2rs_async_aws_kms::input::VerifyRequest;

#[test]
fn testRequest() {
    let input = VerifyRequest {
        key_id: Some("alias/ECC_signing_key".to_owned()),
        message: Some(b"<message to be verified>".to_vec()),
        message_type: Some(message_type::RAW.to_owned()),
        signing_algorithm: Some(signing_algorithm_spec::ECDSA_SHA_384.to_owned()),
        signature: Some(b"<binary data>".to_vec()),
        dry_run: Some(false),
        ..VerifyRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.1
            x-amz-target: TrentService.Verify
            Accept: application/json

            {
            "DryRun": false,
            "KeyId": "alias\/ECC_signing_key",
            "Message": "PG1lc3NhZ2UgdG8gYmUgdmVyaWZpZWQ+",
            "MessageType": "RAW",
            "Signature": "PGJpbmFyeSBkYXRhPg==",
            "SigningAlgorithm": "ECDSA_SHA_384"
        }
                "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
