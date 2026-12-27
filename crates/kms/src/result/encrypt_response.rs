//! The result of `Encrypt`.
//!
//! Upstream: async-aws/kms src/Result/EncryptResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::{json, result_type};

use crate::enums::encryption_algorithm_spec;

/// The fields of `EncryptResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EncryptData {
    /// `CiphertextBlob`.
    pub ciphertext_blob: Option<Vec<u8>>,
    /// `KeyId`.
    pub key_id: Option<String>,
    /// `EncryptionAlgorithm`.
    pub encryption_algorithm: Option<String>,
}

/// `EncryptResponse`.
#[derive(Debug)]
pub struct EncryptResponse(LazyResult<EncryptData>);

result_type!(
    EncryptResponse,
    EncryptData,
    "AsyncAws\\Kms\\Result\\EncryptResponse"
);

impl EncryptResponse {
    fn data(&self) -> Result<&EncryptData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(EncryptData {
                ciphertext_blob: json::bytes(&data, "CiphertextBlob"),
                key_id: json::string(&data, "KeyId"),
                encryption_algorithm: json::enumeration(
                    &data,
                    "EncryptionAlgorithm",
                    encryption_algorithm_spec::exists,
                ),
            })
        })
    }

    /// `getCiphertextBlob()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_ciphertext_blob(&self) -> Result<Option<Vec<u8>>> {
        Ok(self.data()?.ciphertext_blob.clone())
    }

    /// `getEncryptionAlgorithm()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_encryption_algorithm(&self) -> Result<Option<String>> {
        Ok(self.data()?.encryption_algorithm.clone())
    }

    /// `getKeyId()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_key_id(&self) -> Result<Option<String>> {
        Ok(self.data()?.key_id.clone())
    }
}
