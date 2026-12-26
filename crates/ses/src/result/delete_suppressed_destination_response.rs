//! The empty result of `DeleteSuppressedDestination`.
//!
//! Upstream: async-aws/ses src/Result/DeleteSuppressedDestinationResponse.php

use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

/// `DeleteSuppressedDestinationResponse`.
#[derive(Debug)]
pub struct DeleteSuppressedDestinationResponse(LazyResult<()>);

result_type!(
    DeleteSuppressedDestinationResponse,
    (),
    "AsyncAws\\Ses\\Result\\DeleteSuppressedDestinationResponse"
);
