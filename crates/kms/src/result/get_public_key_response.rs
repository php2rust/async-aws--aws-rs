//! The result of `GetPublicKey`.
//!
//! Upstream: async-aws/kms src/Result/GetPublicKeyResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::{json, result_type};

use crate::enums::{
    customer_master_key_spec, encryption_algorithm_spec, key_agreement_algorithm_spec, key_spec,
    key_usage_type, signing_algorithm_spec,
};

/// The fields of `GetPublicKeyResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetPublicKeyData {
    /// `KeyId`.
    pub key_id: Option<String>,
    /// `PublicKey`.
    pub public_key: Option<Vec<u8>>,
    /// `CustomerMasterKeySpec`.
    pub customer_master_key_spec: Option<String>,
    /// `KeySpec`.
    pub key_spec: Option<String>,
    /// `KeyUsage`.
    pub key_usage: Option<String>,
    /// `EncryptionAlgorithms`.
    pub encryption_algorithms: Vec<String>,
    /// `SigningAlgorithms`.
    pub signing_algorithms: Vec<String>,
    /// `KeyAgreementAlgorithms`.
    pub key_agreement_algorithms: Vec<String>,
}

/// `GetPublicKeyResponse`.
#[derive(Debug)]
pub struct GetPublicKeyResponse(LazyResult<GetPublicKeyData>);

result_type!(
    GetPublicKeyResponse,
    GetPublicKeyData,
    "AsyncAws\\Kms\\Result\\GetPublicKeyResponse"
);

impl GetPublicKeyResponse {
    fn data(&self) -> Result<&GetPublicKeyData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(GetPublicKeyData {
                key_id: json::string(&data, "KeyId"),
                public_key: json::bytes(&data, "PublicKey"),
                customer_master_key_spec: json::enumeration(
                    &data,
                    "CustomerMasterKeySpec",
                    customer_master_key_spec::exists,
                ),
                key_spec: json::enumeration(&data, "KeySpec", key_spec::exists),
                key_usage: json::enumeration(&data, "KeyUsage", key_usage_type::exists),
                encryption_algorithms: json::filled(&data, "EncryptionAlgorithms").map_or_default(
                    |list| json::enumerations(list, encryption_algorithm_spec::exists),
                ),
                signing_algorithms: json::filled(&data, "SigningAlgorithms").map_or_default(
                    |list| json::enumerations(list, signing_algorithm_spec::exists),
                ),
                key_agreement_algorithms: json::filled(&data, "KeyAgreementAlgorithms")
                    .map_or_default(|list| {
                        json::enumerations(list, key_agreement_algorithm_spec::exists)
                    }),
            })
        })
    }

    /// `getCustomerMasterKeySpec()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_customer_master_key_spec(&self) -> Result<Option<String>> {
        Ok(self.data()?.customer_master_key_spec.clone())
    }

    /// `getEncryptionAlgorithms()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_encryption_algorithms(&self) -> Result<Vec<String>> {
        Ok(self.data()?.encryption_algorithms.clone())
    }

    /// `getKeyAgreementAlgorithms()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_key_agreement_algorithms(&self) -> Result<Vec<String>> {
        Ok(self.data()?.key_agreement_algorithms.clone())
    }

    /// `getKeyId()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_key_id(&self) -> Result<Option<String>> {
        Ok(self.data()?.key_id.clone())
    }

    /// `getKeySpec()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_key_spec(&self) -> Result<Option<String>> {
        Ok(self.data()?.key_spec.clone())
    }

    /// `getKeyUsage()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_key_usage(&self) -> Result<Option<String>> {
        Ok(self.data()?.key_usage.clone())
    }

    /// `getPublicKey()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_public_key(&self) -> Result<Option<Vec<u8>>> {
        Ok(self.data()?.public_key.clone())
    }

    /// `getSigningAlgorithms()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_signing_algorithms(&self) -> Result<Vec<String>> {
        Ok(self.data()?.signing_algorithms.clone())
    }
}
