//! Rust port of `async-aws/sso-oidc`: the OIDC client of IAM Identity Center, which registers devices and creates tokens, with all its operations.
//!
//! The code is in `php2rs-async-aws-core`, whose credential providers use
//! it.
//!
//! Upstream: none

pub use php2rs_async_aws_core::sso_oidc::{SsoOidcClient, enums, exception, input, result};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
