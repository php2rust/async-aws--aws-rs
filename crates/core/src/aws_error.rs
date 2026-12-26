//! The error an AWS service sends in the body of a failed response, and
//! the factories that read it from JSON (REST and RPC flavours) and XML.
//!
//! Upstream: async-aws/core src/AwsError/AwsError.php src/AwsError/AwsErrorFactoryInterface.php src/AwsError/AwsErrorFactoryFromResponseTrait.php src/AwsError/ChainAwsErrorFactory.php src/AwsError/JsonRestAwsErrorFactory.php src/AwsError/JsonRpcAwsErrorFactory.php src/AwsError/XmlAwsErrorFactory.php

use std::{fmt, result};

use php2rs_compatibility_tools::value::{PhpArray, Value, json};
use symfony_http_client::contracts::ResponseInterface;

use crate::exception::{Error, Previous, Result};
use crate::{php, xml};

/// `AwsError`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AwsError {
    code: Option<String>,
    message: Option<String>,
    error_type: Option<String>,
    detail: Option<String>,
}

impl AwsError {
    /// `new AwsError($code, $message, $type, $detail)`.
    #[must_use]
    pub const fn new(
        code: Option<String>,
        message: Option<String>,
        error_type: Option<String>,
        detail: Option<String>,
    ) -> Self {
        Self {
            code,
            message,
            error_type,
            detail,
        }
    }

    /// `getCode()`.
    #[must_use]
    pub fn get_code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// `getMessage()`.
    #[must_use]
    pub fn get_message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// `getType()`.
    #[must_use]
    pub fn get_type(&self) -> Option<&str> {
        self.error_type.as_deref()
    }

    /// `getDetail()`.
    #[must_use]
    pub fn get_detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }
}

/// `AwsErrorFactoryInterface`.
pub trait AwsErrorFactoryInterface: Send + Sync + fmt::Debug {
    /// `createFromResponse($response)` (`AwsErrorFactoryFromResponseTrait`):
    /// the error read from the body and the headers.
    fn create_from_response(&self, response: &dyn ResponseInterface) -> Result<AwsError> {
        let content = response.get_content(false).map_err(|e| {
            Error::unparsable_response(
                e.message().to_string_lossy().into_owned(),
                Some(Previous::HttpClient(Box::new(e))),
            )
        })?;
        let headers = response.get_headers(false).map_err(|e| {
            Error::unparsable_response(
                e.message().to_string_lossy().into_owned(),
                Some(Previous::HttpClient(Box::new(e))),
            )
        })?;
        self.create_from_content(content.as_bytes(), &headers)
    }

    /// `createFromContent($content, $headers)`.
    fn create_from_content(&self, content: &[u8], headers: &PhpArray) -> Result<AwsError>;
}

/// The `UnparsableResponse` the factories throw for `$content`.
fn unparsable(content: &[u8], previous: Previous) -> Error {
    Error::unparsable_response(
        format!(
            "Failed to parse AWS error: {}",
            String::from_utf8_lossy(content)
        ),
        Some(previous),
    )
}

/// `json_decode($content, true)` as an array, or the `TypeError` PHP
/// throws when `parseJson()` gets anything else.
fn decode_json(content: &[u8], factory: &str) -> result::Result<PhpArray, Previous> {
    match json::decode_assoc(content, 512, false) {
        Ok(Value::Array(array)) => Ok(array),
        Ok(value) => Err(Previous::Other {
            class: "TypeError".to_owned(),
            message: format!(
                "AsyncAws\\Core\\AwsError\\{factory}::parseJson(): Argument #1 ($body) must be of type array, {} given",
                value.debug_type()
            ),
        }),
        Err(_) => Err(Previous::Other {
            class: "TypeError".to_owned(),
            message: format!(
                "AsyncAws\\Core\\AwsError\\{factory}::parseJson(): Argument #1 ($body) must be of type array, null given"
            ),
        }),
    }
}

/// `$body[$a] ?? $body[$b] ?? null` as a string.
fn first_of(body: &PhpArray, a: &str, b: &str) -> Option<String> {
    php::get_string(body, a).or_else(|| php::get_string(body, b))
}

/// `ChainAwsErrorFactory`: the first factory that reads the error.
#[derive(Debug)]
pub struct ChainAwsErrorFactory {
    factories: Vec<Box<dyn AwsErrorFactoryInterface>>,
}

impl ChainAwsErrorFactory {
    /// `new ChainAwsErrorFactory($factories)`: the JSON REST, JSON RPC and
    /// XML factories when `factories` is `None`.
    #[must_use]
    pub fn new(factories: Option<Vec<Box<dyn AwsErrorFactoryInterface>>>) -> Self {
        Self {
            factories: factories.unwrap_or_else(|| {
                vec![
                    Box::new(JsonRestAwsErrorFactory),
                    Box::new(JsonRpcAwsErrorFactory),
                    Box::new(XmlAwsErrorFactory),
                ]
            }),
        }
    }
}

impl Default for ChainAwsErrorFactory {
    fn default() -> Self {
        Self::new(None)
    }
}

impl AwsErrorFactoryInterface for ChainAwsErrorFactory {
    fn create_from_content(&self, content: &[u8], headers: &PhpArray) -> Result<AwsError> {
        let mut last = None;
        for factory in &self.factories {
            match factory.create_from_content(content, headers) {
                Ok(error) => return Ok(error),
                Err(error @ Error::UnparsableResponse { .. }) => last = Some(error),
                Err(error) => return Err(error),
            }
        }
        Err(Error::unparsable_response(
            format!(
                "Failed to parse AWS error: {}",
                String::from_utf8_lossy(content)
            ),
            last.map(|error| Previous::Aws(Box::new(error))),
        ))
    }
}

/// `JsonRestAwsErrorFactory`: the code from the `x-amzn-errortype` header.
#[derive(Debug, Clone, Copy, Default)]
pub struct JsonRestAwsErrorFactory;

impl AwsErrorFactoryInterface for JsonRestAwsErrorFactory {
    fn create_from_content(&self, content: &[u8], headers: &PhpArray) -> Result<AwsError> {
        let body = decode_json(content, "JsonRestAwsErrorFactory")
            .map_err(|previous| unparsable(content, previous))?;
        let error_type = first_of(&body, "type", "Type").map(|t| {
            if t.is_empty() || t == "0" {
                t
            } else {
                t.to_lowercase()
            }
        });
        let message = first_of(&body, "message", "Message");
        let code = php::header(headers, "x-amzn-errortype")
            .map(|value| value.split(':').next().unwrap_or_default().to_owned());
        if code.is_some() {
            return Ok(AwsError::new(code, message, error_type, None));
        }
        let error = Error::unexpected_value("JSON does not contains AWS Error");
        Err(unparsable(content, Previous::Aws(Box::new(error))))
    }
}

/// `JsonRpcAwsErrorFactory`: the code from the body's `__type`.
#[derive(Debug, Clone, Copy, Default)]
pub struct JsonRpcAwsErrorFactory;

impl AwsErrorFactoryInterface for JsonRpcAwsErrorFactory {
    fn create_from_content(&self, content: &[u8], _headers: &PhpArray) -> Result<AwsError> {
        let body = decode_json(content, "JsonRpcAwsErrorFactory")
            .map_err(|previous| unparsable(content, previous))?;
        let message = first_of(&body, "message", "Message");
        let code = php::get_string(&body, "__type").map(|full| {
            let mut parts = full.splitn(2, '#');
            let first = parts.next().unwrap_or_default().to_owned();
            parts.next().map_or(first, str::to_owned)
        });
        if code.is_some() || message.is_some() {
            return Ok(AwsError::new(code, message, None, None));
        }
        let error = Error::unexpected_value("JSON does not contains AWS Error");
        Err(unparsable(content, Previous::Aws(Box::new(error))))
    }
}

/// `XmlAwsErrorFactory`: `<Error>`, `<Errors><Error>` or a root with
/// `<Code>` and `<Message>`.
#[derive(Debug, Clone, Copy, Default)]
pub struct XmlAwsErrorFactory;

impl AwsErrorFactoryInterface for XmlAwsErrorFactory {
    fn create_from_content(&self, content: &[u8], _headers: &PhpArray) -> Result<AwsError> {
        let document = xml::parse(content).map_err(|message| {
            unparsable(
                content,
                Previous::Aws(Box::new(Error::Runtime {
                    message,
                    code: 2,
                    previous: None,
                })),
            )
        })?;
        let root = xml::Element::root(&document);
        let error = root.child("Error");
        if error.count() > 0 {
            return Ok(AwsError::new(
                Some(error.child("Code").text()),
                Some(error.child("Message").text()),
                Some(error.child("Type").text()),
                Some(error.child("Detail").text()),
            ));
        }
        let errors = root.child("Errors");
        if errors.count() > 0 && errors.child("Error").count() > 0 {
            let error = errors.child("Error");
            return Ok(AwsError::new(
                Some(error.child("Code").text()),
                Some(error.child("Message").text()),
                None,
                None,
            ));
        }
        if root.child("Code").count() == 1 && root.child("Message").count() == 1 {
            return Ok(AwsError::new(
                Some(root.child("Code").text()),
                Some(root.child("Message").text()),
                None,
                None,
            ));
        }
        let error = Error::unexpected_value("XML does not contains AWS Error");
        Err(unparsable(content, Previous::Aws(Box::new(error))))
    }
}
