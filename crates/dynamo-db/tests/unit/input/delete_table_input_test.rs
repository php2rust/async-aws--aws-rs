//! Upstream: async-aws/dynamo-db tests/Unit/Input/DeleteTableInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::DeleteTableInput;

#[test]
fn testRequest() {
    let input = DeleteTableInput {
        table_name: Some("Music".to_owned()),
        ..DeleteTableInput::default()
    };
    let expected = r#"
POST / HTTP/1.0
Content-Type: application/x-amz-json-1.0
x-amz-target: DynamoDB_20120810.DeleteTable
Accept: application/json

{
    "TableName": "Music"
}
"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
