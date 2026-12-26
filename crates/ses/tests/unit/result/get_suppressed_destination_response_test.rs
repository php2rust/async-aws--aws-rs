//! Upstream: async-aws/ses tests/Unit/Result/GetSuppressedDestinationResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_ses::result::GetSuppressedDestinationResponse;

use crate::support::response;

#[test]
fn testGetSuppressedDestinationResponse() {
    let result = GetSuppressedDestinationResponse::from_response(response(
        r#"{
   "SuppressedDestination": {
      "Attributes": {
         "FeedbackId": "feedback-id",
         "MessageId": "message-id"
      },
      "EmailAddress": "test@example.com",
      "LastUpdateTime": 1234567890,
      "Reason": "BOUNCE"
   }
}"#,
    ));

    let dest = result.get_suppressed_destination().unwrap().unwrap();
    assert_eq!(dest.get_email_address(), "test@example.com");
    assert_eq!(dest.get_last_update_time().get_timestamp(), 1_234_567_890);
    assert_eq!(dest.get_reason(), "BOUNCE");
}
