//! Rust port of `async-aws/ses`: the Amazon SES v2 client, with the
//! `SendEmail` operation Symfony's Amazon mailer uses.
//!
//! Upstream: none

pub mod enums;
pub mod exception;
pub mod input;
pub mod result;
pub mod ses_client;
pub mod value_object;

pub use crate::ses_client::SesClient;
