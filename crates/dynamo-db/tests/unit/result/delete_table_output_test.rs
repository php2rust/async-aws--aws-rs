//! Upstream: async-aws/dynamo-db tests/Unit/Result/DeleteTableOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::DeleteTableOutput;

use crate::support::response;

#[test]
fn testDeleteTableOutput() {
    let result = DeleteTableOutput::from_response(response(
        r#"{
            "TableDescription": {
                "ItemCount": 0,
                "ProvisionedThroughput": {
                    "NumberOfDecreasesToday": 1,
                    "ReadCapacityUnits": 5,
                    "WriteCapacityUnits": 6
                },
                "TableName": "Music",
                "TableSizeBytes": 0,
                "TableStatus": "DELETING"
            }
        }"#,
    ));

    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_item_count(),
        Some(0)
    );
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_provisioned_throughput()
            .unwrap()
            .get_number_of_decreases_today(),
        Some(1)
    );
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_provisioned_throughput()
            .unwrap()
            .get_read_capacity_units(),
        Some(5)
    );
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_provisioned_throughput()
            .unwrap()
            .get_write_capacity_units(),
        Some(6)
    );
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_table_name(),
        Some("Music")
    );
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_table_status(),
        Some("DELETING")
    );
}
