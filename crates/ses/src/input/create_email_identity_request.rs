//! The input of `CreateEmailIdentity`.
//!
//! Upstream: async-aws/ses src/Input/CreateEmailIdentityRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::{Request, json_body};
use php2rs_async_aws_core::stream;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::value_object::{DkimSigningAttributes, Tag};

/// `CreateEmailIdentityRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateEmailIdentityRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `EmailIdentity`.
    pub email_identity: Option<String>,
    /// `Tags`.
    pub tags: Option<Vec<Tag>>,
    /// `DkimSigningAttributes`.
    pub dkim_signing_attributes: Option<DkimSigningAttributes>,
    /// `ConfigurationSetName`.
    pub configuration_set_name: Option<String>,
}

impl CreateEmailIdentityRequest {
    const CLASS: &'static str = "AsyncAws\\Ses\\Input\\CreateEmailIdentityRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value =
            payload::required(self.email_identity.as_deref(), "EmailIdentity", Self::CLASS)?;
        body.insert(Key::from("EmailIdentity"), Value::from(value));
        if let Some(value) = &self.tags {
            body.insert(
                Key::from("Tags"),
                payload::list_of(value, |value| Value::Array(value.request_body())),
            );
        }
        if let Some(value) = &self.dkim_signing_attributes {
            body.insert(
                Key::from("DkimSigningAttributes"),
                value.request_body().map(Value::Array)?,
            );
        }
        if let Some(value) = &self.configuration_set_name {
            body.insert(
                Key::from("ConfigurationSetName"),
                Value::from(value.as_str()),
            );
        }
        Ok(body)
    }
}

impl Input for CreateEmailIdentityRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let body = json_body(&self.request_body()?)?;
        Ok(Request::new(
            "POST",
            "/v2/email/identities",
            Vec::new(),
            vec![
                ("Content-Type".to_owned(), "application/json".to_owned()),
                ("Accept".to_owned(), "application/json".to_owned()),
            ],
            stream::create(Some(body.as_bytes())),
            "",
        ))
    }
}
