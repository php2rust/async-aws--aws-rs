//! Upstream: async-aws/kms tests/Unit/Input/CreateKeyRequestTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_kms::enums::{key_spec, key_usage_type, origin_type};
use php2rs_async_aws_kms::input::CreateKeyRequest;
use php2rs_async_aws_kms::value_object::Tag;

#[test]
fn testRequest() {
    let input = CreateKeyRequest {
        description: Some("My key".to_owned()),
        key_usage: Some(key_usage_type::ENCRYPT_DECRYPT.to_owned()),
        key_spec: Some(key_spec::SYMMETRIC_DEFAULT.to_owned()),
        origin: Some(origin_type::AWS_KMS.to_owned()),
        tags: Some(vec![Tag {
            tag_key: "CreatedBy".to_owned(),
            tag_value: "ExampleUser".to_owned(),
        }]),
        multi_region: Some(false),
        ..CreateKeyRequest::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.1
            x-amz-target: TrentService.CreateKey
            Accept: application/json

            {
              "Description": "My key",
              "KeySpec": "SYMMETRIC_DEFAULT",
              "KeyUsage": "ENCRYPT_DECRYPT",
              "MultiRegion": false,
              "Origin": "AWS_KMS",
              "Tags": [{
                "TagValue": "ExampleUser",
                "TagKey": "CreatedBy"
              }]
            }
        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
