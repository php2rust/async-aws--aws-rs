//! Upstream: async-aws/dynamo-db tests/Unit/Result/DeleteItemOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::DeleteItemOutput;

use crate::support::response;

#[test]
fn testDeleteItemOutput() {
    // see example-1.json from SDK
    let result = DeleteItemOutput::from_response(response(
        r#"{
            "ConsumedCapacity": {
                "CapacityUnits": 1,
                "TableName": "Music"
            }
        }"#,
    ));

    let consumed = result.get_consumed_capacity().unwrap().unwrap();
    assert_eq!(consumed.get_capacity_units(), Some(1.0));
    assert_eq!(consumed.get_table_name(), Some("Music"));
}
