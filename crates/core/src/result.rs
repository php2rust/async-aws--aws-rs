//! `Result`: an operation's result, resolved on first read.
//!
//! Each service result is a struct over [`LazyResult`], which keeps the
//! response and the data its `populateResult()` reads from it once.
//! Dropping a result resolves its response, as PHP's destructor does (see
//! [`Response`]).
//!
//! Upstream: async-aws/core src/Result.php

use std::sync::OnceLock;

use crate::exception::Result;
use crate::response::{Response, ResponseInfo};

/// `Result` itself: the response of an operation with no output.
#[derive(Debug, Clone)]
pub struct ResultBase {
    response: Response,
}

impl ResultBase {
    /// `new Result($response)`.
    #[must_use]
    pub const fn new(response: Response) -> Self {
        Self { response }
    }

    /// The response.
    #[must_use]
    pub const fn response(&self) -> &Response {
        &self.response
    }

    /// `resolve($timeout)`.
    pub fn resolve(&self, timeout: Option<f64>) -> Result<bool> {
        self.response.resolve(timeout)
    }

    /// `__destruct()` of the response, with its error.
    pub fn destruct(&self) -> Result<()> {
        self.response.destruct()
    }

    /// `Result::wait($results, $timeout, $downloadBody)`: the indexes of
    /// the results in the order they resolve.
    pub fn wait<K: Clone>(
        results: &[(K, &Self)],
        timeout: Option<f64>,
        download_body: bool,
    ) -> Result<Vec<K>> {
        let responses: Vec<(K, &Response)> = results
            .iter()
            .map(|(index, result)| (index.clone(), &result.response))
            .collect();
        Response::wait(&responses, timeout, download_body)
    }

    /// `info()`.
    pub fn info(&self) -> Result<ResponseInfo> {
        self.response.info()
    }

    /// `cancel()`.
    pub fn cancel(&self) -> Result<()> {
        self.response.cancel()
    }
}

/// A result with data: the response, and what `populateResult()` read
/// from it (`initialize()`).
#[derive(Debug)]
pub struct LazyResult<D> {
    base: ResultBase,
    data: OnceLock<D>,
}

impl<D> LazyResult<D> {
    /// A result to populate from `response`.
    #[must_use]
    pub const fn new(response: Response) -> Self {
        Self {
            base: ResultBase::new(response),
            data: OnceLock::new(),
        }
    }

    /// A result already initialized with `data` (`ResultMockFactory`).
    #[must_use]
    pub fn with_data(response: Response, data: D) -> Self {
        let lock = OnceLock::new();
        let _set = lock.set(data);
        Self {
            base: ResultBase::new(response),
            data: lock,
        }
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        &self.base
    }

    /// `initialize()`: resolves the response and populates the data once.
    pub fn data(&self, populate: impl FnOnce(&Response) -> Result<D>) -> Result<&D> {
        if let Some(data) = self.data.get() {
            return Ok(data);
        }
        self.base.resolve(None)?;
        let data = populate(&self.base.response)?;
        Ok(self.data.get_or_init(|| data))
    }
}

/// A service result that `ResultMockFactory::create()` can build with
/// given data.
pub trait MockableResult: Sized {
    /// The fields `populateResult()` sets.
    type Data: Default;

    /// The class name.
    const CLASS: &'static str;

    /// The result over `lazy`.
    fn from_lazy(lazy: LazyResult<Self::Data>) -> Self;

    /// `new $class($response)`: a result to populate from `response`.
    fn from_response(response: Response) -> Self {
        Self::from_lazy(LazyResult::new(response))
    }
}

impl MockableResult for ResultBase {
    type Data = ();

    const CLASS: &'static str = "AsyncAws\\Core\\Result";

    fn from_lazy(lazy: LazyResult<()>) -> Self {
        lazy.base
    }
}
