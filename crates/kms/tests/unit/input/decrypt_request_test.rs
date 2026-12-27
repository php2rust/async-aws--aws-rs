//! Upstream: async-aws/kms tests/Unit/Input/DecryptRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_kms::enums::encryption_algorithm_spec;
use php2rs_async_aws_kms::input::DecryptRequest;

#[test]
fn testRequest() {
    let input = DecryptRequest {
        ciphertext_blob: Some(b"binary-ciphertext-string".to_vec()),
        encryption_algorithm: Some(encryption_algorithm_spec::SYMMETRIC_DEFAULT.to_owned()),
        encryption_context: Some(vec![("foo".to_owned(), "bar".to_owned())]),
        grant_tokens: Some(vec!["foo".to_owned(), "bar".to_owned()]),
        key_id: Some("1234abcd-12ab-34cd-56ef-1234567890ab".to_owned()),
        ..DecryptRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.1
            X-AMZ-TARGET: TrentService.Decrypt
            Accept: application/json

            {
                "CiphertextBlob": "YmluYXJ5LWNpcGhlcnRleHQtc3RyaW5n",
                "EncryptionAlgorithm": "SYMMETRIC_DEFAULT",
                "EncryptionContext": {"foo": "bar"},
                "GrantTokens": ["foo", "bar"],
                "KeyId": "1234abcd-12ab-34cd-56ef-1234567890ab"
            }
                "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
