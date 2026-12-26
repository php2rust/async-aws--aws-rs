//! The input of `CreatePlatformEndpoint`.
//!
//! Upstream: async-aws/sns src/Input/CreatePlatformEndpointInput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::Request;
use php2rs_compatibility_tools::value::{PhpArray, Value};

/// `CreatePlatformEndpointInput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreatePlatformEndpointInput {
    /// `@region`.
    pub region: Option<String>,
    /// `PlatformApplicationArn`.
    pub platform_application_arn: Option<String>,
    /// `Token`.
    pub token: Option<String>,
    /// `CustomUserData`.
    pub custom_user_data: Option<String>,
    /// `Attributes`.
    pub attributes: Option<Vec<(String, String)>>,
}

impl CreatePlatformEndpointInput {
    const CLASS: &'static str = "AsyncAws\\Sns\\Input\\CreatePlatformEndpointInput";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(
            self.platform_application_arn.as_deref(),
            "PlatformApplicationArn",
            Self::CLASS,
        )?;
        body.insert("PlatformApplicationArn", Value::from(value));
        let value = payload::required(self.token.as_deref(), "Token", Self::CLASS)?;
        body.insert("Token", Value::from(value));
        if let Some(value) = &self.custom_user_data {
            body.insert("CustomUserData", Value::from(value.as_str()));
        }
        if let Some(value) = &self.attributes {
            payload::query_map(&mut body, "Attributes", value);
        }
        Ok(body)
    }
}

impl Input for CreatePlatformEndpointInput {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        Ok(payload::query_request(
            "CreatePlatformEndpoint",
            "2010-03-31",
            &self.request_body()?,
        ))
    }
}
