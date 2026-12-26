//! Upstream: async-aws/dynamo-db tests/Unit/Input/UpdateItemInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::UpdateItemInput;
use php2rs_async_aws_dynamo_db::value_object::AttributeValue;

#[test]
fn testRequest() {
    let input = UpdateItemInput {
        table_name: Some("Thread".to_owned()),
        key: Some(vec![
            (
                "ForumName".to_owned(),
                AttributeValue::string("Amazon DynamoDB"),
            ),
            (
                "Subject".to_owned(),
                AttributeValue::string("Maximum number of items?"),
            ),
        ]),
        return_values: Some("ALL_NEW".to_owned()),
        update_expression: Some("set LastPostedBy = :val1".to_owned()),
        condition_expression: Some("LastPostedBy = :val2".to_owned()),
        expression_attribute_values: Some(vec![
            (
                ":val1".to_owned(),
                AttributeValue::string("alice@example.com"),
            ),
            (
                ":val2".to_owned(),
                AttributeValue::string("fred@example.com"),
            ),
        ]),
        ..UpdateItemInput::default()
    };
    let expected = r#"
POST / HTTP/1.0
Content-Type: application/x-amz-json-1.0
x-amz-target: DynamoDB_20120810.UpdateItem
Accept: application/json

{
    "TableName": "Thread",
    "Key": {
        "ForumName": {
            "S": "Amazon DynamoDB"
        },
        "Subject": {
            "S": "Maximum number of items?"
        }
    },
    "UpdateExpression": "set LastPostedBy = :val1",
    "ConditionExpression": "LastPostedBy = :val2",
    "ExpressionAttributeValues": {
        ":val1": {"S": "alice@example.com"},
        ":val2": {"S": "fred@example.com"}
    },
    "ReturnValues": "ALL_NEW"
}
"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
