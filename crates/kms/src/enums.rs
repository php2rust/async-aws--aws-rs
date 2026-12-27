//! The KMS enums: the names an input accepts, and `UNKNOWN_TO_SDK` for a
//! name a result does not know. Upstream's `Enum\` namespace (`enum` is a
//! Rust keyword).
//!
//! Upstream: async-aws/kms src/Enum/CustomerMasterKeySpec.php src/Enum/DataKeySpec.php src/Enum/DryRunModifierType.php src/Enum/EncryptionAlgorithmSpec.php src/Enum/ExpirationModelType.php src/Enum/KeyAgreementAlgorithmSpec.php src/Enum/KeyEncryptionMechanism.php src/Enum/KeyManagerType.php src/Enum/KeySpec.php src/Enum/KeyState.php src/Enum/KeyUsageType.php src/Enum/MacAlgorithmSpec.php src/Enum/MessageType.php src/Enum/MultiRegionKeyType.php src/Enum/OriginType.php src/Enum/SigningAlgorithmSpec.php

/// `CustomerMasterKeySpec`.
pub mod customer_master_key_spec {
    /// `ECC_NIST_P256`.
    pub const ECC_NIST_P256: &str = "ECC_NIST_P256";
    /// `ECC_NIST_P384`.
    pub const ECC_NIST_P384: &str = "ECC_NIST_P384";
    /// `ECC_NIST_P521`.
    pub const ECC_NIST_P521: &str = "ECC_NIST_P521";
    /// `ECC_SECG_P256K1`.
    pub const ECC_SECG_P256K1: &str = "ECC_SECG_P256K1";
    /// `HMAC_224`.
    pub const HMAC_224: &str = "HMAC_224";
    /// `HMAC_256`.
    pub const HMAC_256: &str = "HMAC_256";
    /// `HMAC_384`.
    pub const HMAC_384: &str = "HMAC_384";
    /// `HMAC_512`.
    pub const HMAC_512: &str = "HMAC_512";
    /// `RSA_2048`.
    pub const RSA_2048: &str = "RSA_2048";
    /// `RSA_3072`.
    pub const RSA_3072: &str = "RSA_3072";
    /// `RSA_4096`.
    pub const RSA_4096: &str = "RSA_4096";
    /// `SM2`.
    pub const SM2: &str = "SM2";
    /// `SYMMETRIC_DEFAULT`.
    pub const SYMMETRIC_DEFAULT: &str = "SYMMETRIC_DEFAULT";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            ECC_NIST_P256,
            ECC_NIST_P384,
            ECC_NIST_P521,
            ECC_SECG_P256K1,
            HMAC_224,
            HMAC_256,
            HMAC_384,
            HMAC_512,
            RSA_2048,
            RSA_3072,
            RSA_4096,
            SM2,
            SYMMETRIC_DEFAULT,
        ]
        .contains(&value)
    }
}

/// `DataKeySpec`.
pub mod data_key_spec {
    /// `AES_128`.
    pub const AES_128: &str = "AES_128";
    /// `AES_256`.
    pub const AES_256: &str = "AES_256";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [AES_128, AES_256].contains(&value)
    }
}

/// `DryRunModifierType`.
pub mod dry_run_modifier_type {
    /// `IGNORE_CIPHERTEXT`.
    pub const IGNORE_CIPHERTEXT: &str = "IGNORE_CIPHERTEXT";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [IGNORE_CIPHERTEXT].contains(&value)
    }
}

/// `EncryptionAlgorithmSpec`.
pub mod encryption_algorithm_spec {
    /// `RSAES_OAEP_SHA_1`.
    pub const RSAES_OAEP_SHA_1: &str = "RSAES_OAEP_SHA_1";
    /// `RSAES_OAEP_SHA_256`.
    pub const RSAES_OAEP_SHA_256: &str = "RSAES_OAEP_SHA_256";
    /// `SM2PKE`.
    pub const SM2PKE: &str = "SM2PKE";
    /// `SYMMETRIC_DEFAULT`.
    pub const SYMMETRIC_DEFAULT: &str = "SYMMETRIC_DEFAULT";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            RSAES_OAEP_SHA_1,
            RSAES_OAEP_SHA_256,
            SM2PKE,
            SYMMETRIC_DEFAULT,
        ]
        .contains(&value)
    }
}

/// `ExpirationModelType`.
pub mod expiration_model_type {
    /// `KEY_MATERIAL_DOES_NOT_EXPIRE`.
    pub const KEY_MATERIAL_DOES_NOT_EXPIRE: &str = "KEY_MATERIAL_DOES_NOT_EXPIRE";
    /// `KEY_MATERIAL_EXPIRES`.
    pub const KEY_MATERIAL_EXPIRES: &str = "KEY_MATERIAL_EXPIRES";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [KEY_MATERIAL_DOES_NOT_EXPIRE, KEY_MATERIAL_EXPIRES].contains(&value)
    }
}

/// `KeyAgreementAlgorithmSpec`.
pub mod key_agreement_algorithm_spec {
    /// `ECDH`.
    pub const ECDH: &str = "ECDH";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [ECDH].contains(&value)
    }
}

/// `KeyEncryptionMechanism`.
pub mod key_encryption_mechanism {
    /// `RSAES_OAEP_SHA_256`.
    pub const RSAES_OAEP_SHA_256: &str = "RSAES_OAEP_SHA_256";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [RSAES_OAEP_SHA_256].contains(&value)
    }
}

/// `KeyManagerType`.
pub mod key_manager_type {
    /// `AWS`.
    pub const AWS: &str = "AWS";
    /// `CUSTOMER`.
    pub const CUSTOMER: &str = "CUSTOMER";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [AWS, CUSTOMER].contains(&value)
    }
}

/// `KeySpec`.
pub mod key_spec {
    /// `ECC_NIST_EDWARDS25519`.
    pub const ECC_NIST_EDWARDS25519: &str = "ECC_NIST_EDWARDS25519";
    /// `ECC_NIST_P256`.
    pub const ECC_NIST_P256: &str = "ECC_NIST_P256";
    /// `ECC_NIST_P384`.
    pub const ECC_NIST_P384: &str = "ECC_NIST_P384";
    /// `ECC_NIST_P521`.
    pub const ECC_NIST_P521: &str = "ECC_NIST_P521";
    /// `ECC_SECG_P256K1`.
    pub const ECC_SECG_P256K1: &str = "ECC_SECG_P256K1";
    /// `HMAC_224`.
    pub const HMAC_224: &str = "HMAC_224";
    /// `HMAC_256`.
    pub const HMAC_256: &str = "HMAC_256";
    /// `HMAC_384`.
    pub const HMAC_384: &str = "HMAC_384";
    /// `HMAC_512`.
    pub const HMAC_512: &str = "HMAC_512";
    /// `ML_DSA_44`.
    pub const ML_DSA_44: &str = "ML_DSA_44";
    /// `ML_DSA_65`.
    pub const ML_DSA_65: &str = "ML_DSA_65";
    /// `ML_DSA_87`.
    pub const ML_DSA_87: &str = "ML_DSA_87";
    /// `RSA_2048`.
    pub const RSA_2048: &str = "RSA_2048";
    /// `RSA_3072`.
    pub const RSA_3072: &str = "RSA_3072";
    /// `RSA_4096`.
    pub const RSA_4096: &str = "RSA_4096";
    /// `SM2`.
    pub const SM2: &str = "SM2";
    /// `SYMMETRIC_DEFAULT`.
    pub const SYMMETRIC_DEFAULT: &str = "SYMMETRIC_DEFAULT";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            ECC_NIST_EDWARDS25519,
            ECC_NIST_P256,
            ECC_NIST_P384,
            ECC_NIST_P521,
            ECC_SECG_P256K1,
            HMAC_224,
            HMAC_256,
            HMAC_384,
            HMAC_512,
            ML_DSA_44,
            ML_DSA_65,
            ML_DSA_87,
            RSA_2048,
            RSA_3072,
            RSA_4096,
            SM2,
            SYMMETRIC_DEFAULT,
        ]
        .contains(&value)
    }
}

/// `KeyState`.
pub mod key_state {
    /// `Creating`.
    pub const CREATING: &str = "Creating";
    /// `Disabled`.
    pub const DISABLED: &str = "Disabled";
    /// `Enabled`.
    pub const ENABLED: &str = "Enabled";
    /// `PendingDeletion`.
    pub const PENDING_DELETION: &str = "PendingDeletion";
    /// `PendingImport`.
    pub const PENDING_IMPORT: &str = "PendingImport";
    /// `PendingReplicaDeletion`.
    pub const PENDING_REPLICA_DELETION: &str = "PendingReplicaDeletion";
    /// `Unavailable`.
    pub const UNAVAILABLE: &str = "Unavailable";
    /// `Updating`.
    pub const UPDATING: &str = "Updating";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            CREATING,
            DISABLED,
            ENABLED,
            PENDING_DELETION,
            PENDING_IMPORT,
            PENDING_REPLICA_DELETION,
            UNAVAILABLE,
            UPDATING,
        ]
        .contains(&value)
    }
}

/// `KeyUsageType`.
pub mod key_usage_type {
    /// `ENCRYPT_DECRYPT`.
    pub const ENCRYPT_DECRYPT: &str = "ENCRYPT_DECRYPT";
    /// `GENERATE_VERIFY_MAC`.
    pub const GENERATE_VERIFY_MAC: &str = "GENERATE_VERIFY_MAC";
    /// `KEY_AGREEMENT`.
    pub const KEY_AGREEMENT: &str = "KEY_AGREEMENT";
    /// `SIGN_VERIFY`.
    pub const SIGN_VERIFY: &str = "SIGN_VERIFY";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            ENCRYPT_DECRYPT,
            GENERATE_VERIFY_MAC,
            KEY_AGREEMENT,
            SIGN_VERIFY,
        ]
        .contains(&value)
    }
}

/// `MacAlgorithmSpec`.
pub mod mac_algorithm_spec {
    /// `HMAC_SHA_224`.
    pub const HMAC_SHA_224: &str = "HMAC_SHA_224";
    /// `HMAC_SHA_256`.
    pub const HMAC_SHA_256: &str = "HMAC_SHA_256";
    /// `HMAC_SHA_384`.
    pub const HMAC_SHA_384: &str = "HMAC_SHA_384";
    /// `HMAC_SHA_512`.
    pub const HMAC_SHA_512: &str = "HMAC_SHA_512";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [HMAC_SHA_224, HMAC_SHA_256, HMAC_SHA_384, HMAC_SHA_512].contains(&value)
    }
}

/// `MessageType`.
pub mod message_type {
    /// `DIGEST`.
    pub const DIGEST: &str = "DIGEST";
    /// `EXTERNAL_MU`.
    pub const EXTERNAL_MU: &str = "EXTERNAL_MU";
    /// `RAW`.
    pub const RAW: &str = "RAW";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [DIGEST, EXTERNAL_MU, RAW].contains(&value)
    }
}

/// `MultiRegionKeyType`.
pub mod multi_region_key_type {
    /// `PRIMARY`.
    pub const PRIMARY: &str = "PRIMARY";
    /// `REPLICA`.
    pub const REPLICA: &str = "REPLICA";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [PRIMARY, REPLICA].contains(&value)
    }
}

/// `OriginType`.
pub mod origin_type {
    /// `AWS_CLOUDHSM`.
    pub const AWS_CLOUDHSM: &str = "AWS_CLOUDHSM";
    /// `AWS_KMS`.
    pub const AWS_KMS: &str = "AWS_KMS";
    /// `EXTERNAL`.
    pub const EXTERNAL: &str = "EXTERNAL";
    /// `EXTERNAL_KEY_STORE`.
    pub const EXTERNAL_KEY_STORE: &str = "EXTERNAL_KEY_STORE";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [AWS_CLOUDHSM, AWS_KMS, EXTERNAL, EXTERNAL_KEY_STORE].contains(&value)
    }
}

/// `SigningAlgorithmSpec`.
pub mod signing_algorithm_spec {
    /// `ECDSA_SHA_256`.
    pub const ECDSA_SHA_256: &str = "ECDSA_SHA_256";
    /// `ECDSA_SHA_384`.
    pub const ECDSA_SHA_384: &str = "ECDSA_SHA_384";
    /// `ECDSA_SHA_512`.
    pub const ECDSA_SHA_512: &str = "ECDSA_SHA_512";
    /// `ED25519_PH_SHA_512`.
    pub const ED25519_PH_SHA_512: &str = "ED25519_PH_SHA_512";
    /// `ED25519_SHA_512`.
    pub const ED25519_SHA_512: &str = "ED25519_SHA_512";
    /// `ML_DSA_SHAKE_256`.
    pub const ML_DSA_SHAKE_256: &str = "ML_DSA_SHAKE_256";
    /// `RSASSA_PKCS1_V1_5_SHA_256`.
    pub const RSASSA_PKCS1_V1_5_SHA_256: &str = "RSASSA_PKCS1_V1_5_SHA_256";
    /// `RSASSA_PKCS1_V1_5_SHA_384`.
    pub const RSASSA_PKCS1_V1_5_SHA_384: &str = "RSASSA_PKCS1_V1_5_SHA_384";
    /// `RSASSA_PKCS1_V1_5_SHA_512`.
    pub const RSASSA_PKCS1_V1_5_SHA_512: &str = "RSASSA_PKCS1_V1_5_SHA_512";
    /// `RSASSA_PSS_SHA_256`.
    pub const RSASSA_PSS_SHA_256: &str = "RSASSA_PSS_SHA_256";
    /// `RSASSA_PSS_SHA_384`.
    pub const RSASSA_PSS_SHA_384: &str = "RSASSA_PSS_SHA_384";
    /// `RSASSA_PSS_SHA_512`.
    pub const RSASSA_PSS_SHA_512: &str = "RSASSA_PSS_SHA_512";
    /// `SM2DSA`.
    pub const SM2DSA: &str = "SM2DSA";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            ECDSA_SHA_256,
            ECDSA_SHA_384,
            ECDSA_SHA_512,
            ED25519_PH_SHA_512,
            ED25519_SHA_512,
            ML_DSA_SHAKE_256,
            RSASSA_PKCS1_V1_5_SHA_256,
            RSASSA_PKCS1_V1_5_SHA_384,
            RSASSA_PKCS1_V1_5_SHA_512,
            RSASSA_PSS_SHA_256,
            RSASSA_PSS_SHA_384,
            RSASSA_PSS_SHA_512,
            SM2DSA,
        ]
        .contains(&value)
    }
}
