//! The result of `GenerateDataKey`.
//!
//! Upstream: async-aws/kms src/Result/GenerateDataKeyResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::{json, result_type};

/// The fields of `GenerateDataKeyResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GenerateDataKeyData {
    /// `CiphertextBlob`.
    pub ciphertext_blob: Option<Vec<u8>>,
    /// `Plaintext`.
    pub plaintext: Option<Vec<u8>>,
    /// `KeyId`.
    pub key_id: Option<String>,
    /// `CiphertextForRecipient`.
    pub ciphertext_for_recipient: Option<Vec<u8>>,
    /// `KeyMaterialId`.
    pub key_material_id: Option<String>,
}

/// `GenerateDataKeyResponse`.
#[derive(Debug)]
pub struct GenerateDataKeyResponse(LazyResult<GenerateDataKeyData>);

result_type!(
    GenerateDataKeyResponse,
    GenerateDataKeyData,
    "AsyncAws\\Kms\\Result\\GenerateDataKeyResponse"
);

impl GenerateDataKeyResponse {
    fn data(&self) -> Result<&GenerateDataKeyData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(GenerateDataKeyData {
                ciphertext_blob: json::bytes(&data, "CiphertextBlob"),
                plaintext: json::bytes(&data, "Plaintext"),
                key_id: json::string(&data, "KeyId"),
                ciphertext_for_recipient: json::bytes(&data, "CiphertextForRecipient"),
                key_material_id: json::string(&data, "KeyMaterialId"),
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

    /// `getCiphertextForRecipient()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_ciphertext_for_recipient(&self) -> Result<Option<Vec<u8>>> {
        Ok(self.data()?.ciphertext_for_recipient.clone())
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
