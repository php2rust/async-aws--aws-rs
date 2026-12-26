//! `ResultMockFactory`: results and waiters with given data or state,
//! without a request; and results whose response fails.
//!
//! Rust checks at compile time what PHP checks with reflection: the
//! class extends `Result` (the [`MockableResult`] bound), and the data
//! names its properties (the result's `Data` struct, whose `Default`
//! gives the empty values `addUndefinedProperties()` sets).
//!
//! Upstream: async-aws/core src/Test/ResultMockFactory.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, json};
use php2rs_php_fig_log::NullLogger;
use symfony_http_client::contracts::HttpClientInterface as _;
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory};

use crate::exception::{Error, Result};
use crate::response::Response;
use crate::result::{LazyResult, MockableResult};
use crate::test::http::SimpleMockedResponse;
use crate::waiter::{Waiter, WaiterState};
use crate::{Shared, shared_logger};

/// `ResultMockFactory`.
#[derive(Debug, Clone, Copy)]
pub struct ResultMockFactory;

impl ResultMockFactory {
    /// `ResultMockFactory::createFailing($class, $code, $message,
    /// $additionalContent)`: a result whose response is a JSON error with
    /// the status `code`.
    ///
    /// # Errors
    ///
    /// The client's error for the mocked request.
    pub fn create_failing<T: MockableResult>(
        code: i64,
        message: Option<&str>,
        additional_content: &[(&str, Value)],
    ) -> Result<T> {
        let mut content = PhpArray::new();
        content.insert(
            Key::from("message"),
            message.map_or(Value::Null, Value::from),
        );
        for (name, value) in additional_content {
            content.insert(Key::from(*name), value.clone());
        }
        let body = json::encode(&Value::Array(content), 0, 512)
            .ok()
            .and_then(|encoded| encoded.json)
            .ok_or_else(|| Error::logic("The content does not encode as JSON."))?;
        let client = Shared::new(MockHttpClient::new(
            ResponseFactory::response(
                SimpleMockedResponse::new(&body, &[("content-type", &["application/json"])], code)
                    .mock(),
            ),
            None,
        ));
        let http_response = client
            .request("POST", b"http://localhost", PhpArray::new())
            .map_err(Error::network)?;
        let response = Response::new(
            http_response,
            client,
            shared_logger(NullLogger),
            None,
            false,
            Vec::new(),
        );
        Ok(T::from_response(response))
    }

    /// `ResultMockFactory::create($class, $data)`: a result already
    /// initialized with `data`.
    #[must_use]
    pub fn create<T: MockableResult>(data: T::Data) -> T {
        T::from_lazy(LazyResult::with_data(Self::response_object(), data))
    }

    /// `ResultMockFactory::waiter($class, $finalState)`: a waiter already
    /// in `final_state`.
    ///
    /// # Errors
    ///
    /// A `LogicException` for a state other than success or failure.
    pub fn waiter<W: From<Waiter>>(final_state: WaiterState) -> Result<W> {
        if final_state == WaiterState::Pending {
            return Err(Error::logic(
                "The state passed to \"AsyncAws\\Core\\Test\\ResultMockFactory::AsyncAws\\Core\\Test\\ResultMockFactory::waiter\" must be \"success\" or \"failure\".",
            ));
        }
        Ok(W::from(Waiter::with_final_state(
            Self::response_object(),
            final_state,
        )))
    }

    /// `getResponseObject()`: a response resolved as a success, with its
    /// body downloaded.
    fn response_object() -> Response {
        let client = Shared::new(MockHttpClient::new(ResponseFactory::None, None));
        Response::resolved(SimpleMockedResponse::empty(), client)
    }
}
