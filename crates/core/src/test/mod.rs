//! `AsyncAws\Core\Test`: helpers for the tests of code that uses the
//! clients.
//!
//! Upstream: none

pub mod http;
pub mod result_mock_factory;
pub mod test_case;

pub use crate::test::http::SimpleMockedResponse;
pub use crate::test::result_mock_factory::ResultMockFactory;
