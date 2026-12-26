//! The input of `DeleteSuppressedDestination`.
//!
//! Upstream: async-aws/ses src/Input/DeleteSuppressedDestinationRequest.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::input::Input;
use php2rs_async_aws_core::payload;
use php2rs_async_aws_core::request::{QueryValue, Request};
use php2rs_async_aws_core::stream;

/// `DeleteSuppressedDestinationRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteSuppressedDestinationRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `EmailAddress`.
    pub email_address: Option<String>,
    /// `TenantName`.
    pub tenant_name: Option<String>,
}

impl DeleteSuppressedDestinationRequest {
    const CLASS: &'static str = "AsyncAws\\Ses\\Input\\DeleteSuppressedDestinationRequest";
}

impl Input for DeleteSuppressedDestinationRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        let email_address =
            payload::required(self.email_address.as_deref(), "EmailAddress", Self::CLASS)?;
        Ok(Request::new(
            "DELETE",
            format!(
                "/v2/email/suppression/addresses/{}",
                payload::rawurlencode(email_address)
            ),
            self.tenant_name
                .iter()
                .map(|value| ("TenantName".to_owned(), QueryValue::from(value.as_str())))
                .collect(),
            vec![
                ("Content-Type".to_owned(), "application/json".to_owned()),
                ("Accept".to_owned(), "application/json".to_owned()),
            ],
            stream::create(Some(b"")),
            "",
        ))
    }
}
