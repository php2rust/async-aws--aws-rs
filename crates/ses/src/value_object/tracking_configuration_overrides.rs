//! `TrackingConfigurationOverrides`.
//!
//! Upstream: async-aws/ses src/ValueObject/TrackingConfigurationOverrides.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_compatibility_tools::value::{Key, PhpArray};

use crate::enums::feature_status;

/// `TrackingConfigurationOverrides`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrackingConfigurationOverrides {
    /// `OpenTrackingEnabled`.
    pub open_tracking_enabled: Option<String>,
    /// `ClickTrackingEnabled`.
    pub click_tracking_enabled: Option<String>,
}

impl TrackingConfigurationOverrides {
    const CLASS: &'static str = "AsyncAws\\Ses\\ValueObject\\TrackingConfigurationOverrides";

    /// `getClickTrackingEnabled()`.
    #[must_use]
    pub fn get_click_tracking_enabled(&self) -> Option<&str> {
        self.click_tracking_enabled.as_deref()
    }

    /// `getOpenTrackingEnabled()`.
    #[must_use]
    pub fn get_open_tracking_enabled(&self) -> Option<&str> {
        self.open_tracking_enabled.as_deref()
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.open_tracking_enabled {
            body.insert(
                Key::from("OpenTrackingEnabled"),
                payload::enumeration(
                    value,
                    "OpenTrackingEnabled",
                    Self::CLASS,
                    Enum {
                        name: "FeatureStatus",
                        exists: feature_status::exists,
                    },
                )?,
            );
        }
        if let Some(value) = &self.click_tracking_enabled {
            body.insert(
                Key::from("ClickTrackingEnabled"),
                payload::enumeration(
                    value,
                    "ClickTrackingEnabled",
                    Self::CLASS,
                    Enum {
                        name: "FeatureStatus",
                        exists: feature_status::exists,
                    },
                )?,
            );
        }
        Ok(body)
    }
}
