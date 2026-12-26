//! `SimpleMockedResponse`: a `MockResponse` with fixed headers, content
//! and status code.
//!
//! Upstream: async-aws/core src/Test/Http/SimpleMockedResponse.php

use std::any::Any;

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpString, Value, json};
use symfony_http_client::contracts::ResponseInterface;
use symfony_http_client::response::mock_response::MockResponse;
use symfony_http_client::{Exception, Result};

use crate::Shared;

/// `SimpleMockedResponse`.
#[derive(Debug)]
pub struct SimpleMockedResponse {
    headers: Vec<(String, Vec<String>)>,
    content: String,
    status_code: i64,
    info: PhpArray,
}

impl SimpleMockedResponse {
    /// `new SimpleMockedResponse($content, $headers, $statusCode)`; each
    /// header has a list of values.
    #[must_use]
    pub fn new(content: &str, headers: &[(&str, &[&str])], status_code: i64) -> Shared<Self> {
        let headers: Vec<(String, Vec<String>)> = headers
            .iter()
            .map(|(name, values)| {
                (
                    (*name).to_owned(),
                    values.iter().map(|value| (*value).to_owned()).collect(),
                )
            })
            .collect();
        let flat = PhpArray::list(
            headers
                .iter()
                .map(|(name, values)| Value::from(format!("{name}: {}", values.join(";")))),
        );
        let mut info = PhpArray::new();
        info.insert(Key::from("response_headers"), Value::Array(flat));
        info.insert(Key::from("http_code"), Value::Int(status_code));
        Shared::new(Self {
            headers,
            content: content.to_owned(),
            status_code,
            info,
        })
    }

    /// `new SimpleMockedResponse()`: empty, 200.
    #[must_use]
    pub fn empty() -> Shared<Self> {
        Self::new("", &[], 200)
    }

    /// The `MockResponse` part (PHP's `parent::__construct($content,
    /// $info)`): what a `MockHttpClient` answers with when it gets this
    /// response.
    #[must_use]
    pub fn mock(&self) -> Shared<MockResponse> {
        MockResponse::new(self.content.as_str(), self.info.clone())
    }

    /// The headers as `ResponseInterface::getHeaders()` gives them.
    fn header_array(&self) -> PhpArray {
        let mut array = PhpArray::new();
        for (name, values) in &self.headers {
            array.insert(
                Key::from(name.as_str()),
                Value::Array(PhpArray::list(
                    values.iter().map(|value| Value::from(value.as_str())),
                )),
            );
        }
        array
    }
}

impl ResponseInterface for SimpleMockedResponse {
    fn get_status_code(&self) -> Result<i64> {
        Ok(self.status_code)
    }

    fn get_headers(&self, _throw: bool) -> Result<PhpArray> {
        Ok(self.header_array())
    }

    fn get_content(&self, _throw: bool) -> Result<PhpString> {
        Ok(PhpString::from(self.content.as_str()))
    }

    fn to_array(&self, _throw: bool) -> Result<PhpArray> {
        match json::decode_assoc(self.content.as_bytes(), 512, false) {
            Ok(Value::Array(array)) => Ok(array),
            _ => Err(Exception::json(
                "JSON content was expected to decode to an array.",
                0,
            )),
        }
    }

    fn cancel(&self) {
        // PHP throws `LogicException('Not implemented')`; the contract's
        // cancel() cannot throw, so it does nothing.
    }

    fn get_info(&self, info_type: Option<&str>) -> Value {
        info_type.map_or_else(
            || Value::Array(self.info.clone()),
            |name| {
                self.info
                    .get(&Key::from(name))
                    .cloned()
                    .unwrap_or(Value::Null)
            },
        )
    }

    fn into_any(self: Shared<Self>) -> Shared<dyn Any + Send + Sync> {
        self
    }
}
