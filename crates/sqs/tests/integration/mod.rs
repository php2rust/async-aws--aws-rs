//! Tests of tests/Integration. Upstream skips them all, because its fake
//! server does not read JSON requests. Here they run on a `LocalStack`
//! server with `sqs`: `ASYNC_AWS_TEST_ENDPOINT` names it, for example
//! `http://localhost:4566`. Without the variable they do nothing.
//!
//! Upstream: none

mod sqs_client_test;
