//! Upstream: async-aws/sqs tests/Unit/Result/DeleteMessageBatchResultTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sqs::result::DeleteMessageBatchResult;

use crate::support::response;

#[test]
fn testDeleteMessageBatchResult() {
    let result = DeleteMessageBatchResult::from_response(response(
        r#"{
    "Failed": [],
    "Successful": [
        {
            "Id": "msg1"
        },
        {
            "Id": "msg2"
        }
    ]
}"#,
    ));

    assert_eq!(result.get_successful().unwrap().len(), 2);
    assert_eq!(result.get_successful().unwrap()[0].get_id(), "msg1");
    assert_eq!(result.get_successful().unwrap()[1].get_id(), "msg2");
    assert_eq!(result.get_failed().unwrap().len(), 0);
}
