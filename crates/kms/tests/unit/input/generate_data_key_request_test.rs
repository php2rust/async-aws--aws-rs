//! Upstream: async-aws/kms tests/Unit/Input/GenerateDataKeyRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_kms::enums::data_key_spec;
use php2rs_async_aws_kms::input::GenerateDataKeyRequest;

#[test]
fn testRequest() {
    let input = GenerateDataKeyRequest {
        encryption_context: Some(vec![("foo".to_owned(), "bar".to_owned())]),
        grant_tokens: Some(vec!["foo".to_owned(), "bar".to_owned()]),
        key_id: Some("1234abcd-12ab-34cd-56ef-1234567890ab".to_owned()),
        key_spec: Some(data_key_spec::AES_256.to_owned()),
        ..GenerateDataKeyRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.1
            X-AMZ-TARGET: TrentService.GenerateDataKey
            Accept: application/json

            {
                "EncryptionContext": {"foo": "bar"},
                "GrantTokens": ["foo", "bar"],
                "KeyId": "1234abcd-12ab-34cd-56ef-1234567890ab",
                "KeySpec": "AES_256"
            }
                "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
