//! Upstream: async-aws/dynamo-db tests/Unit/Input/QueryInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::QueryInput;
use php2rs_async_aws_dynamo_db::value_object::AttributeValue;

#[test]
fn testRequest() {
    let input = QueryInput {
        table_name: Some("Reply".to_owned()),
        index_name: Some("PostedBy-Index".to_owned()),
        limit: Some(1337),
        consistent_read: Some(true),
        return_consumed_capacity: Some("TOTAL".to_owned()),
        projection_expression: Some("Id, PostedBy, ReplyDateTime".to_owned()),
        key_condition_expression: Some("Id = :v1 AND PostedBy BETWEEN :v2a AND :v2b".to_owned()),
        expression_attribute_values: Some(vec![
            (
                ":v1".to_owned(),
                AttributeValue::string("Amazon DynamoDB#DynamoDB Thread 1"),
            ),
            (":v2a".to_owned(), AttributeValue::string("User A")),
            (":v2b".to_owned(), AttributeValue::string("User C")),
        ]),
        ..QueryInput::default()
    };
    let expected = r#"
POST / HTTP/1.0
Content-Type: application/x-amz-json-1.0
x-amz-target: DynamoDB_20120810.Query
Accept: application/json

{
    "TableName": "Reply",
    "IndexName": "PostedBy-Index",
    "Limit": 1337,
    "ConsistentRead": true,
    "ProjectionExpression": "Id, PostedBy, ReplyDateTime",
    "KeyConditionExpression": "Id = :v1 AND PostedBy BETWEEN :v2a AND :v2b",
    "ExpressionAttributeValues": {
        ":v1": {"S": "Amazon DynamoDB#DynamoDB Thread 1"},
        ":v2a": {"S": "User A"},
        ":v2b": {"S": "User C"}
    },
    "ReturnConsumedCapacity": "TOTAL"
}
                        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
