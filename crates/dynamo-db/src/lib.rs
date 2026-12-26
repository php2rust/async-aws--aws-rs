//! Rust port of `async-aws/dynamo-db`: the client of Amazon `DynamoDB`, with all its operations.
//!
//! Upstream: none

pub mod dynamo_db_client;
pub mod enums;
pub mod exception;
pub mod input;
pub mod result;
pub mod value_object;

pub use crate::dynamo_db_client::DynamoDbClient;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
