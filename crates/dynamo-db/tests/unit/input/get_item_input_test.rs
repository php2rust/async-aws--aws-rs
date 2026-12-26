//! Upstream: async-aws/dynamo-db tests/Unit/Input/GetItemInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::GetItemInput;
use php2rs_async_aws_dynamo_db::value_object::AttributeValue;

#[test]
fn testRequest() {
    let input = GetItemInput {
        table_name: Some("Music".to_owned()),
        key: Some(vec![
            ("Artist".to_owned(), AttributeValue::string("Acme Band")),
            ("SongTitle".to_owned(), AttributeValue::string("Happy Day")),
        ]),
        consistent_read: Some(true),
        return_consumed_capacity: Some("TOTAL".to_owned()),
        projection_expression: Some("LastPostDateTime, Message, Tags".to_owned()),
        ..GetItemInput::default()
    };
    // see example-1.json from SDK
    let expected = r#"
POST / HTTP/1.0
Content-Type: application/x-amz-json-1.0
x-amz-target: DynamoDB_20120810.GetItem
Accept: application/json

{
    "TableName": "Music",
    "Key": {
        "Artist": {
            "S": "Acme Band"
        },
        "SongTitle": {
            "S": "Happy Day"
        }
    },
    "ConsistentRead": true,
    "ReturnConsumedCapacity": "TOTAL",
    "ProjectionExpression":"LastPostDateTime, Message, Tags"
}
"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
