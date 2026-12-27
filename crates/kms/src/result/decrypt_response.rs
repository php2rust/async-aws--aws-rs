//! The result of `Decrypt`.
//!
//! Upstream: async-aws/kms src/Result/DecryptResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::{json, result_type};

use crate::enums::encryption_algorithm_spec;

/// The fields of `DecryptResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DecryptData {
    /// `KeyId`.
    pub key_id: Option<String>,
    /// `Plaintext`.
    pub plaintext: Option<Vec<u8>>,
    /// `EncryptionAlgorithm`.
    pub encryption_algorithm: Option<String>,
    /// `CiphertextForRecipient`.
    pub ciphertext_for_recipient: Option<Vec<u8>>,
    /// `KeyMaterialId`.
    pub key_material_id: Option<String>,
}

/// `DecryptResponse`.
#[derive(Debug)]
pub struct DecryptResponse(LazyResult<DecryptData>);

result_type!(
    DecryptResponse,
    DecryptData,
    "AsyncAws\\Kms\\Result\\DecryptResponse"
);

impl DecryptResponse {
    fn data(&self) -> Result<&DecryptData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(DecryptData {
                key_id: json::string(&data, "KeyId"),
                plaintext: json::bytes(&data, "Plaintext"),
                encryption_algorithm: json::enumeration(
                    &data,
                    "EncryptionAlgorithm",
                    encryption_algorithm_spec::exists,
                ),
                ciphertext_for_recipient: json::bytes(&data, "CiphertextForRecipient"),
                key_material_id: json::string(&data, "KeyMaterialId"),
            })
        })
    }

    /// `getCiphertextForRecipient()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_ciphertext_for_recipient(&self) -> Result<Option<Vec<u8>>> {
        Ok(self.data()?.ciphertext_for_recipient.clone())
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

    /// `getKeyMaterialId()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_key_material_id(&self) -> Result<Option<String>> {
        Ok(self.data()?.key_material_id.clone())
    }

    /// `getPlaintext()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_plaintext(&self) -> Result<Option<Vec<u8>>> {
        Ok(self.data()?.plaintext.clone())
    }
}
