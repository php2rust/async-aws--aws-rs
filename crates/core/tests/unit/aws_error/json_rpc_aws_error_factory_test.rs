//! Upstream: async-aws/core tests/Unit/AwsError/JsonRpcAwsErrorFactoryTest.php

use php2rs_async_aws_core::aws_error::{AwsErrorFactoryInterface as _, JsonRpcAwsErrorFactory};
use php2rs_compatibility_tools::value::PhpArray;

#[test]
fn testDynamoDbError() {
    let content = r#"{"__type":"com.amazonaws.dynamodb.v20120810#ResourceNotFoundException","message":"Requested resource not found: Table: tablename not found"}"#;
    let aws_error = JsonRpcAwsErrorFactory
        .create_from_content(content.as_bytes(), &PhpArray::new())
        .unwrap();
    assert_eq!(Some("ResourceNotFoundException"), aws_error.get_code());
    assert_eq!(
        Some("Requested resource not found: Table: tablename not found"),
        aws_error.get_message()
    );
}

#[test]
fn testCreateFromContent() {
    let content = r#"{"__type":"foo","Message":"capitaliazed message"}"#;
    let aws_error = JsonRpcAwsErrorFactory
        .create_from_content(content.as_bytes(), &PhpArray::new())
        .unwrap();
    assert_eq!(Some("foo"), aws_error.get_code());
    assert_eq!(Some("capitaliazed message"), aws_error.get_message());
}
