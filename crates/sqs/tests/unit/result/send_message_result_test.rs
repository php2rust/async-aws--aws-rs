//! Upstream: async-aws/sqs tests/Unit/Result/SendMessageResultTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sqs::result::SendMessageResult;

use crate::support::response;

#[test]
fn testSendMessageResult() {
    let result = SendMessageResult::from_response(response(
        r#"{
    "MD5OfMessageAttributes": "3ae8f24a165a8cedc005670c81a27295",
    "MD5OfMessageBody": "fafb00f5732ab283681e124bf8747ed1",
    "MessageId": "5fea7756-0ea4-451a-a703-a558b933e274"
}"#,
    ));

    assert_eq!(
        result.get_message_id().unwrap().as_deref(),
        Some("5fea7756-0ea4-451a-a703-a558b933e274")
    );
    assert_eq!(
        result.get_md5_of_message_body().unwrap().as_deref(),
        Some("fafb00f5732ab283681e124bf8747ed1")
    );
    assert_eq!(
        result.get_md5_of_message_attributes().unwrap().as_deref(),
        Some("3ae8f24a165a8cedc005670c81a27295")
    );
}
