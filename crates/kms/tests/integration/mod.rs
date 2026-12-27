//! Tests of tests/Integration, on the server that upstream uses,
//! `nsmithuk/local-kms`: `ASYNC_AWS_KMS_TEST_ENDPOINT` names it, for
//! example `http://localhost:4579`. Without the variable they do nothing.
//!
//! Upstream: none

mod kms_client_test;
