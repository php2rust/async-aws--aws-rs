//! Upstream: async-aws/dynamo-db tests/Unit/Input/UpdateTimeToLiveInputTest.php

use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::test_case::assert_request_equals_http_request;
use php2rs_async_aws_dynamo_db::input::UpdateTimeToLiveInput;
use php2rs_async_aws_dynamo_db::value_object::TimeToLiveSpecification;

#[test]
fn testRequest() {
    let input = UpdateTimeToLiveInput {
        table_name: Some("table name".to_owned()),
        time_to_live_specification: Some(TimeToLiveSpecification {
            enabled: false,
            attribute_name: "attribute".to_owned(),
        }),
        ..UpdateTimeToLiveInput::default()
    };
    let expected = r#"
            POST / HTTP/1.0
            Content-Type: application/x-amz-json-1.0
            X-Amz-Target: DynamoDB_20120810.UpdateTimeToLive
            Accept: application/json

            {
               "TableName": "table name",
               "TimeToLiveSpecification": {
                  "AttributeName": "attribute",
                  "Enabled": false
               }
            }
        "#;

    assert_request_equals_http_request(expected, &input.request().unwrap());
}
