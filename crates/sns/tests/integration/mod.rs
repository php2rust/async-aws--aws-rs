//! Tests of tests/Integration. They need a `LocalStack` server with
//! `sns`: `ASYNC_AWS_TEST_ENDPOINT` names it, for example
//! `http://localhost:4566`. Without the variable they do nothing.
//!
//! Upstream: none

mod sns_client_test;
