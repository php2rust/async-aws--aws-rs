//! Upstream: async-aws/dynamo-db tests/Unit/Result/QueryOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::QueryOutput;

use crate::support::{entry, response};

#[test]
fn testQueryOutput() {
    let result = QueryOutput::from_response(response(
        r#"{
            "ConsumedCapacity": {
                "CapacityUnits": 1,
                "TableName": "Reply"
            },
            "Count": 2,
            "Items": [
                {
                    "SongTitle": {
                        "S": "Call Me Today"
                    }
                }
            ],
            "ScannedCount": 3
        }"#,
    ));

    let items = result.get_items(true);
    for item in items {
        let item = item.unwrap();
        assert!(item.iter().any(|(name, _)| name == "SongTitle"));
        assert_eq!(entry(&item, "SongTitle").get_s(), Some("Call Me Today"));
    }
    assert!(result.get_consumed_capacity().unwrap().is_some());
    assert_eq!(result.get_count().unwrap(), Some(2));
    assert_eq!(result.get_scanned_count().unwrap(), Some(3));
}
