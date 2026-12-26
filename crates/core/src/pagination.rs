//! The loop of a paginated result's getter: the items of this page, then
//! those of the next pages, which the client requests one page ahead
//! (`registerPrefetch()`).
//!
//! Upstream: none

use std::{fmt, vec};

use crate::exception::{Error, Result};
use crate::response::Response;
use crate::result::{LazyResult, ResultBase};

/// The client and the last request, which give the next page.
struct Source<C, I> {
    client: C,
    input: I,
}

/// A paginated result: a [`LazyResult`] with its client and its input.
pub struct PagedResult<D, C, I> {
    lazy: LazyResult<D>,
    source: Option<Source<C, I>>,
}

impl<D, C, I> PagedResult<D, C, I> {
    /// `new Result($response, $client, $input)`.
    #[must_use]
    pub const fn new(response: Response, client: C, input: I) -> Self {
        Self {
            lazy: LazyResult::new(response),
            source: Some(Source { client, input }),
        }
    }

    /// `new Result($response)`: only this page can be read.
    #[must_use]
    pub const fn without_source(lazy: LazyResult<D>) -> Self {
        Self { lazy, source: None }
    }

    /// The response and its data.
    #[must_use]
    pub const fn lazy(&self) -> &LazyResult<D> {
        &self.lazy
    }

    /// The client and the last request.
    #[must_use]
    pub const fn source(&self) -> Option<(&C, &I)> {
        match &self.source {
            Some(source) => Some((&source.client, &source.input)),
            None => None,
        }
    }
}

impl<D: fmt::Debug, C, I: fmt::Debug> fmt::Debug for PagedResult<D, C, I> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PagedResult")
            .field("lazy", &self.lazy)
            .field("input", &self.source.as_ref().map(|source| &source.input))
            .finish_non_exhaustive()
    }
}

/// A result that has more pages.
pub trait Paginated: Sized {
    /// The client class.
    type Client;
    /// The input class.
    type Input;

    /// Whether `ResultMockFactory` finds the input class and gives the
    /// result an empty one: it looks for the name of the result with
    /// `Request`.
    const MOCKED_INPUT: bool;

    /// The `Result` part.
    fn result(&self) -> &ResultBase;

    /// The client and the last request, when the result has them.
    fn source(&self) -> Option<(&Self::Client, &Self::Input)>;

    /// Whether `ResultMockFactory::create()` made the result.
    fn is_mocked(&self) -> bool;

    /// The request of the next page, or `None` on the last one.
    ///
    /// # Errors
    ///
    /// What reading this page throws.
    fn next_input(&self, input: &Self::Input) -> Result<Option<Self::Input>>;

    /// Sends the request of a page.
    ///
    /// # Errors
    ///
    /// What the client throws.
    fn request(client: &Self::Client, input: &Self::Input) -> Result<Self>;
}

/// The items of a paginated result, over every page or only its first.
/// An error ends the iteration. Dropping the iterator cancels a page that
/// was requested and not read.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the argument of the getter, and whether the loop started"
)]
pub struct Items<'a, R: Paginated, T> {
    first: &'a R,
    /// The page being read, after the first one.
    page: Option<R>,
    next: Option<R>,
    pending: vec::IntoIter<T>,
    read: fn(&R) -> Result<Vec<T>>,
    current_page_only: bool,
    started: bool,
}

impl<'a, R: Paginated, T> Items<'a, R, T> {
    /// The items `read` finds on each page, from `first` on.
    pub fn new(first: &'a R, current_page_only: bool, read: fn(&R) -> Result<Vec<T>>) -> Self {
        Self {
            first,
            page: None,
            next: None,
            pending: Vec::new().into_iter(),
            read,
            current_page_only,
            started: false,
        }
    }

    /// Reads the current page, and requests the one after it.
    fn load(&mut self) -> Result<()> {
        let page = self.page.as_ref().unwrap_or(self.first);
        if self.current_page_only {
            self.pending = (self.read)(page)?.into_iter();
            return Ok(());
        }
        let Some((client, input)) = page.source() else {
            if !page.is_mocked() {
                return Err(Error::invalid_argument(
                    "missing client injected in paginated result",
                ));
            }
            if !R::MOCKED_INPUT {
                return Err(Error::invalid_argument(
                    "missing last request injected in paginated result",
                ));
            }
            // A mocked result has one page.
            self.pending = (self.read)(page)?.into_iter();
            return Ok(());
        };
        let items = (self.read)(page)?;
        self.next = match page.next_input(input)? {
            Some(input) => Some(R::request(client, &input)?),
            None => None,
        };
        self.pending = items.into_iter();
        Ok(())
    }
}

impl<R: Paginated, T> Iterator for Items<'_, R, T> {
    type Item = Result<T>;

    fn next(&mut self) -> Option<Result<T>> {
        loop {
            if let Some(item) = self.pending.next() {
                return Some(Ok(item));
            }
            if self.started {
                self.page = Some(self.next.take()?);
            }
            self.started = true;
            if let Err(error) = self.load() {
                return Some(Err(error));
            }
        }
    }
}

impl<R: Paginated, T> Drop for Items<'_, R, T> {
    fn drop(&mut self) {
        if let Some(next) = &self.next {
            // PHP's destructor does not report a failed cancel either.
            let _cancelled = next.result().cancel();
        }
    }
}
