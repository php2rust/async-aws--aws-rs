//! Upstream: async-aws/dynamo-db tests/Unit/Input/ScanInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::ScanInput;
use php2rs_async_aws_dynamo_db::value_object::AttributeValue;

#[test]
fn testRequest() {
    let input = ScanInput {
        table_name: Some("Reply".to_owned()),
        return_consumed_capacity: Some("TOTAL".to_owned()),
        filter_expression: Some("PostedBy = :val".to_owned()),
        expression_attribute_values: Some(vec![(
            ":val".to_owned(),
            AttributeValue::string("joe@example.com"),
        )]),
        ..ScanInput::default()
    };
    let expected = r#"
POST / HTTP/1.0
Content-Type: application/x-amz-json-1.0
x-amz-target: DynamoDB_20120810.Scan
Accept: application/json

{
    "TableName": "Reply",
    "FilterExpression": "PostedBy = :val",
    "ExpressionAttributeValues": {":val": {"S": "joe@example.com"}},
    "ReturnConsumedCapacity": "TOTAL"
}
"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
