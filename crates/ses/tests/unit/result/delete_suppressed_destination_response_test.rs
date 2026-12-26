//! Upstream: async-aws/ses tests/Unit/Result/DeleteSuppressedDestinationResponseTest.php

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_ses::result::DeleteSuppressedDestinationResponse;

use crate::support::response;

#[test]
fn testDeleteSuppressedDestinationResponse() {
    let result = DeleteSuppressedDestinationResponse::from_response(response(""));

    assert!(result.base().resolve(None).unwrap());
}
