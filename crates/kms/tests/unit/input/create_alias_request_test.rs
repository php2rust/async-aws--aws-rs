//! Upstream: async-aws/kms tests/Unit/Input/CreateAliasRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_kms::input::CreateAliasRequest;

#[test]
fn testRequest() {
    let input = CreateAliasRequest {
        alias_name: Some("alias/ExampleAlias".to_owned()),
        target_key_id: Some("1234abcd-12ab-34cd-56ef-1234567890ab".to_owned()),
        ..CreateAliasRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.1
            x-amz-target: TrentService.CreateAlias
            Accept: application/json

            {
                "AliasName": "alias\/ExampleAlias",
                "TargetKeyId": "1234abcd-12ab-34cd-56ef-1234567890ab"
            }
        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
