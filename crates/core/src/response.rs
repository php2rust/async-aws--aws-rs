//! `Response`: a lazy HTTP response that turns a status of 300 or more
//! into the operation's exception.
//!
//! A `Response` is a shared handle, as the PHP object is: the results,
//! waiters and exceptions of one request see the same state. PHP's
//! destructor resolves a response nobody read and throws its error; Rust's
//! `Drop` cannot throw, so dropping resolves the response and only logs
//! the error (as `resolve()` always does), and [`Response::destruct`]
//! gives the error to a caller that wants it.
//!
//! Upstream: async-aws/core src/Response.php

use std::sync::{Mutex, MutexGuard};
use std::{fmt, result};

use php2rs_compatibility_tools::value::{PhpArray, PhpString, Value, json, ops};
use php2rs_php_fig_log::{ContextValue, LogLevel, NullLogger};
use symfony_http_client::contracts::Response as HttpResponse;
use symfony_http_client::{Exception as HttpClientException, Kind};

use crate::aws_error::{AwsErrorFactoryInterface, ChainAwsErrorFactory};
use crate::endpoint_discovery::EndpointCache;
use crate::exception::{Error, HttpException, HttpExceptionClass, HttpKind, Previous, Result};
use crate::stream::ResponseBodyStream;
use crate::{Shared, SharedHttpClient, SharedLogger, credentials, php};

/// What resolving the response decided.
#[derive(Debug, Clone)]
enum Resolve {
    /// Not resolved yet (`null`).
    Pending,
    /// `true` (a success) or `false` (cancelled).
    Done(bool),
    /// The exception to throw.
    Failed(Error),
}

#[expect(clippy::struct_excessive_bools, reason = "the flags of the PHP class")]
struct State {
    http_response: HttpResponse,
    http_client: SharedHttpClient,
    resolve_result: Resolve,
    body_downloaded: bool,
    stream_started: bool,
    did_throw: bool,
    logger: SharedLogger,
    aws_error_factory: Shared<dyn AwsErrorFactoryInterface>,
    debug: bool,
    exception_mapping: Vec<(&'static str, HttpExceptionClass)>,
    /// `$endpointCache`, and the endpoint of `$request`.
    endpoint: Option<(Shared<Mutex<EndpointCache>>, String)>,
}

impl State {
    fn define_resolve_status(&mut self) {
        let status = match self.http_response.get_status_code() {
            Ok(status) => status,
            Err(error) => {
                self.resolve_result = Resolve::Failed(Error::network(error));
                return;
            }
        };
        if status < 300 {
            self.resolve_result = Resolve::Done(true);
            return;
        }
        let aws_error = match self
            .aws_error_factory
            .create_from_response(&*self.http_response)
        {
            Ok(error) => Some(error),
            Err(Error::UnparsableResponse { .. }) => None,
            Err(error) => {
                self.resolve_result = Resolve::Failed(error);
                return;
            }
        };
        if let Some(aws_error) = &aws_error
            && let Some((cache, endpoint)) = &self.endpoint
            && (status == 400 || aws_error.get_code() == Some("InvalidEndpointException"))
            && let Ok(mut cache) = cache.lock()
            && let Err(error) = cache.remove_endpoint(endpoint)
        {
            self.resolve_result = Resolve::Failed(error);
            return;
        }
        let mapped = |key: &str| {
            self.exception_mapping
                .iter()
                .find(|(code, _)| *code == key)
                .map(|(_, class)| *class)
        };
        let class = aws_error
            .as_ref()
            .and_then(|error| error.get_code())
            .and_then(mapped)
            .or_else(|| mapped(&format!("http_status_code_{status}")))
            .unwrap_or_else(|| HttpExceptionClass::core(HttpKind::from_status(status)));
        let exception = HttpException::new(class, self.http_response.clone(), aws_error);
        self.resolve_result = Resolve::Failed(exception.into());
    }

    fn get_resolve_status(&mut self) -> Result<bool> {
        let error = match &self.resolve_result {
            Resolve::Done(done) => return Ok(*done),
            Resolve::Pending => return Err(Error::runtime("Unexpected resolve state")),
            Resolve::Failed(error) => error.clone(),
        };
        let mut context = vec![(
            "exception".to_owned(),
            credentials::exception_context(&error),
        )];
        let mut code = None;
        let mut message = error.get_message().to_owned();
        if let Error::Http(exception) = &error {
            let http_code = ops::to_int(&self.http_response.get_info(Some("http_code")));
            let url = php::to_string(&self.http_response.get_info(Some("url"))).unwrap_or_default();
            let entry = |value: Option<&str>| {
                value.map_or(ContextValue::Value(Value::Null), ContextValue::from)
            };
            context.push(("aws_code".to_owned(), entry(exception.get_aws_code())));
            context.push(("aws_message".to_owned(), entry(exception.get_aws_message())));
            context.push(("aws_type".to_owned(), entry(exception.get_aws_type())));
            context.push(("aws_detail".to_owned(), entry(exception.get_aws_detail())));
            message = format!("HTTP {http_code} returned for \"{url}\".");
            code = Some(http_code);
        }
        let level = if code == Some(404) {
            LogLevel::Info
        } else {
            LogLevel::Error
        };
        self.logger.log(level, &message, context);
        self.did_throw = true;
        Err(error)
    }

    fn resolve(&mut self, timeout: Option<f64>) -> Result<bool> {
        if !matches!(self.resolve_result, Resolve::Pending) {
            return self.get_resolve_status();
        }
        let reached = match timeout {
            None => self.http_response.get_status_code().map(|_| true),
            Some(timeout) => self.wait_first_chunk(timeout),
        };
        match reached {
            Ok(false) => return Ok(false),
            Ok(true) => self.define_resolve_status(),
            Err(error) if is_transport(&error) => {
                self.resolve_result = Resolve::Failed(Error::network(error));
            }
            Err(error) => {
                return Err(Error::Runtime {
                    message: error.message().to_string_lossy().into_owned(),
                    code: error.code(),
                    previous: Some(Previous::HttpClient(Box::new(error))),
                });
            }
        }
        if self.debug {
            self.log_debug();
        }
        self.get_resolve_status()
    }

    /// `foreach ($httpClient->stream($response, $timeout))` until the
    /// first chunk: `false` on a timeout.
    fn wait_first_chunk(&self, timeout: f64) -> result::Result<bool, HttpClientException> {
        for item in self
            .http_client
            .stream(vec![self.http_response.clone()], Some(timeout))
        {
            let (_, chunk) = item?;
            if chunk.is_timeout()? {
                return Ok(false);
            }
            if chunk.is_first()? {
                break;
            }
        }
        Ok(true)
    }

    fn log_debug(&mut self) {
        let http_code = ops::to_int(&self.http_response.get_info(Some("http_code")));
        if http_code == 0 {
            self.logger.debug(
                "AsyncAws HTTP request could not be sent due network issues",
                Vec::new(),
            );
            return;
        }
        let headers = self.http_response.get_headers(false).unwrap_or_default();
        let headers = json::encode(&Value::Array(headers), 0, 512)
            .ok()
            .and_then(|encoded| encoded.json)
            .unwrap_or_default();
        let body = self.http_response.get_content(false).unwrap_or_default();
        self.logger.debug(
            "AsyncAws HTTP response received with status code {status_code}",
            vec![
                (
                    "status_code".to_owned(),
                    ContextValue::Value(Value::Int(http_code)),
                ),
                ("headers".to_owned(), ContextValue::from(headers)),
                ("body".to_owned(), ContextValue::Value(Value::String(body))),
            ],
        );
        self.body_downloaded = true;
    }
}

impl Drop for State {
    fn drop(&mut self) {
        if matches!(self.resolve_result, Resolve::Pending) || !self.did_throw {
            let _logged = self.resolve(None);
        }
    }
}

/// Whether the client's exception is a `TransportExceptionInterface`.
fn is_transport(error: &HttpClientException) -> bool {
    matches!(
        error.kind(),
        Kind::Transport | Kind::Timeout | Kind::ChunkCacheItemNotFound
    ) || error.is_a("Symfony\\Contracts\\HttpClient\\Exception\\TransportExceptionInterface")
}

/// `$response->info()`.
#[derive(Debug, Clone)]
#[expect(clippy::struct_excessive_bools, reason = "the flags of the PHP class")]
pub struct ResponseInfo {
    /// `resolved`.
    pub resolved: bool,
    /// `body_downloaded`.
    pub body_downloaded: bool,
    /// `response`: the HTTP client's response.
    pub response: HttpResponse,
    /// `status`.
    pub status: i64,
}

/// `Response`.
#[derive(Clone)]
pub struct Response {
    state: Shared<Mutex<State>>,
}

impl fmt::Debug for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Response").finish_non_exhaustive()
    }
}

impl Response {
    /// `new Response($response, $httpClient, $logger, $awsErrorFactory,
    /// $endpointCache, $request, $debug, $exceptionMapping)`. The endpoint
    /// cache comes with [`forget_endpoint_on_error`](Self::forget_endpoint_on_error).
    #[must_use]
    pub fn new(
        response: HttpResponse,
        http_client: SharedHttpClient,
        logger: SharedLogger,
        aws_error_factory: Option<Shared<dyn AwsErrorFactoryInterface>>,
        debug: bool,
        exception_mapping: Vec<(&'static str, HttpExceptionClass)>,
    ) -> Self {
        Self::from_state(State {
            http_response: response,
            http_client,
            resolve_result: Resolve::Pending,
            body_downloaded: false,
            stream_started: false,
            did_throw: false,
            logger,
            aws_error_factory: aws_error_factory
                .unwrap_or_else(|| Shared::new(ChainAwsErrorFactory::default())),
            debug,
            exception_mapping,
            endpoint: None,
        })
    }

    /// `$endpointCache` and `$request`: when the service refuses the
    /// request, the cache forgets the request's endpoint.
    pub(crate) fn forget_endpoint_on_error(
        &self,
        cache: Shared<Mutex<EndpointCache>>,
        endpoint: String,
    ) -> Result<()> {
        self.state()?.endpoint = Some((cache, endpoint));
        Ok(())
    }

    /// A response already resolved as a success, with its body downloaded:
    /// what `ResultMockFactory` builds with reflection.
    #[must_use]
    pub fn resolved(response: HttpResponse, http_client: SharedHttpClient) -> Self {
        Self::from_state(State {
            http_response: response,
            http_client,
            resolve_result: Resolve::Done(true),
            body_downloaded: true,
            stream_started: false,
            did_throw: false,
            logger: crate::shared_logger(NullLogger),
            aws_error_factory: Shared::new(ChainAwsErrorFactory::default()),
            debug: false,
            exception_mapping: Vec::new(),
            endpoint: None,
        })
    }

    fn from_state(state: State) -> Self {
        Self {
            state: Shared::new(Mutex::new(state)),
        }
    }

    fn state(&self) -> Result<MutexGuard<'_, State>> {
        self.state
            .lock()
            .map_err(|_| Error::logic("The response is in use by a thread that panicked."))
    }

    /// Whether two handles are the same response (`===`).
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        Shared::ptr_eq(&self.state, &other.state)
    }

    /// `resolve($timeout)`: `true` once the headers arrived with a success
    /// status, `false` on a timeout or after `cancel()`; the operation's
    /// exception otherwise.
    pub fn resolve(&self, timeout: Option<f64>) -> Result<bool> {
        self.state()?.resolve(timeout)
    }

    /// `__destruct()`: resolves a response that did not throw yet, and
    /// gives its error.
    pub fn destruct(&self) -> Result<()> {
        let mut state = self.state()?;
        if matches!(state.resolve_result, Resolve::Pending) || !state.did_throw {
            state.resolve(None)?;
        }
        drop(state);
        Ok(())
    }

    /// `Response::wait($responses, $timeout, $downloadBody)`: the indexes
    /// of the responses in the order they resolve (once their headers
    /// arrived, or their whole body with `download_body`). A timeout stops
    /// the wait early.
    pub fn wait<K: Clone>(
        responses: &[(K, &Self)],
        timeout: Option<f64>,
        download_body: bool,
    ) -> Result<Vec<K>> {
        let mut done = Vec::new();
        let mut pending: Vec<(K, &Self)> = Vec::new();
        let mut http_client: Option<SharedHttpClient> = None;
        for (index, response) in responses {
            let state = response.state()?;
            let finished = match state.resolve_result {
                Resolve::Pending => false,
                Resolve::Done(true) => !download_body || state.body_downloaded,
                Resolve::Done(false) | Resolve::Failed(_) => true,
            };
            if finished {
                done.push(index.clone());
                continue;
            }
            match &http_client {
                None => http_client = Some(state.http_client.clone()),
                Some(client) if !Shared::ptr_eq(client, &state.http_client) => {
                    return Err(Error::logic(
                        "Unable to wait for the given results, they all have to be created with the same HttpClient",
                    ));
                }
                Some(_) => {}
            }
            drop(state);
            pending.push((index.clone(), *response));
        }
        let Some(http_client) = http_client else {
            return Ok(done);
        };
        let mut http_responses = Vec::with_capacity(pending.len());
        for (_, response) in &pending {
            http_responses.push(response.state()?.http_response.clone());
        }
        for item in http_client.stream(http_responses, timeout) {
            let Ok((http_response, chunk)) = item else {
                break;
            };
            let Some(position) = pending.iter().position(|(_, response)| {
                response
                    .state()
                    .is_ok_and(|state| Shared::ptr_eq(&state.http_response, &http_response))
            }) else {
                continue;
            };
            let response = pending[position].1;
            let mut state = response.state()?;
            match chunk.is_timeout() {
                Ok(true) => break,
                Ok(false) => {}
                Err(error) => {
                    state.resolve_result = Resolve::Failed(Error::network(error));
                    drop(state);
                    let (index, _) = pending.remove(position);
                    done.push(index);
                    if pending.is_empty() {
                        return Ok(done);
                    }
                    continue;
                }
            }
            if !state.stream_started
                && chunk
                    .get_content()
                    .is_ok_and(|content| !content.as_bytes().is_empty())
            {
                state.stream_started = true;
            }
            let is_last = chunk.is_last().unwrap_or(false);
            if is_last {
                state.body_downloaded = true;
            }
            let mut finished = is_last && download_body;
            if chunk.is_first().unwrap_or(false) {
                state.define_resolve_status();
                finished = finished || !download_body;
            }
            drop(state);
            if finished {
                let (index, _) = pending.remove(position);
                done.push(index);
            }
            if pending.is_empty() {
                break;
            }
        }
        Ok(done)
    }

    /// `info()`.
    pub fn info(&self) -> Result<ResponseInfo> {
        let state = self.state()?;
        Ok(ResponseInfo {
            resolved: !matches!(state.resolve_result, Resolve::Pending),
            body_downloaded: state.body_downloaded,
            response: state.http_response.clone(),
            status: ops::to_int(&state.http_response.get_info(Some("http_code"))),
        })
    }

    /// `cancel()`.
    pub fn cancel(&self) -> Result<()> {
        let mut state = self.state()?;
        state.http_response.cancel();
        state.resolve_result = Resolve::Done(false);
        drop(state);
        Ok(())
    }

    /// `getHeaders()`: after `resolve()`.
    pub fn get_headers(&self) -> Result<PhpArray> {
        let mut state = self.state()?;
        state.resolve(None)?;
        state
            .http_response
            .get_headers(false)
            .map_err(Error::network)
    }

    /// `getContent()`: after `resolve()`.
    pub fn get_content(&self) -> Result<PhpString> {
        let mut state = self.state()?;
        state.resolve(None)?;
        let content = state
            .http_response
            .get_content(false)
            .map_err(Error::network);
        state.body_downloaded = true;
        content
    }

    /// `toArray()`: the JSON body, after `resolve()`.
    pub fn to_array(&self) -> Result<PhpArray> {
        let mut state = self.state()?;
        state.resolve(None)?;
        let array = state.http_response.to_array(false).map_err(|error| {
            if matches!(error.kind(), Kind::Json) {
                Error::unparsable_response(
                    "Could not parse response as array",
                    Some(Previous::HttpClient(Box::new(error))),
                )
            } else {
                Error::network(error)
            }
        });
        state.body_downloaded = true;
        array
    }

    /// `toStream()`: the body while it arrives, after `resolve()`.
    ///
    /// # Errors
    ///
    /// The error of the response, or a `RuntimeException` when
    /// [`wait`](Self::wait) already reads the body.
    pub fn to_stream(&self) -> Result<ResponseBodyStream> {
        let mut state = self.state()?;
        state.resolve(None)?;
        if state.stream_started {
            return Err(Error::runtime(
                "Can not create a ResultStream because the body started being downloaded. The body was started to be downloaded in Response::wait()",
            ));
        }
        let stream = state
            .http_client
            .stream(vec![state.http_response.clone()], None);
        state.body_downloaded = true;
        drop(state);
        Ok(ResponseBodyStream::new(stream))
    }

    /// `getStatusCode()`.
    pub fn get_status_code(&self) -> Result<i64> {
        self.state()?
            .http_response
            .get_status_code()
            .map_err(Error::network)
    }
}
