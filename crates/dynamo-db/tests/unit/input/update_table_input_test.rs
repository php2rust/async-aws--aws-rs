//! Upstream: async-aws/dynamo-db tests/Unit/Input/UpdateTableInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::UpdateTableInput;
use php2rs_async_aws_dynamo_db::value_object::ProvisionedThroughput;

#[test]
fn testRequest() {
    let input = UpdateTableInput {
        table_name: Some("Thread".to_owned()),
        provisioned_throughput: Some(ProvisionedThroughput {
            read_capacity_units: 1337,
            write_capacity_units: 1337,
        }),
        ..UpdateTableInput::default()
    };
    let expected = r#"
POST / HTTP/1.0
Content-Type: application/x-amz-json-1.0
x-amz-target: DynamoDB_20120810.UpdateTable
Accept: application/json

{
    "TableName": "Thread",
    "ProvisionedThroughput": {
        "ReadCapacityUnits": 1337,
        "WriteCapacityUnits": 1337
    }
}"#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
