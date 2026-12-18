//! The `DynamoDB` enums: the names an input accepts, and `UNKNOWN_TO_SDK`
//! for a name a result does not know. Upstream's `Enum\` namespace (`enum`
//! is a Rust keyword).
//!
//! Upstream: async-aws/dynamo-db src/Enum/BillingMode.php src/Enum/ComparisonOperator.php src/Enum/ConditionalOperator.php src/Enum/GlobalTableSettingsReplicationMode.php src/Enum/KeyType.php src/Enum/MultiRegionConsistency.php src/Enum/ProjectionType.php src/Enum/ReturnConsumedCapacity.php src/Enum/ReturnItemCollectionMetrics.php src/Enum/ReturnValue.php src/Enum/ReturnValuesOnConditionCheckFailure.php src/Enum/SSEType.php src/Enum/ScalarAttributeType.php src/Enum/StreamViewType.php src/Enum/TableClass.php src/Enum/TableStatus.php

/// `BillingMode`.
pub mod billing_mode {
    /// `PAY_PER_REQUEST`.
    pub const PAY_PER_REQUEST: &str = "PAY_PER_REQUEST";
    /// `PROVISIONED`.
    pub const PROVISIONED: &str = "PROVISIONED";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [PAY_PER_REQUEST, PROVISIONED].contains(&value)
    }
}

/// `ComparisonOperator`.
pub mod comparison_operator {
    /// `BEGINS_WITH`.
    pub const BEGINS_WITH: &str = "BEGINS_WITH";
    /// `BETWEEN`.
    pub const BETWEEN: &str = "BETWEEN";
    /// `CONTAINS`.
    pub const CONTAINS: &str = "CONTAINS";
    /// `EQ`.
    pub const EQ: &str = "EQ";
    /// `GE`.
    pub const GE: &str = "GE";
    /// `GT`.
    pub const GT: &str = "GT";
    /// `IN`.
    pub const IN: &str = "IN";
    /// `LE`.
    pub const LE: &str = "LE";
    /// `LT`.
    pub const LT: &str = "LT";
    /// `NE`.
    pub const NE: &str = "NE";
    /// `NOT_CONTAINS`.
    pub const NOT_CONTAINS: &str = "NOT_CONTAINS";
    /// `NOT_NULL`.
    pub const NOT_NULL: &str = "NOT_NULL";
    /// `NULL`.
    pub const NULL: &str = "NULL";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            BEGINS_WITH,
            BETWEEN,
            CONTAINS,
            EQ,
            GE,
            GT,
            IN,
            LE,
            LT,
            NE,
            NOT_CONTAINS,
            NOT_NULL,
            NULL,
        ]
        .contains(&value)
    }
}

/// `ConditionalOperator`.
pub mod conditional_operator {
    /// `AND`.
    pub const AND: &str = "AND";
    /// `OR`.
    pub const OR: &str = "OR";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [AND, OR].contains(&value)
    }
}

/// `GlobalTableSettingsReplicationMode`.
pub mod global_table_settings_replication_mode {
    /// `DISABLED`.
    pub const DISABLED: &str = "DISABLED";
    /// `ENABLED`.
    pub const ENABLED: &str = "ENABLED";
    /// `ENABLED_WITH_OVERRIDES`.
    pub const ENABLED_WITH_OVERRIDES: &str = "ENABLED_WITH_OVERRIDES";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [DISABLED, ENABLED, ENABLED_WITH_OVERRIDES].contains(&value)
    }
}

/// `KeyType`.
pub mod key_type {
    /// `HASH`.
    pub const HASH: &str = "HASH";
    /// `RANGE`.
    pub const RANGE: &str = "RANGE";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [HASH, RANGE].contains(&value)
    }
}

/// `MultiRegionConsistency`.
pub mod multi_region_consistency {
    /// `EVENTUAL`.
    pub const EVENTUAL: &str = "EVENTUAL";
    /// `STRONG`.
    pub const STRONG: &str = "STRONG";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [EVENTUAL, STRONG].contains(&value)
    }
}

/// `ProjectionType`.
pub mod projection_type {
    /// `ALL`.
    pub const ALL: &str = "ALL";
    /// `INCLUDE`.
    pub const INCLUDE: &str = "INCLUDE";
    /// `KEYS_ONLY`.
    pub const KEYS_ONLY: &str = "KEYS_ONLY";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [ALL, INCLUDE, KEYS_ONLY].contains(&value)
    }
}

/// `ReturnConsumedCapacity`.
pub mod return_consumed_capacity {
    /// `INDEXES`.
    pub const INDEXES: &str = "INDEXES";
    /// `NONE`.
    pub const NONE: &str = "NONE";
    /// `TOTAL`.
    pub const TOTAL: &str = "TOTAL";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [INDEXES, NONE, TOTAL].contains(&value)
    }
}

/// `ReturnItemCollectionMetrics`.
pub mod return_item_collection_metrics {
    /// `NONE`.
    pub const NONE: &str = "NONE";
    /// `SIZE`.
    pub const SIZE: &str = "SIZE";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [NONE, SIZE].contains(&value)
    }
}

/// `ReturnValue`.
pub mod return_value {
    /// `ALL_NEW`.
    pub const ALL_NEW: &str = "ALL_NEW";
    /// `ALL_OLD`.
    pub const ALL_OLD: &str = "ALL_OLD";
    /// `NONE`.
    pub const NONE: &str = "NONE";
    /// `UPDATED_NEW`.
    pub const UPDATED_NEW: &str = "UPDATED_NEW";
    /// `UPDATED_OLD`.
    pub const UPDATED_OLD: &str = "UPDATED_OLD";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [ALL_NEW, ALL_OLD, NONE, UPDATED_NEW, UPDATED_OLD].contains(&value)
    }
}

/// `ReturnValuesOnConditionCheckFailure`.
pub mod return_values_on_condition_check_failure {
    /// `ALL_OLD`.
    pub const ALL_OLD: &str = "ALL_OLD";
    /// `NONE`.
    pub const NONE: &str = "NONE";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [ALL_OLD, NONE].contains(&value)
    }
}

/// `SSEType`.
pub mod sse_type {
    /// `AES256`.
    pub const AES256: &str = "AES256";
    /// `KMS`.
    pub const KMS: &str = "KMS";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [AES256, KMS].contains(&value)
    }
}

/// `ScalarAttributeType`.
pub mod scalar_attribute_type {
    /// `B`.
    pub const B: &str = "B";
    /// `N`.
    pub const N: &str = "N";
    /// `S`.
    pub const S: &str = "S";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [B, N, S].contains(&value)
    }
}

/// `StreamViewType`.
pub mod stream_view_type {
    /// `KEYS_ONLY`.
    pub const KEYS_ONLY: &str = "KEYS_ONLY";
    /// `NEW_AND_OLD_IMAGES`.
    pub const NEW_AND_OLD_IMAGES: &str = "NEW_AND_OLD_IMAGES";
    /// `NEW_IMAGE`.
    pub const NEW_IMAGE: &str = "NEW_IMAGE";
    /// `OLD_IMAGE`.
    pub const OLD_IMAGE: &str = "OLD_IMAGE";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [KEYS_ONLY, NEW_AND_OLD_IMAGES, NEW_IMAGE, OLD_IMAGE].contains(&value)
    }
}

/// `TableClass`.
pub mod table_class {
    /// `STANDARD`.
    pub const STANDARD: &str = "STANDARD";
    /// `STANDARD_INFREQUENT_ACCESS`.
    pub const STANDARD_INFREQUENT_ACCESS: &str = "STANDARD_INFREQUENT_ACCESS";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [STANDARD, STANDARD_INFREQUENT_ACCESS].contains(&value)
    }
}

/// `TableStatus`.
pub mod table_status {
    /// `ACTIVE`.
    pub const ACTIVE: &str = "ACTIVE";
    /// `ARCHIVED`.
    pub const ARCHIVED: &str = "ARCHIVED";
    /// `ARCHIVING`.
    pub const ARCHIVING: &str = "ARCHIVING";
    /// `CREATING`.
    pub const CREATING: &str = "CREATING";
    /// `DELETING`.
    pub const DELETING: &str = "DELETING";
    /// `INACCESSIBLE_ENCRYPTION_CREDENTIALS`.
    pub const INACCESSIBLE_ENCRYPTION_CREDENTIALS: &str = "INACCESSIBLE_ENCRYPTION_CREDENTIALS";
    /// `REPLICATION_NOT_AUTHORIZED`.
    pub const REPLICATION_NOT_AUTHORIZED: &str = "REPLICATION_NOT_AUTHORIZED";
    /// `UPDATING`.
    pub const UPDATING: &str = "UPDATING";
    /// `UNKNOWN_TO_SDK`.
    pub const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

    /// `exists($value)`.
    #[must_use]
    pub fn exists(value: &str) -> bool {
        [
            ACTIVE,
            ARCHIVED,
            ARCHIVING,
            CREATING,
            DELETING,
            INACCESSIBLE_ENCRYPTION_CREDENTIALS,
            REPLICATION_NOT_AUTHORIZED,
            UPDATING,
        ]
        .contains(&value)
    }
}
