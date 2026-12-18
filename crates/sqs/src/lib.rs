//! Rust port of `async-aws/sqs`: the Amazon SQS client, with the
//! operations Symfony's Amazon SQS Messenger transport uses.
//!
//! Upstream: none

pub mod enums;
pub mod exception;
pub mod input;
pub mod result;
pub mod sqs_client;
pub mod value_object;

pub use crate::sqs_client::SqsClient;
