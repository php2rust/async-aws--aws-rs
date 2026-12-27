//! The KMS value objects.
//!
//! The required fields of a PHP value object (its constructor throws
//! `Missing required field "X".`) are plain fields here, so that a value
//! cannot be built without them.
//!
//! Upstream: none

mod alias_list_entry;
mod key_metadata;
mod multi_region_configuration;
mod multi_region_key;
mod recipient_info;
mod tag;
mod xks_key_configuration_type;

pub use alias_list_entry::AliasListEntry;
pub use key_metadata::KeyMetadata;
pub use multi_region_configuration::MultiRegionConfiguration;
pub use multi_region_key::MultiRegionKey;
pub use recipient_info::RecipientInfo;
pub use tag::Tag;
pub use xks_key_configuration_type::XksKeyConfigurationType;
