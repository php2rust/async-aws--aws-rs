//! The result of `Verify`.
//!
//! Upstream: async-aws/kms src/Result/VerifyResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::{json, result_type};

use crate::enums::signing_algorithm_spec;

/// The fields of `VerifyResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VerifyData {
    /// `KeyId`.
    pub key_id: Option<String>,
    /// `SignatureValid`.
    pub signature_valid: Option<bool>,
    /// `SigningAlgorithm`.
    pub signing_algorithm: Option<String>,
}

/// `VerifyResponse`.
#[derive(Debug)]
pub struct VerifyResponse(LazyResult<VerifyData>);

result_type!(
    VerifyResponse,
    VerifyData,
    "AsyncAws\\Kms\\Result\\VerifyResponse"
);

impl VerifyResponse {
    fn data(&self) -> Result<&VerifyData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(VerifyData {
                key_id: json::string(&data, "KeyId"),
                signature_valid: json::boolean(&data, "SignatureValid"),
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

    /// `getSignatureValid()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_signature_valid(&self) -> Result<Option<bool>> {
        Ok(self.data()?.signature_valid)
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
