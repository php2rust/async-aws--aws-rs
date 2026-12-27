//! Rust port of `async-aws/kms`: the client of AWS Key Management Service, with all its operations.
//!
//! Upstream: none

pub mod enums;
pub mod exception;
pub mod input;
pub mod kms_client;
pub mod result;
pub mod value_object;

pub use crate::kms_client::KmsClient;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
