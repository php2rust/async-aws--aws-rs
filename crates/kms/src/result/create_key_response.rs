//! The result of `CreateKey`.
//!
//! Upstream: async-aws/kms src/Result/CreateKeyResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::{json, result_type};

use super::read;
use crate::value_object::KeyMetadata;

/// The fields of `CreateKeyResponse`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CreateKeyData {
    /// `KeyMetadata`.
    pub key_metadata: Option<KeyMetadata>,
}

/// `CreateKeyResponse`.
#[derive(Debug)]
pub struct CreateKeyResponse(LazyResult<CreateKeyData>);

result_type!(
    CreateKeyResponse,
    CreateKeyData,
    "AsyncAws\\Kms\\Result\\CreateKeyResponse"
);

impl CreateKeyResponse {
    fn data(&self) -> Result<&CreateKeyData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(CreateKeyData {
                key_metadata: json::filled(&data, "KeyMetadata").map(read::key_metadata),
            })
        })
    }

    /// `getKeyMetadata()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_key_metadata(&self) -> Result<Option<KeyMetadata>> {
        Ok(self.data()?.key_metadata.clone())
    }
}
