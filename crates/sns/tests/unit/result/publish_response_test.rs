//! Upstream: async-aws/sns tests/Unit/Result/PublishResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sns::result::PublishResponse;

use crate::support::response;

/// See <https://docs.aws.amazon.com/sns/latest/api/API_Publish.html#API_Publish_Examples>.
#[test]
fn testPublishResponse() {
    let result = PublishResponse::from_response(response(
        r#"<PublishResponse xmlns="https://sns.amazonaws.com/doc/2010-03-31/">
    <PublishResult>
        <MessageId>567910cd-659e-55d4-8ccb-5aaf14679dc0</MessageId>
    </PublishResult>
    <ResponseMetadata>
        <RequestId>d74b8436-ae13-5ab4-a9ff-ce54dfea72a0</RequestId>
    </ResponseMetadata>
</PublishResponse>"#,
    ));

    assert_eq!(
        result.get_message_id().unwrap().as_deref(),
        Some("567910cd-659e-55d4-8ccb-5aaf14679dc0")
    );
}
