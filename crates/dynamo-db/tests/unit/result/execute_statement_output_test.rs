//! Upstream: async-aws/dynamo-db tests/Unit/Result/ExecuteStatementOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::ExecuteStatementOutput;

use crate::support::{entry, response};

#[test]
fn testExecuteStatementOutput() {
    let result = ExecuteStatementOutput::from_response(response(
        r#"{
            "ConsumedCapacity": {
                "CapacityUnits": 1,
                "TableName": "Reply"
            },
            "Items": [
                {
                    "SongTitle": {
                        "S": "Call Me Today"
                    }
                }
            ],
            "NextToken": "changeIt"
        }"#,
    ));

    let items = result.get_items().unwrap();
    for item in items {
        assert!(item.iter().any(|(name, _)| name == "SongTitle"));
        assert_eq!(entry(&item, "SongTitle").get_s(), Some("Call Me Today"));
    }
    assert!(result.get_consumed_capacity().unwrap().is_some());
    assert_eq!(
        result.get_next_token().unwrap().as_deref(),
        Some("changeIt")
    );
}
