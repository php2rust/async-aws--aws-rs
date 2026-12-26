//! Upstream: async-aws/sqs tests/Unit/Result/ChangeMessageVisibilityBatchResultTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sqs::result::ChangeMessageVisibilityBatchResult;

use crate::support::response;

#[test]
fn testChangeMessageVisibilityBatchResult() {
    let result = ChangeMessageVisibilityBatchResult::from_response(response(
        r#"{
    "Failed": [],
    "Successful": [
        {
            "Id": "change_visibility_msg_2"
        },
        {
            "Id": "change_visibility_msg_3"
        }
    ]
}"#,
    ));

    assert_eq!(result.get_successful().unwrap().len(), 2);
    assert_eq!(
        result.get_successful().unwrap()[0].get_id(),
        "change_visibility_msg_2"
    );
    assert_eq!(
        result.get_successful().unwrap()[1].get_id(),
        "change_visibility_msg_3"
    );
    assert_eq!(result.get_failed().unwrap().len(), 0);
}
