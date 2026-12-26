//! Upstream: async-aws/sqs tests/Unit/Result/CreateQueueResultTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sqs::result::CreateQueueResult;

use crate::support::response;

#[test]
fn testCreateQueueResult() {
    let result = CreateQueueResult::from_response(response(
        r#"{
    "QueueUrl":"https://queue.amazonaws.com/123456789012/MyQueue"
}"#,
    ));

    assert_eq!(
        result.get_queue_url().unwrap().as_deref(),
        Some("https://queue.amazonaws.com/123456789012/MyQueue")
    );
}
