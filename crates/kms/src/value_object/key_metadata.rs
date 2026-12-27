//! `KeyMetadata`.
//!
//! Upstream: async-aws/kms src/ValueObject/KeyMetadata.php

use php2rs_compatibility_tools::date::DateTimeImmutable;

use super::{MultiRegionConfiguration, XksKeyConfigurationType};

/// `KeyMetadata`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyMetadata {
    /// `AWSAccountId`.
    pub aws_account_id: Option<String>,
    /// `KeyId`.
    pub key_id: String,
    /// `Arn`.
    pub arn: Option<String>,
    /// `CreationDate`.
    pub creation_date: Option<DateTimeImmutable>,
    /// `Enabled`.
    pub enabled: Option<bool>,
    /// `Description`.
    pub description: Option<String>,
    /// `KeyUsage`.
    pub key_usage: Option<String>,
    /// `KeyState`.
    pub key_state: Option<String>,
    /// `DeletionDate`.
    pub deletion_date: Option<DateTimeImmutable>,
    /// `ValidTo`.
    pub valid_to: Option<DateTimeImmutable>,
    /// `Origin`.
    pub origin: Option<String>,
    /// `CustomKeyStoreId`.
    pub custom_key_store_id: Option<String>,
    /// `CloudHsmClusterId`.
    pub cloud_hsm_cluster_id: Option<String>,
    /// `ExpirationModel`.
    pub expiration_model: Option<String>,
    /// `KeyManager`.
    pub key_manager: Option<String>,
    /// `CustomerMasterKeySpec`.
    pub customer_master_key_spec: Option<String>,
    /// `KeySpec`.
    pub key_spec: Option<String>,
    /// `EncryptionAlgorithms`.
    pub encryption_algorithms: Option<Vec<String>>,
    /// `SigningAlgorithms`.
    pub signing_algorithms: Option<Vec<String>>,
    /// `KeyAgreementAlgorithms`.
    pub key_agreement_algorithms: Option<Vec<String>>,
    /// `MultiRegion`.
    pub multi_region: Option<bool>,
    /// `MultiRegionConfiguration`.
    pub multi_region_configuration: Option<MultiRegionConfiguration>,
    /// `PendingDeletionWindowInDays`.
    pub pending_deletion_window_in_days: Option<i64>,
    /// `MacAlgorithms`.
    pub mac_algorithms: Option<Vec<String>>,
    /// `XksKeyConfiguration`.
    pub xks_key_configuration: Option<XksKeyConfigurationType>,
    /// `CurrentKeyMaterialId`.
    pub current_key_material_id: Option<String>,
}

impl KeyMetadata {
    /// `getArn()`.
    #[must_use]
    pub fn get_arn(&self) -> Option<&str> {
        self.arn.as_deref()
    }

    /// `getAWSAccountId()`.
    #[must_use]
    pub fn get_aws_account_id(&self) -> Option<&str> {
        self.aws_account_id.as_deref()
    }

    /// `getCloudHsmClusterId()`.
    #[must_use]
    pub fn get_cloud_hsm_cluster_id(&self) -> Option<&str> {
        self.cloud_hsm_cluster_id.as_deref()
    }

    /// `getCreationDate()`.
    #[must_use]
    pub const fn get_creation_date(&self) -> Option<&DateTimeImmutable> {
        self.creation_date.as_ref()
    }

    /// `getCurrentKeyMaterialId()`.
    #[must_use]
    pub fn get_current_key_material_id(&self) -> Option<&str> {
        self.current_key_material_id.as_deref()
    }

    /// `getCustomKeyStoreId()`.
    #[must_use]
    pub fn get_custom_key_store_id(&self) -> Option<&str> {
        self.custom_key_store_id.as_deref()
    }

    /// `getCustomerMasterKeySpec()`.
    #[must_use]
    pub fn get_customer_master_key_spec(&self) -> Option<&str> {
        self.customer_master_key_spec.as_deref()
    }

    /// `getDeletionDate()`.
    #[must_use]
    pub const fn get_deletion_date(&self) -> Option<&DateTimeImmutable> {
        self.deletion_date.as_ref()
    }

    /// `getDescription()`.
    #[must_use]
    pub fn get_description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// `getEnabled()`.
    #[must_use]
    pub const fn get_enabled(&self) -> Option<bool> {
        self.enabled
    }

    /// `getEncryptionAlgorithms()`.
    #[must_use]
    pub fn get_encryption_algorithms(&self) -> &[String] {
        self.encryption_algorithms.as_deref().unwrap_or_default()
    }

    /// `getExpirationModel()`.
    #[must_use]
    pub fn get_expiration_model(&self) -> Option<&str> {
        self.expiration_model.as_deref()
    }

    /// `getKeyAgreementAlgorithms()`.
    #[must_use]
    pub fn get_key_agreement_algorithms(&self) -> &[String] {
        self.key_agreement_algorithms.as_deref().unwrap_or_default()
    }

    /// `getKeyId()`.
    #[must_use]
    pub fn get_key_id(&self) -> &str {
        &self.key_id
    }

    /// `getKeyManager()`.
    #[must_use]
    pub fn get_key_manager(&self) -> Option<&str> {
        self.key_manager.as_deref()
    }

    /// `getKeySpec()`.
    #[must_use]
    pub fn get_key_spec(&self) -> Option<&str> {
        self.key_spec.as_deref()
    }

    /// `getKeyState()`.
    #[must_use]
    pub fn get_key_state(&self) -> Option<&str> {
        self.key_state.as_deref()
    }

    /// `getKeyUsage()`.
    #[must_use]
    pub fn get_key_usage(&self) -> Option<&str> {
        self.key_usage.as_deref()
    }

    /// `getMacAlgorithms()`.
    #[must_use]
    pub fn get_mac_algorithms(&self) -> &[String] {
        self.mac_algorithms.as_deref().unwrap_or_default()
    }

    /// `getMultiRegion()`.
    #[must_use]
    pub const fn get_multi_region(&self) -> Option<bool> {
        self.multi_region
    }

    /// `getMultiRegionConfiguration()`.
    #[must_use]
    pub const fn get_multi_region_configuration(&self) -> Option<&MultiRegionConfiguration> {
        self.multi_region_configuration.as_ref()
    }

    /// `getOrigin()`.
    #[must_use]
    pub fn get_origin(&self) -> Option<&str> {
        self.origin.as_deref()
    }

    /// `getPendingDeletionWindowInDays()`.
    #[must_use]
    pub const fn get_pending_deletion_window_in_days(&self) -> Option<i64> {
        self.pending_deletion_window_in_days
    }

    /// `getSigningAlgorithms()`.
    #[must_use]
    pub fn get_signing_algorithms(&self) -> &[String] {
        self.signing_algorithms.as_deref().unwrap_or_default()
    }

    /// `getValidTo()`.
    #[must_use]
    pub const fn get_valid_to(&self) -> Option<&DateTimeImmutable> {
        self.valid_to.as_ref()
    }

    /// `getXksKeyConfiguration()`.
    #[must_use]
    pub const fn get_xks_key_configuration(&self) -> Option<&XksKeyConfigurationType> {
        self.xks_key_configuration.as_ref()
    }
}
