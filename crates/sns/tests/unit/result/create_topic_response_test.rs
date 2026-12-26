//! Upstream: async-aws/sns tests/Unit/Result/CreateTopicResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sns::result::CreateTopicResponse;

use crate::support::response;

#[test]
fn testCreateTopicResponse() {
    let result = CreateTopicResponse::from_response(response(
        r#"<CreateTopicResponse xmlns="https://sns.amazonaws.com/doc/2010-03-31/">
    <CreateTopicResult>
        <TopicArn>arn:aws:sns:us-east-2:123456789012:My-Topic</TopicArn>
    </CreateTopicResult>
    <ResponseMetadata>
        <RequestId>a8dec8b3-33a4-11df-8963-01868b7c937a</RequestId>
    </ResponseMetadata>
</CreateTopicResponse>"#,
    ));

    assert_eq!(
        result.get_topic_arn().unwrap().as_deref(),
        Some("arn:aws:sns:us-east-2:123456789012:My-Topic")
    );
}
