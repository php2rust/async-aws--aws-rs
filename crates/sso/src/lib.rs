//! Rust port of `async-aws/sso`: the client of the AWS access portal (IAM Identity Center), with all its operations.
//!
//! The code is in `php2rs-async-aws-core`, whose credential providers use
//! it.
//!
//! Upstream: none

pub use php2rs_async_aws_core::sso::{SsoClient, exception, input, result, value_object};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
