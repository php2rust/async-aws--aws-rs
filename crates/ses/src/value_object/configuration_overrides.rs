//! `ConfigurationOverrides`.
//!
//! Upstream: async-aws/ses src/ValueObject/ConfigurationOverrides.php

use php2rs_async_aws_core::exception::Result;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::TrackingConfigurationOverrides;

/// `ConfigurationOverrides`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfigurationOverrides {
    /// `Tracking`.
    pub tracking: Option<TrackingConfigurationOverrides>,
}

impl ConfigurationOverrides {
    /// `getTracking()`.
    #[must_use]
    pub const fn get_tracking(&self) -> Option<&TrackingConfigurationOverrides> {
        self.tracking.as_ref()
    }

    /// `requestBody()`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgument` for a name that an enum does not know.
    pub fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        if let Some(value) = &self.tracking {
            body.insert(
                Key::from("Tracking"),
                value.request_body().map(Value::Array)?,
            );
        }
        Ok(body)
    }
}
