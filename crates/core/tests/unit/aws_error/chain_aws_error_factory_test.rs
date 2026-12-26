//! Upstream: async-aws/core tests/Unit/AwsError/ChainAwsErrorFactoryTest.php

use php2rs_async_aws_core::aws_error::{AwsErrorFactoryInterface as _, ChainAwsErrorFactory};
use php2rs_compatibility_tools::value::PhpArray;

use super::error_type_foo;

#[test]
fn testRestJsonError() {
    let content = r#"{"message":"Missing final '@domain'"}"#;
    let factory = ChainAwsErrorFactory::default();
    let aws_error = factory
        .create_from_content(content.as_bytes(), &error_type_foo())
        .unwrap();
    assert_eq!(Some("Missing final '@domain'"), aws_error.get_message());
    assert_eq!(Some("foo"), aws_error.get_code());
}

#[test]
fn testRestXmlError() {
    let content = r#"<?xml version="1.0" encoding="UTF-8"?>
<Error>
    <Code>NoSuchKey</Code>
    <Message>The specified key does not exist.</Message>
    <Key>travis-ci/8173c58fa3af3cb90ab1/path.txt</Key>
    <RequestId>E35DA9F89E2F4155</RequestId>
    <HostId>fQa+jP2WL4wWRe+OFbw9H9HNqoailc7Zv+nRsjEqXjrsOuIy1ubQ1rOXA=</HostId>
</Error>"#;
    let factory = ChainAwsErrorFactory::default();
    let aws_error = factory
        .create_from_content(content.as_bytes(), &PhpArray::new())
        .unwrap();
    assert_eq!(Some("NoSuchKey"), aws_error.get_code());
    assert_eq!(
        Some("The specified key does not exist."),
        aws_error.get_message()
    );
}

#[test]
fn testDynamoDbError() {
    let content = r#"{"__type":"com.amazonaws.dynamodb.v20120810#ResourceNotFoundException","message":"Requested resource not found: Table: tablename not found"}"#;
    let factory = ChainAwsErrorFactory::default();
    let aws_error = factory
        .create_from_content(content.as_bytes(), &PhpArray::new())
        .unwrap();
    assert_eq!(Some("ResourceNotFoundException"), aws_error.get_code());
    assert_eq!(
        Some("Requested resource not found: Table: tablename not found"),
        aws_error.get_message()
    );
}

#[test]
fn testCloudFormationXmlError() {
    let content = r#"<ErrorResponse xmlns="http://cloudformation.amazonaws.com/doc/2010-05-15/">
  <Error>
    <Type>Sender</Type>
    <Code>ValidationError</Code>
    <Message>Stack [foo-dev] does not exist</Message>
  </Error>
  <RequestId>f1479c09-9fff-498a-89e5-b69d211fa206</RequestId>
</ErrorResponse>
"#;
    let factory = ChainAwsErrorFactory::default();
    let aws_error = factory
        .create_from_content(content.as_bytes(), &PhpArray::new())
        .unwrap();
    assert_eq!(Some("Sender"), aws_error.get_type());
    assert_eq!(Some("ValidationError"), aws_error.get_code());
    assert_eq!(
        Some("Stack [foo-dev] does not exist"),
        aws_error.get_message()
    );
}

#[test]
fn testLambdaJsonError() {
    let content = r#"{"Type":"User","message":"Invalid Layer name: arn:aws:lambda:eu-central-2:12345:layer:foobar"}"#;
    let factory = ChainAwsErrorFactory::default();
    let aws_error = factory
        .create_from_content(content.as_bytes(), &error_type_foo())
        .unwrap();
    assert_eq!(Some("user"), aws_error.get_type());
    assert_eq!(
        Some("Invalid Layer name: arn:aws:lambda:eu-central-2:12345:layer:foobar"),
        aws_error.get_message()
    );
}
