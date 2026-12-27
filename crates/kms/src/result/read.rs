//! The value objects of the results, read from a response: what the
//! `populateResult*()` methods that every result class repeats do.
//!
//! Upstream: none

use php2rs_async_aws_core::json;
use php2rs_compatibility_tools::value::PhpArray;

use crate::enums::{
    customer_master_key_spec, encryption_algorithm_spec, expiration_model_type,
    key_agreement_algorithm_spec, key_manager_type, key_spec, key_state, key_usage_type,
    mac_algorithm_spec, multi_region_key_type, origin_type, signing_algorithm_spec,
};
use crate::value_object::{
    AliasListEntry, KeyMetadata, MultiRegionConfiguration, MultiRegionKey, XksKeyConfigurationType,
};

/// `populateResultAliasListEntry()`.
pub(super) fn alias_list_entry(json: &PhpArray) -> AliasListEntry {
    AliasListEntry {
        alias_name: json::string(json, "AliasName"),
        alias_arn: json::string(json, "AliasArn"),
        target_key_id: json::string(json, "TargetKeyId"),
        creation_date: json::date(json, "CreationDate"),
        last_updated_date: json::date(json, "LastUpdatedDate"),
    }
}

/// `populateResultKeyMetadata()`.
pub(super) fn key_metadata(json: &PhpArray) -> KeyMetadata {
    KeyMetadata {
        aws_account_id: json::string(json, "AWSAccountId"),
        key_id: json::string(json, "KeyId").unwrap_or_default(),
        arn: json::string(json, "Arn"),
        creation_date: json::date(json, "CreationDate"),
        enabled: json::boolean(json, "Enabled"),
        description: json::string(json, "Description"),
        key_usage: json::enumeration(json, "KeyUsage", key_usage_type::exists),
        key_state: json::enumeration(json, "KeyState", key_state::exists),
        deletion_date: json::date(json, "DeletionDate"),
        valid_to: json::date(json, "ValidTo"),
        origin: json::enumeration(json, "Origin", origin_type::exists),
        custom_key_store_id: json::string(json, "CustomKeyStoreId"),
        cloud_hsm_cluster_id: json::string(json, "CloudHsmClusterId"),
        expiration_model: json::enumeration(json, "ExpirationModel", expiration_model_type::exists),
        key_manager: json::enumeration(json, "KeyManager", key_manager_type::exists),
        customer_master_key_spec: json::enumeration(
            json,
            "CustomerMasterKeySpec",
            customer_master_key_spec::exists,
        ),
        key_spec: json::enumeration(json, "KeySpec", key_spec::exists),
        encryption_algorithms: json::array(json, "EncryptionAlgorithms")
            .map(|list| json::enumerations(list, encryption_algorithm_spec::exists)),
        signing_algorithms: json::array(json, "SigningAlgorithms")
            .map(|list| json::enumerations(list, signing_algorithm_spec::exists)),
        key_agreement_algorithms: json::array(json, "KeyAgreementAlgorithms")
            .map(|list| json::enumerations(list, key_agreement_algorithm_spec::exists)),
        multi_region: json::boolean(json, "MultiRegion"),
        multi_region_configuration: json::filled(json, "MultiRegionConfiguration")
            .map(multi_region_configuration),
        pending_deletion_window_in_days: json::int(json, "PendingDeletionWindowInDays"),
        mac_algorithms: json::array(json, "MacAlgorithms")
            .map(|list| json::enumerations(list, mac_algorithm_spec::exists)),
        xks_key_configuration: json::filled(json, "XksKeyConfiguration")
            .map(xks_key_configuration_type),
        current_key_material_id: json::string(json, "CurrentKeyMaterialId"),
    }
}

/// `populateResultMultiRegionConfiguration()`.
pub(super) fn multi_region_configuration(json: &PhpArray) -> MultiRegionConfiguration {
    MultiRegionConfiguration {
        multi_region_key_type: json::enumeration(
            json,
            "MultiRegionKeyType",
            multi_region_key_type::exists,
        ),
        primary_key: json::filled(json, "PrimaryKey").map(multi_region_key),
        replica_keys: json::array(json, "ReplicaKeys")
            .map(|list| json::items(list, multi_region_key)),
    }
}

/// `populateResultMultiRegionKey()`.
pub(super) fn multi_region_key(json: &PhpArray) -> MultiRegionKey {
    MultiRegionKey {
        arn: json::string(json, "Arn"),
        region: json::string(json, "Region"),
    }
}

/// `populateResultXksKeyConfigurationType()`.
pub(super) fn xks_key_configuration_type(json: &PhpArray) -> XksKeyConfigurationType {
    XksKeyConfigurationType {
        id: json::string(json, "Id"),
    }
}
