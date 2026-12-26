//! Upstream: async-aws/dynamo-db tests/Unit/Result/TransactWriteItemsOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::TransactWriteItemsOutput;

use crate::support::response;

#[test]
fn testTransactWriteItemsOutput() {
    let result = TransactWriteItemsOutput::from_response(response(
        r#"{
            "ConsumedCapacity": [{
                "CapacityUnits": 2.0,
                "TableName": "Music"
            }],
            "ItemCollectionMetrics": []
        }"#,
    ));

    assert_eq!(result.get_consumed_capacity().unwrap().len(), 1);
    assert_eq!(
        result.get_consumed_capacity().unwrap()[0].get_capacity_units(),
        Some(2.0)
    );
    assert_eq!(
        result.get_consumed_capacity().unwrap()[0].get_table_name(),
        Some("Music")
    );
    assert_eq!(result.get_item_collection_metrics().unwrap(), vec![]);
}
