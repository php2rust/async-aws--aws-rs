//! The input of `GetEmailIdentity`.
//!
//! Upstream: async-aws/ses src/Input/GetEmailIdentityRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::Request;
use php2rs_async_aws_core::stream;

/// `GetEmailIdentityRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetEmailIdentityRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `EmailIdentity`.
    pub email_identity: Option<String>,
}

impl GetEmailIdentityRequest {
    const CLASS: &'static str = "AsyncAws\\Ses\\Input\\GetEmailIdentityRequest";
}

impl Input for GetEmailIdentityRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let email_identity =
            payload::required(self.email_identity.as_deref(), "EmailIdentity", Self::CLASS)?;
        Ok(Request::new(
            "GET",
            format!(
                "/v2/email/identities/{}",
                payload::rawurlencode(email_identity)
            ),
            Vec::new(),
            vec![
                ("Content-Type".to_owned(), "application/json".to_owned()),
                ("Accept".to_owned(), "application/json".to_owned()),
            ],
            stream::create(Some(b"")),
            "",
        ))
    }
}
