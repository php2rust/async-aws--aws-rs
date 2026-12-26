//! Upstream: async-aws/dynamo-db tests/Unit/Result/BatchWriteItemOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::BatchWriteItemOutput;

use crate::support::{entry, response};

#[test]
fn testBatchWriteItemOutput() {
    let result = BatchWriteItemOutput::from_response(response(
        r#"
{
    "UnprocessedItems": {
        "Forum": [
            {
                "PutRequest": {
                    "Item": {
                        "Name": {
                            "S": "Amazon ElastiCache"
                        },
                        "Category": {
                            "S": "Amazon Web Services"
                        }
                    }
                }
            }
        ]
    },
    "ConsumedCapacity": [
        {
            "TableName": "Forum",
            "CapacityUnits": 3
        }
    ]
}"#,
    ));

    assert!(
        result
            .get_unprocessed_items()
            .unwrap()
            .iter()
            .any(|(name, _)| name == "Forum")
    );
    let items = result.get_unprocessed_items().unwrap();
    let forum_result = &entry(&items, "Forum")[0];
    assert_eq!(
        entry(forum_result.get_put_request().unwrap().get_item(), "Name").get_s(),
        Some("Amazon ElastiCache")
    );
}
