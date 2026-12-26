//! The empty result of `DeleteSuppressedDestination`.
//!
//! Upstream: async-aws/ses src/Result/DeleteSuppressedDestinationResponse.php

use async_aws_core::result::LazyResult;
use async_aws_core::result_type;

/// `DeleteSuppressedDestinationResponse`.
#[derive(Debug)]
pub struct DeleteSuppressedDestinationResponse(LazyResult<()>);

result_type!(
    DeleteSuppressedDestinationResponse,
    (),
    "AsyncAws\\Ses\\Result\\DeleteSuppressedDestinationResponse"
);
