//! A result without a field that PHP says is never null.
//!
//! Upstream: none

use php2rs_async_aws_core::result::MockableResult as _;
use php2rs_async_aws_ses::result::GetSuppressedDestinationResponse;

use crate::support::response;

#[test]
fn a_missing_destination_is_none() {
    let result = GetSuppressedDestinationResponse::from_response(response("{}"));
    assert_eq!(result.get_suppressed_destination().unwrap(), None);
}
