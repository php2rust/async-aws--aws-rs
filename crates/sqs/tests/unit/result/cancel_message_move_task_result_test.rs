//! Upstream: async-aws/sqs tests/Unit/Result/CancelMessageMoveTaskResultTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sqs::result::CancelMessageMoveTaskResult;

use crate::support::response;

#[test]
fn testCancelMessageMoveTaskResult() {
    let result = CancelMessageMoveTaskResult::from_response(response(
        r#"{
            "ApproximateNumberOfMessagesMoved": 5
        }"#,
    ));

    assert_eq!(
        result.get_approximate_number_of_messages_moved().unwrap(),
        Some(5)
    );
}
