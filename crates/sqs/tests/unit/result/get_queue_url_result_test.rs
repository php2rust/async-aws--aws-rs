//! Upstream: async-aws/sqs tests/Unit/Result/GetQueueUrlResultTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sqs::result::GetQueueUrlResult;

use crate::support::response;

#[test]
fn testGetQueueUrlResult() {
    let result = GetQueueUrlResult::from_response(response(
        r#"{
    "QueueUrl": "https://sqs.us-east-2.amazonaws.com/123456789012/MyQueue"
}"#,
    ));

    assert_eq!(
        result.get_queue_url().unwrap().as_deref(),
        Some("https://sqs.us-east-2.amazonaws.com/123456789012/MyQueue")
    );
}
