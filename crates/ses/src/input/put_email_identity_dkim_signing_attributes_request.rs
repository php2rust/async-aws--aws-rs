//! The input of `PutEmailIdentityDkimSigningAttributes`.
//!
//! Upstream: async-aws/ses src/Input/PutEmailIdentityDkimSigningAttributesRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload::{self, Enum};
use php2rs_async_aws_core::request::{Request, json_body};
use php2rs_async_aws_core::stream;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::enums::dkim_signing_attributes_origin;
use crate::value_object::DkimSigningAttributes;

/// `PutEmailIdentityDkimSigningAttributesRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PutEmailIdentityDkimSigningAttributesRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `EmailIdentity`.
    pub email_identity: Option<String>,
    /// `SigningAttributesOrigin`.
    pub signing_attributes_origin: Option<String>,
    /// `SigningAttributes`.
    pub signing_attributes: Option<DkimSigningAttributes>,
}

impl PutEmailIdentityDkimSigningAttributesRequest {
    const CLASS: &'static str =
        "AsyncAws\\Ses\\Input\\PutEmailIdentityDkimSigningAttributesRequest";

    fn request_body(&self) -> Result<PhpArray> {
        let mut body = PhpArray::new();
        let value = payload::required(
            self.signing_attributes_origin.as_deref(),
            "SigningAttributesOrigin",
            Self::CLASS,
        )?;
        body.insert(
            Key::from("SigningAttributesOrigin"),
            payload::enumeration(
                value,
                "SigningAttributesOrigin",
                Self::CLASS,
                Enum {
                    name: "DkimSigningAttributesOrigin",
                    exists: dkim_signing_attributes_origin::exists,
                },
            )?,
        );
        if let Some(value) = &self.signing_attributes {
            body.insert(
                Key::from("SigningAttributes"),
                value.request_body().map(Value::Array)?,
            );
        }
        Ok(body)
    }
}

impl Input for PutEmailIdentityDkimSigningAttributesRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let email_identity =
            payload::required(self.email_identity.as_deref(), "EmailIdentity", Self::CLASS)?;
        let body = json_body(&self.request_body()?)?;
        Ok(Request::new(
            "PUT",
            format!(
                "/v2/email/identities/{}/dkim/signing",
                payload::rawurlencode(email_identity)
            ),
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
