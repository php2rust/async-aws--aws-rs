//! The result of `SendEmail`.
//!
//! Upstream: async-aws/ses src/Result/SendEmailResponse.php

mod create_email_identity_response;
mod delete_suppressed_destination_response;
mod get_email_identity_response;
mod get_suppressed_destination_response;
mod put_email_identity_dkim_signing_attributes_response;
mod read;

pub use create_email_identity_response::{CreateEmailIdentityData, CreateEmailIdentityResponse};
pub use delete_suppressed_destination_response::DeleteSuppressedDestinationResponse;
pub use get_email_identity_response::{GetEmailIdentityData, GetEmailIdentityResponse};
pub use get_suppressed_destination_response::{
    GetSuppressedDestinationData, GetSuppressedDestinationResponse,
};
pub use put_email_identity_dkim_signing_attributes_response::{
    PutEmailIdentityDkimSigningAttributesData, PutEmailIdentityDkimSigningAttributesResponse,
};

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::php;
use php2rs_async_aws_core::result::{LazyResult, MockableResult, ResultBase};

/// The fields of `SendEmailResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SendEmailData {
    /// `MessageId`.
    pub message_id: Option<String>,
}

/// `SendEmailResponse`.
#[derive(Debug)]
pub struct SendEmailResponse(LazyResult<SendEmailData>);

impl SendEmailResponse {
    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.base()
    }

    /// `getMessageId()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_message_id(&self) -> Result<Option<String>> {
        let data = self.0.data(|response| {
            let data = response.to_array()?;
            Ok(SendEmailData {
                message_id: php::get_string(&data, "MessageId"),
            })
        })?;
        Ok(data.message_id.clone())
    }
}

impl MockableResult for SendEmailResponse {
    type Data = SendEmailData;

    const CLASS: &'static str = "AsyncAws\\Ses\\Result\\SendEmailResponse";

    fn from_lazy(lazy: LazyResult<SendEmailData>) -> Self {
        Self(lazy)
    }
}
