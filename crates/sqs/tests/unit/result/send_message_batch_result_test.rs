//! Upstream: async-aws/sqs tests/Unit/Result/SendMessageBatchResultTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_sqs::result::SendMessageBatchResult;

use crate::support::response;

#[test]
fn testSendMessageBatchResult() {
    let result = SendMessageBatchResult::from_response(response(
        r#"{
   "Failed": [],
    "Successful": [
        {
            "Id": "test_msg_001",
            "MD5OfMessageBody": "0e024d309850c78cba5eabbeff7cae71",
            "MessageId": "0a5231c7-8bff-4955-be2e-8dc7c50a25fa"
        },
        {
            "Id": "test_msg_002",
            "MD5OfMessageAttributes": "295c5fa15a51aae6884d1d7c1d99ca50",
            "MD5OfMessageBody": "7fb8146a82f95e0af155278f406862c2",
            "MessageId": "15ee1ed3-87e7-40c1-bdaa-2e49968ea7e9"
        }
    ]
}"#,
    ));

    assert_eq!(result.get_successful().unwrap().len(), 2);
    assert_eq!(result.get_successful().unwrap()[0].get_id(), "test_msg_001");
    assert_eq!(
        result.get_successful().unwrap()[0].get_message_id(),
        "0a5231c7-8bff-4955-be2e-8dc7c50a25fa"
    );
    assert_eq!(
        result.get_successful().unwrap()[0].get_md5_of_message_body(),
        "0e024d309850c78cba5eabbeff7cae71"
    );
    assert_eq!(result.get_successful().unwrap()[1].get_id(), "test_msg_002");
    assert_eq!(
        result.get_successful().unwrap()[1].get_message_id(),
        "15ee1ed3-87e7-40c1-bdaa-2e49968ea7e9"
    );
    assert_eq!(
        result.get_successful().unwrap()[1].get_md5_of_message_body(),
        "7fb8146a82f95e0af155278f406862c2"
    );
    assert_eq!(
        result.get_successful().unwrap()[1].get_md5_of_message_attributes(),
        Some("295c5fa15a51aae6884d1d7c1d99ca50")
    );
    assert_eq!(result.get_failed().unwrap().len(), 0);
}
