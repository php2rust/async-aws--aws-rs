//! Upstream: async-aws/core tests/Unit/AwsError/JsonRestAwsErrorFactoryTest.php

use php2rs_async_aws_core::aws_error::{AwsErrorFactoryInterface as _, JsonRestAwsErrorFactory};

use super::error_type_foo;

#[test]
fn testRestJsonError() {
    let content = r#"{"message":"Missing final '@domain'"}"#;
    let aws_error = JsonRestAwsErrorFactory
        .create_from_content(content.as_bytes(), &error_type_foo())
        .unwrap();
    assert_eq!(Some("Missing final '@domain'"), aws_error.get_message());
    assert_eq!(Some("foo"), aws_error.get_code());
}

#[test]
fn testLambdaJsonError() {
    let content = r#"{"Type":"User","message":"Invalid Layer name: arn:aws:lambda:eu-central-2:12345:layer:foobar"}"#;
    let aws_error = JsonRestAwsErrorFactory
        .create_from_content(content.as_bytes(), &error_type_foo())
        .unwrap();
    assert_eq!(Some("user"), aws_error.get_type());
    assert_eq!(
        Some("Invalid Layer name: arn:aws:lambda:eu-central-2:12345:layer:foobar"),
        aws_error.get_message()
    );
}
