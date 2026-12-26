//! Upstream: async-aws/sqs tests/Unit/Result/StartMessageMoveTaskResultTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sqs::result::StartMessageMoveTaskResult;

use crate::support::response;

#[test]
fn testStartMessageMoveTaskResult() {
    let result = StartMessageMoveTaskResult::from_response(response(
        r#"        {
            "TaskHandle": "eyJ0YXNrSWQiOiJkYzE2OWUwNC0wZTU1LTQ0ZDItYWE5MC1jMDgwY2ExZjM2ZjciLCJzb3VyY2VBcm4iOiJhcm46YXdzOnNxczp1cy1lYXN0LTE6MTc3NzE1MjU3NDM2Ok15RGVhZExldHRlclF1ZXVlIn0="
        }"#,
    ));

    assert_eq!(
        result.get_task_handle().unwrap().as_deref(),
        Some(
            "eyJ0YXNrSWQiOiJkYzE2OWUwNC0wZTU1LTQ0ZDItYWE5MC1jMDgwY2ExZjM2ZjciLCJzb3VyY2VBcm4iOiJhcm46YXdzOnNxczp1cy1lYXN0LTE6MTc3NzE1MjU3NDM2Ok15RGVhZExldHRlclF1ZXVlIn0="
        )
    );
}
