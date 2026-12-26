//! Upstream: async-aws/sns tests/Unit/Result/PublishBatchResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sns::result::PublishBatchResponse;

use crate::support::response;

#[test]
fn testPublishBatchResponse() {
    let result = PublishBatchResponse::from_response(response(
        r#"<PublishBatchResponse xmlns="https://sns.amazonaws.com/doc/2010-03-31/">
    <PublishBatchResult>
        <Failed>
        </Failed>
        <Successful>
            <member>
                <Id>qwertyuiop</Id>
                <MessageId>567910cd-659e-55d4-8ccb-5aaf14679dc0</MessageId>
            </member>
        </Successful>        
    </PublishBatchResult>
    <ResponseMetadata>
        <RequestId>d74b8436-ae13-5ab4-a9ff-ce54dfea72a0</RequestId>
    </ResponseMetadata>
</PublishBatchResponse>"#,
    ));

    assert_eq!(result.get_failed().unwrap().len(), 0);
    assert_eq!(result.get_successful().unwrap().len(), 1);
    assert_eq!(
        result.get_successful().unwrap()[0].get_id(),
        Some("qwertyuiop")
    );
    assert_eq!(
        result.get_successful().unwrap()[0].get_message_id(),
        Some("567910cd-659e-55d4-8ccb-5aaf14679dc0")
    );
}
