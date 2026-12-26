//! Tests of tests/Integration. The STS tests need a `LocalStack` server
//! with `sts`: `ASYNC_AWS_TEST_ENDPOINT` names it, for example
//! `http://localhost:4566`. Without the variable they do nothing.
//!
//! Upstream: none

mod sts_client_test;
mod waiter_test;
