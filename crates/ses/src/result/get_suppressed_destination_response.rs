//! The result of `GetSuppressedDestination`.
//!
//! Upstream: async-aws/ses src/Result/GetSuppressedDestinationResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;
use php2rs_compatibility_tools::value::PhpArray;

use super::read;
use crate::value_object::SuppressedDestination;

/// The fields of `GetSuppressedDestinationResponse`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GetSuppressedDestinationData {
    /// `SuppressedDestination`.
    pub suppressed_destination: Option<SuppressedDestination>,
}

/// `GetSuppressedDestinationResponse`.
#[derive(Debug)]
pub struct GetSuppressedDestinationResponse(LazyResult<GetSuppressedDestinationData>);

result_type!(
    GetSuppressedDestinationResponse,
    GetSuppressedDestinationData,
    "AsyncAws\\Ses\\Result\\GetSuppressedDestinationResponse"
);

impl GetSuppressedDestinationResponse {
    fn data(&self) -> Result<&GetSuppressedDestinationData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(GetSuppressedDestinationData {
                suppressed_destination: Some(
                    json::array(&data, "SuppressedDestination").map_or_else(
                        || read::suppressed_destination(&PhpArray::new()),
                        read::suppressed_destination,
                    ),
                ),
            })
        })
    }

    /// `getSuppressedDestination()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_suppressed_destination(&self) -> Result<Option<SuppressedDestination>> {
        Ok(self.data()?.suppressed_destination.clone())
    }
}
