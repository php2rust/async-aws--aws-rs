//! Upstream: async-aws/kms tests/Unit/Input/ListAliasesRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_kms::input::ListAliasesRequest;

#[test]
fn testRequest() {
    let input = ListAliasesRequest {
        key_id: Some("1234abcd-12ab-34cd-56ef-1234567890ab".to_owned()),
        limit: Some(10),
        ..ListAliasesRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.1
            X-AMZ-TARGET: TrentService.ListAliases
            Accept: application/json

            {
                "KeyId": "1234abcd-12ab-34cd-56ef-1234567890ab",
                "Limit": 10
            }
                "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
