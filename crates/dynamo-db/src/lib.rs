//! Rust port of `async-aws/dynamo-db`: the Amazon `DynamoDB` client, with the
//! operations Symfony's `DynamoDB` lock store uses.
//!
//! Upstream: none

pub mod dynamo_db_client;
pub mod enums;
pub mod exception;
pub mod input;
pub mod result;
pub mod value_object;

pub use crate::dynamo_db_client::DynamoDbClient;
