//! Upstream: async-aws/ses tests/Unit/Result/SendEmailResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_ses::result::SendEmailResponse;

use crate::support::response;

#[test]
fn testSendEmailResponse() {
    let result = SendEmailResponse::from_response(response(
        r#"{
            "MessageId": "EXAMPLE78603177f-7a5433e7-8edb-42ae-af10-f0181f34d6ee-000000"
        }"#,
    ));

    assert_eq!(
        result.get_message_id().unwrap().as_deref(),
        Some("EXAMPLE78603177f-7a5433e7-8edb-42ae-af10-f0181f34d6ee-000000")
    );
}
