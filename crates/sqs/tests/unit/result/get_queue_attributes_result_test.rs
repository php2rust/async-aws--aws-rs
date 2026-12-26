//! Upstream: async-aws/sqs tests/Unit/Result/GetQueueAttributesResultTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sqs::result::GetQueueAttributesResult;

use crate::support::response;

#[test]
fn testGetQueueAttributesResult() {
    let result = GetQueueAttributesResult::from_response(response(
        r#"{
    "Attributes": {
       "QueueArn": "arn:aws:sqs:us-east-1:555555555555:MyQueue",
        "ApproximateNumberOfMessages": "0",
        "ApproximateNumberOfMessagesNotVisible": "0",
        "ApproximateNumberOfMessagesDelayed": "0",
        "CreatedTimestamp": "1676665337",
        "LastModifiedTimestamp": "1677096375",
        "VisibilityTimeout": "60",
        "MaximumMessageSize": "8192",
        "MessageRetentionPeriod": "345600",
        "DelaySeconds": "0",
        "Policy": "{\"Version\":\"2012-10-17\",\"Id\":\"Policy1677095510157\",\"Statement\":[{\"Sid\":\"Stmt1677095506939\",\"Effect\":\"Allow\",\"Principal\":\"*\",\"Action\":\"sqs:ReceiveMessage\",\"Resource\":\"arn:aws:sqs:us-east-1:555555555555:MyQueue6\"}]}",
        "RedriveAllowPolicy": "{\"redrivePermission\":\"allowAll\"}",
        "ReceiveMessageWaitTimeSeconds": "2",
        "SqsManagedSseEnabled": "true"
    }
}"#,
    ));

    let attributes = result.get_attributes().unwrap();
    let size = attributes
        .iter()
        .find(|(name, _)| name == "MaximumMessageSize");
    assert_eq!(size.map(|(_, value)| value.as_str()), Some("8192"));
}
