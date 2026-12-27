//! The result of `Sign`.
//!
//! Upstream: async-aws/kms src/Result/SignResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::{json, result_type};

use crate::enums::signing_algorithm_spec;

/// The fields of `SignResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SignData {
    /// `KeyId`.
    pub key_id: Option<String>,
    /// `Signature`.
    pub signature: Option<Vec<u8>>,
    /// `SigningAlgorithm`.
    pub signing_algorithm: Option<String>,
}

/// `SignResponse`.
#[derive(Debug)]
pub struct SignResponse(LazyResult<SignData>);

result_type!(
    SignResponse,
    SignData,
    "AsyncAws\\Kms\\Result\\SignResponse"
);

impl SignResponse {
    fn data(&self) -> Result<&SignData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(SignData {
                key_id: json::string(&data, "KeyId"),
                signature: json::bytes(&data, "Signature"),
                signing_algorithm: json::enumeration(
                    &data,
                    "SigningAlgorithm",
                    signing_algorithm_spec::exists,
                ),
            })
        })
    }

    /// `getKeyId()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_key_id(&self) -> Result<Option<String>> {
        Ok(self.data()?.key_id.clone())
    }

    /// `getSignature()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_signature(&self) -> Result<Option<Vec<u8>>> {
        Ok(self.data()?.signature.clone())
    }

    /// `getSigningAlgorithm()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_signing_algorithm(&self) -> Result<Option<String>> {
        Ok(self.data()?.signing_algorithm.clone())
    }
}
