//! Upstream: async-aws/dynamo-db tests/Unit/Input/ExecuteStatementInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::ExecuteStatementInput;
use php2rs_async_aws_dynamo_db::value_object::AttributeValue;

#[test]
fn testRequest() {
    let input = ExecuteStatementInput {
        statement: Some(r#"SELECT * FROM "Music" WHERE SongTitle = ?"#.to_owned()),
        parameters: Some(vec![AttributeValue::string("Call Me Today")]),
        consistent_read: Some(false),
        next_token: Some("change me".to_owned()),
        ..ExecuteStatementInput::default()
    };
    let expected = r#"
POST / HTTP/1.0
Content-Type: application/x-amz-json-1.0
x-amz-target: DynamoDB_20120810.ExecuteStatement
Accept: application/json

{
    "Statement": "SELECT * FROM \"Music\" WHERE SongTitle = ?",
    "Parameters": [
        {
            "S": "Call Me Today"
        }
    ],
    "ConsistentRead": false,
    "NextToken": "change me"
}
                "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
