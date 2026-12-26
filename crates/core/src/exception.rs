//! The `AsyncAws\Core\Exception` classes as one error type.
//!
//! PHP throws a class per case; [`Error`] has a variant per class, and
//! [`Error::class`] and [`Error::is_a`] give the class name and the
//! `instanceof` checks. An HTTP error ([`HttpException`]) keeps the class
//! a client's exception mapping chose (a service class such as
//! `AsyncAws\Sqs\Exception\QueueDoesNotExistException`, or the core
//! `ClientException`, `ServerException` or `RedirectionException`).
//!
//! Upstream: async-aws/core src/Exception/Exception.php src/Exception/InvalidArgument.php src/Exception/LogicException.php src/Exception/MissingDependency.php src/Exception/RuntimeException.php src/Exception/UnexpectedValue.php src/Exception/UnparsableResponse.php src/Exception/UnsupportedRegion.php src/Exception/Http/HttpException.php src/Exception/Http/HttpExceptionTrait.php src/Exception/Http/ClientException.php src/Exception/Http/NetworkException.php src/Exception/Http/RedirectionException.php src/Exception/Http/ServerException.php

use std::{error, fmt, result};

use php2rs_compatibility_tools::value::ops;
use symfony_http_client::Exception as HttpClientException;
use symfony_http_client::contracts::Response as HttpResponse;

use crate::aws_error::AwsError;
use crate::php;

/// A result whose error is one of `AsyncAws`'s exceptions.
pub type Result<T> = result::Result<T, Error>;

/// `AsyncAws\Core\Exception\InvalidArgument`.
pub const INVALID_ARGUMENT: &str = "AsyncAws\\Core\\Exception\\InvalidArgument";
/// `AsyncAws\Core\Exception\LogicException`.
pub const LOGIC_EXCEPTION: &str = "AsyncAws\\Core\\Exception\\LogicException";
/// `AsyncAws\Core\Exception\MissingDependency`.
pub const MISSING_DEPENDENCY: &str = "AsyncAws\\Core\\Exception\\MissingDependency";
/// `AsyncAws\Core\Exception\RuntimeException`.
pub const RUNTIME_EXCEPTION: &str = "AsyncAws\\Core\\Exception\\RuntimeException";
/// `AsyncAws\Core\Exception\UnexpectedValue`.
pub const UNEXPECTED_VALUE: &str = "AsyncAws\\Core\\Exception\\UnexpectedValue";
/// `AsyncAws\Core\Exception\UnparsableResponse`.
pub const UNPARSABLE_RESPONSE: &str = "AsyncAws\\Core\\Exception\\UnparsableResponse";
/// `AsyncAws\Core\Exception\UnsupportedRegion`.
pub const UNSUPPORTED_REGION: &str = "AsyncAws\\Core\\Exception\\UnsupportedRegion";
/// `AsyncAws\Core\Exception\Exception`, the interface every class
/// implements.
pub const EXCEPTION: &str = "AsyncAws\\Core\\Exception\\Exception";
/// `AsyncAws\Core\Exception\Http\HttpException`.
pub const HTTP_EXCEPTION: &str = "AsyncAws\\Core\\Exception\\Http\\HttpException";
/// `AsyncAws\Core\Exception\Http\ClientException`.
pub const CLIENT_EXCEPTION: &str = "AsyncAws\\Core\\Exception\\Http\\ClientException";
/// `AsyncAws\Core\Exception\Http\ServerException`.
pub const SERVER_EXCEPTION: &str = "AsyncAws\\Core\\Exception\\Http\\ServerException";
/// `AsyncAws\Core\Exception\Http\RedirectionException`.
pub const REDIRECTION_EXCEPTION: &str = "AsyncAws\\Core\\Exception\\Http\\RedirectionException";
/// `AsyncAws\Core\Exception\Http\NetworkException`.
pub const NETWORK_EXCEPTION: &str = "AsyncAws\\Core\\Exception\\Http\\NetworkException";

/// The exception an [`Error`] was built from (`$previous`).
#[derive(Debug, Clone)]
pub enum Previous {
    /// One of `AsyncAws`'s exceptions.
    Aws(Box<Error>),
    /// An exception of the HTTP client.
    HttpClient(Box<HttpClientException>),
    /// Another PHP exception: its class and message (a JSON or XML parse
    /// error of the error factories).
    Other {
        /// The class name.
        class: String,
        /// The message.
        message: String,
    },
}

impl fmt::Display for Previous {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Aws(error) => error.fmt(f),
            Self::HttpClient(error) => f.write_str(&error.message().to_string_lossy()),
            Self::Other { message, .. } => f.write_str(message),
        }
    }
}

/// The parent class of an HTTP exception, which the status code picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpKind {
    /// A 3xx status: `RedirectionException`.
    Redirection,
    /// A 4xx status: `ClientException`.
    Client,
    /// A 5xx status: `ServerException`.
    Server,
}

impl HttpKind {
    /// The core class of this kind.
    #[must_use]
    pub const fn class(self) -> &'static str {
        match self {
            Self::Redirection => REDIRECTION_EXCEPTION,
            Self::Client => CLIENT_EXCEPTION,
            Self::Server => SERVER_EXCEPTION,
        }
    }

    /// The kind of an HTTP status code of 300 or more.
    #[must_use]
    pub const fn from_status(status: i64) -> Self {
        if status >= 500 {
            Self::Server
        } else if status >= 400 {
            Self::Client
        } else {
            Self::Redirection
        }
    }
}

/// An exception class of an exception mapping: its name and its parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpExceptionClass {
    /// The class name.
    pub class: &'static str,
    /// The core class it extends.
    pub kind: HttpKind,
}

impl HttpExceptionClass {
    /// A service exception class that extends `kind`'s class.
    #[must_use]
    pub const fn new(class: &'static str, kind: HttpKind) -> Self {
        Self { class, kind }
    }

    /// The core class of `kind` itself.
    #[must_use]
    pub const fn core(kind: HttpKind) -> Self {
        Self {
            class: kind.class(),
            kind,
        }
    }
}

/// `HttpException`: a response with a status code of 300 or more, built by
/// `HttpExceptionTrait`'s constructor.
#[derive(Debug, Clone)]
pub struct HttpException {
    class: HttpExceptionClass,
    response: HttpResponse,
    aws_error: Option<AwsError>,
    message: String,
    code: i64,
}

impl HttpException {
    /// `new $class($response, $awsError)`: the message is
    /// `HTTP <code> returned for "<url>".`, followed by the AWS error's
    /// fields when there is one.
    #[must_use]
    pub fn new(
        class: HttpExceptionClass,
        response: HttpResponse,
        aws_error: Option<AwsError>,
    ) -> Self {
        let code = ops::to_int(&response.get_info(Some("http_code")));
        let url = php::to_string(&response.get_info(Some("url"))).unwrap_or_default();
        let mut message = format!("HTTP {code} returned for \"{url}\".");
        if let Some(error) = &aws_error {
            message = format!(
                "{message}\n\nCode:    {}\nMessage: {}\nType:    {}\nDetail:  {}\n",
                error.get_code().unwrap_or_default(),
                error.get_message().unwrap_or_default(),
                error.get_type().unwrap_or_default(),
                error.get_detail().unwrap_or_default(),
            );
        }
        Self {
            class,
            response,
            aws_error,
            message,
            code,
        }
    }

    /// The class name.
    #[must_use]
    pub const fn class(&self) -> &'static str {
        self.class.class
    }

    /// The core class the class extends.
    #[must_use]
    pub const fn kind(&self) -> HttpKind {
        self.class.kind
    }

    /// `getResponse()`.
    #[must_use]
    pub fn get_response(&self) -> &HttpResponse {
        &self.response
    }

    /// `getMessage()`.
    #[must_use]
    pub fn get_message(&self) -> &str {
        &self.message
    }

    /// `getCode()`: the HTTP status code.
    #[must_use]
    pub const fn get_code(&self) -> i64 {
        self.code
    }

    /// The AWS error the message was built from.
    #[must_use]
    pub const fn aws_error(&self) -> Option<&AwsError> {
        self.aws_error.as_ref()
    }

    /// `getAwsCode()`.
    #[must_use]
    pub fn get_aws_code(&self) -> Option<&str> {
        self.aws_error.as_ref().and_then(AwsError::get_code)
    }

    /// `getAwsType()`.
    #[must_use]
    pub fn get_aws_type(&self) -> Option<&str> {
        self.aws_error.as_ref().and_then(AwsError::get_type)
    }

    /// `getAwsMessage()`.
    #[must_use]
    pub fn get_aws_message(&self) -> Option<&str> {
        self.aws_error.as_ref().and_then(AwsError::get_message)
    }

    /// `getAwsDetail()`.
    #[must_use]
    pub fn get_aws_detail(&self) -> Option<&str> {
        self.aws_error.as_ref().and_then(AwsError::get_detail)
    }
}

/// One of `AsyncAws`'s exceptions.
#[derive(Debug, Clone)]
pub enum Error {
    /// `InvalidArgument`.
    InvalidArgument(String),
    /// `LogicException`.
    Logic(String),
    /// `MissingDependency`.
    MissingDependency(String),
    /// `RuntimeException`.
    Runtime {
        /// The message.
        message: String,
        /// The code.
        code: i64,
        /// The exception it wraps.
        previous: Option<Previous>,
    },
    /// `UnexpectedValue`.
    UnexpectedValue(String),
    /// `UnparsableResponse`.
    UnparsableResponse {
        /// The message.
        message: String,
        /// The exception it wraps.
        previous: Option<Previous>,
    },
    /// `UnsupportedRegion`.
    UnsupportedRegion(String),
    /// An `HttpException` class.
    Http(Box<HttpException>),
    /// `NetworkException`.
    Network {
        /// The message.
        message: String,
        /// The exception it wraps.
        previous: Option<Previous>,
    },
}

impl Error {
    /// `new InvalidArgument($message)`.
    pub fn invalid_argument(message: impl Into<String>) -> Self {
        Self::InvalidArgument(message.into())
    }

    /// `new LogicException($message)`.
    pub fn logic(message: impl Into<String>) -> Self {
        Self::Logic(message.into())
    }

    /// `new RuntimeException($message)`.
    pub fn runtime(message: impl Into<String>) -> Self {
        Self::Runtime {
            message: message.into(),
            code: 0,
            previous: None,
        }
    }

    /// `new UnexpectedValue($message)`.
    pub fn unexpected_value(message: impl Into<String>) -> Self {
        Self::UnexpectedValue(message.into())
    }

    /// `new UnparsableResponse($message, 0, $previous)`.
    pub fn unparsable_response(message: impl Into<String>, previous: Option<Previous>) -> Self {
        Self::UnparsableResponse {
            message: message.into(),
            previous,
        }
    }

    /// `new NetworkException('Could not contact remote server.', 0, $e)`.
    #[must_use]
    pub fn network(previous: HttpClientException) -> Self {
        Self::Network {
            message: "Could not contact remote server.".to_owned(),
            previous: Some(Previous::HttpClient(Box::new(previous))),
        }
    }

    /// `MissingDependency::create($package, $name)`.
    #[must_use]
    pub fn missing_dependency(package: &str, name: &str) -> Self {
        Self::MissingDependency(format!(
            "In order to use \"{name}\" you need to install \"{package}\". Run \"composer require {package}\" and all your problems are solved."
        ))
    }

    /// The class name.
    #[must_use]
    pub fn class(&self) -> &'static str {
        match self {
            Self::InvalidArgument(_) => INVALID_ARGUMENT,
            Self::Logic(_) => LOGIC_EXCEPTION,
            Self::MissingDependency(_) => MISSING_DEPENDENCY,
            Self::Runtime { .. } => RUNTIME_EXCEPTION,
            Self::UnexpectedValue(_) => UNEXPECTED_VALUE,
            Self::UnparsableResponse { .. } => UNPARSABLE_RESPONSE,
            Self::UnsupportedRegion(_) => UNSUPPORTED_REGION,
            Self::Http(exception) => exception.class(),
            Self::Network { .. } => NETWORK_EXCEPTION,
        }
    }

    /// `instanceof $class`, for `AsyncAws`'s classes and interfaces and the
    /// PHP classes they extend.
    #[must_use]
    pub fn is_a(&self, class: &str) -> bool {
        let class = class.trim_start_matches('\\');
        if class == self.class() || class == EXCEPTION || class == "Throwable" {
            return true;
        }
        match self {
            Self::InvalidArgument(_) => matches!(
                class,
                "InvalidArgumentException" | "LogicException" | "Exception"
            ),
            Self::Logic(_) | Self::UnexpectedValue(_) => {
                matches!(class, "LogicException" | "Exception")
            }
            Self::MissingDependency(_)
            | Self::Runtime { .. }
            | Self::UnparsableResponse { .. }
            | Self::UnsupportedRegion(_) => matches!(class, "RuntimeException" | "Exception"),
            Self::Http(exception) => {
                class == HTTP_EXCEPTION
                    || class == exception.kind().class()
                    || matches!(class, "RuntimeException" | "Exception")
                    || class == http_contract_interface(exception.kind())
                    || class == "Symfony\\Contracts\\HttpClient\\Exception\\HttpExceptionInterface"
                    || class == "Symfony\\Contracts\\HttpClient\\Exception\\ExceptionInterface"
            }
            Self::Network { .. } => matches!(
                class,
                "RuntimeException"
                    | "Exception"
                    | "Symfony\\Contracts\\HttpClient\\Exception\\TransportExceptionInterface"
                    | "Symfony\\Contracts\\HttpClient\\Exception\\ExceptionInterface"
            ),
        }
    }

    /// `getMessage()`.
    #[must_use]
    pub fn get_message(&self) -> &str {
        match self {
            Self::InvalidArgument(message)
            | Self::Logic(message)
            | Self::MissingDependency(message)
            | Self::UnexpectedValue(message)
            | Self::UnsupportedRegion(message)
            | Self::Runtime { message, .. }
            | Self::UnparsableResponse { message, .. }
            | Self::Network { message, .. } => message,
            Self::Http(exception) => exception.get_message(),
        }
    }

    /// `getCode()`.
    #[must_use]
    pub fn get_code(&self) -> i64 {
        match self {
            Self::Runtime { code, .. } => *code,
            Self::Http(exception) => exception.get_code(),
            _ => 0,
        }
    }

    /// `getPrevious()`.
    #[must_use]
    pub const fn get_previous(&self) -> Option<&Previous> {
        match self {
            Self::Runtime { previous, .. }
            | Self::UnparsableResponse { previous, .. }
            | Self::Network { previous, .. } => previous.as_ref(),
            _ => None,
        }
    }

    /// The HTTP exception, when this is one.
    #[must_use]
    pub fn as_http(&self) -> Option<&HttpException> {
        match self {
            Self::Http(exception) => Some(exception),
            _ => None,
        }
    }
}

/// The http-client-contracts interface of an HTTP exception's kind.
const fn http_contract_interface(kind: HttpKind) -> &'static str {
    match kind {
        HttpKind::Redirection => {
            "Symfony\\Contracts\\HttpClient\\Exception\\RedirectionExceptionInterface"
        }
        HttpKind::Client => "Symfony\\Contracts\\HttpClient\\Exception\\ClientExceptionInterface",
        HttpKind::Server => "Symfony\\Contracts\\HttpClient\\Exception\\ServerExceptionInterface",
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.get_message())
    }
}

impl error::Error for Error {}

impl From<HttpException> for Error {
    fn from(exception: HttpException) -> Self {
        Self::Http(Box::new(exception))
    }
}
