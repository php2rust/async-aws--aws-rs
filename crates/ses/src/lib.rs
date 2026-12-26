//! Rust port of `async-aws/ses`: the client of Amazon SES (API version 2), with all its operations.
//!
//! Upstream: none

pub mod enums;
pub mod exception;
pub mod input;
pub mod result;
pub mod ses_client;
pub mod value_object;

pub use crate::ses_client::SesClient;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
