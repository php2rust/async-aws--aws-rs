//! Rust port of `async-aws/sqs`: the client of Amazon SQS, with all its operations.
//!
//! Upstream: none

pub mod enums;
pub mod exception;
pub mod input;
pub mod result;
pub mod sqs_client;
pub mod value_object;

pub use crate::sqs_client::SqsClient;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
