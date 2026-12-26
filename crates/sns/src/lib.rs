//! Rust port of `async-aws/sns`: the client of Amazon SNS, with all its operations.
//!
//! Upstream: none

pub mod exception;
pub mod input;
pub mod result;
pub mod sns_client;
pub mod value_object;

pub use crate::sns_client::SnsClient;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
