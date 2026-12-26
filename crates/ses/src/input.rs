//! The inputs of the SES operations: JSON requests of the version 2 API.
//!
//! Upstream: none

mod create_email_identity_request;
mod delete_suppressed_destination_request;
mod get_email_identity_request;
mod get_suppressed_destination_request;
mod put_email_identity_dkim_signing_attributes_request;
mod send_email_request;

pub use create_email_identity_request::CreateEmailIdentityRequest;
pub use delete_suppressed_destination_request::DeleteSuppressedDestinationRequest;
pub use get_email_identity_request::GetEmailIdentityRequest;
pub use get_suppressed_destination_request::GetSuppressedDestinationRequest;
pub use put_email_identity_dkim_signing_attributes_request::PutEmailIdentityDkimSigningAttributesRequest;
pub use send_email_request::SendEmailRequest;
