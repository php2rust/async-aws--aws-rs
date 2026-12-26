//! Upstream: async-aws/dynamo-db tests/Unit/Result/ListTablesOutputTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_dynamo_db::result::ListTablesOutput;

use crate::support::response;

#[test]
fn testListTablesOutput() {
    let result = ListTablesOutput::from_response(response(
        r#"{
            "TableNames": [
                "Forum",
                "ProductCatalog",
                "Reply",
                "Thread"
            ]
        }"#,
    ));

    let table_names = result
        .get_table_names(true)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(table_names[0], "Forum");
    assert_eq!(table_names.len(), 4);
    assert!(result.get_last_evaluated_table_name().unwrap().is_none());
}
