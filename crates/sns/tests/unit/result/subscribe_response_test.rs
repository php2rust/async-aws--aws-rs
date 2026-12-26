//! Upstream: async-aws/sns tests/Unit/Result/SubscribeResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sns::result::SubscribeResponse;

use crate::support::response;

#[test]
fn testSubscribeResponse() {
    let result = SubscribeResponse::from_response(response(
        r#"<SubscribeResponse xmlns="https://sns.amazonaws.com/doc/2010-03-31/">
    <SubscribeResult>
        <SubscriptionArn>arn:aws:sns:us-west-2:123456789012:MyTopic:6b0e71bd-7e97-4d97-80ce-4a0994e55286</SubscriptionArn>
    </SubscribeResult>
    <ResponseMetadata>
        <RequestId>c4407779-24a4-56fa-982c-3d927f93a775</RequestId>
    </ResponseMetadata>
</SubscribeResponse>"#,
    ));

    assert_eq!(
        result.get_subscription_arn().unwrap().as_deref(),
        Some("arn:aws:sns:us-west-2:123456789012:MyTopic:6b0e71bd-7e97-4d97-80ce-4a0994e55286")
    );
}
