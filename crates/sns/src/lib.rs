//! Rust port of `async-aws/sns`: the Amazon SNS client, with the `Publish`
//! operation Symfony's Amazon SNS notifier uses.
//!
//! Upstream: none

pub mod exception;
pub mod input;
pub mod result;
pub mod sns_client;
pub mod value_object;

pub use crate::sns_client::SnsClient;
