//! Upstream: async-aws/dynamo-db tests/Unit/Input/DeleteItemInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::DeleteItemInput;
use php2rs_async_aws_dynamo_db::value_object::AttributeValue;

#[test]
fn testRequest() {
    let input = DeleteItemInput {
        table_name: Some("Music".to_owned()),
        key: Some(vec![
            (
                "Artist".to_owned(),
                AttributeValue::string("No One You Know"),
            ),
            (
                "SongTitle".to_owned(),
                AttributeValue::string("Scared of My Shadow"),
            ),
        ]),
        return_values: Some("ALL_OLD".to_owned()),
        condition_expression: Some("attribute_not_exists(Replies)".to_owned()),
        ..DeleteItemInput::default()
    };
    // see example-1.json from SDK
    let expected = r#"
POST / HTTP/1.0
Content-Type: application/x-amz-json-1.0
x-amz-target: DynamoDB_20120810.DeleteItem
Accept: application/json

{
    "Key": {
        "Artist": {
            "S": "No One You Know"
        },
        "SongTitle": {
            "S": "Scared of My Shadow"
        }
    },
    "TableName": "Music",
    "ConditionExpression": "attribute_not_exists(Replies)",
    "ReturnValues": "ALL_OLD"
}
"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
