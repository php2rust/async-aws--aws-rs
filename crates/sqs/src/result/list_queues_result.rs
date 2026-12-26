//! The result of `ListQueues`.
//!
//! Upstream: async-aws/sqs src/Result/ListQueuesResult.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::pagination::{Items, PagedResult, Paginated};
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::{LazyResult, MockableResult, ResultBase};

use crate::input::ListQueuesRequest;
use crate::sqs_client::SqsClient;

/// The fields of `ListQueuesResult`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListQueuesData {
    /// `QueueUrls`.
    pub queue_urls: Vec<String>,
    /// `NextToken`.
    pub next_token: Option<String>,
}

/// `ListQueuesResult`.
#[derive(Debug)]
pub struct ListQueuesResult(PagedResult<ListQueuesData, SqsClient, ListQueuesRequest>);

impl ListQueuesResult {
    /// `new ListQueuesResult($response, $client, $input)`.
    #[must_use]
    pub const fn new(response: Response, client: SqsClient, input: ListQueuesRequest) -> Self {
        Self(PagedResult::new(response, client, input))
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.lazy().base()
    }

    fn data(&self) -> Result<&ListQueuesData> {
        self.0.lazy().data(|response| {
            let data = response.to_array()?;
            Ok(ListQueuesData {
                queue_urls: json::filled(&data, "QueueUrls").map_or_default(json::strings),
                next_token: json::string(&data, "NextToken"),
            })
        })
    }

    /// `getNextToken()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_next_token(&self) -> Result<Option<String>> {
        Ok(self.data()?.next_token.clone())
    }

    /// `getQueueUrls($currentPageOnly)`: the items of this page and of the next
    /// ones, which are requested one page ahead.
    pub fn get_queue_urls(&self, current_page_only: bool) -> Items<'_, Self, String> {
        Items::new(self, current_page_only, |page| {
            Ok(page.data()?.queue_urls.clone())
        })
    }

    /// `getIterator()`.
    pub fn get_iterator(&self) -> Items<'_, Self, String> {
        self.get_queue_urls(false)
    }
}

impl MockableResult for ListQueuesResult {
    type Data = ListQueuesData;

    const CLASS: &'static str = "AsyncAws\\Sqs\\Result\\ListQueuesResult";

    fn from_lazy(lazy: LazyResult<ListQueuesData>) -> Self {
        Self(PagedResult::without_source(lazy))
    }
}

impl Paginated for ListQueuesResult {
    type Client = SqsClient;
    type Input = ListQueuesRequest;

    const MOCKED_INPUT: bool = true;

    fn result(&self) -> &ResultBase {
        self.base()
    }

    fn source(&self) -> Option<(&Self::Client, &Self::Input)> {
        self.0.source()
    }

    fn is_mocked(&self) -> bool {
        self.0.lazy().is_mocked()
    }

    fn next_input(&self, input: &Self::Input) -> Result<Option<Self::Input>> {
        let data = self.data()?;
        if data.next_token.is_none() {
            return Ok(None);
        }
        let mut input = input.clone();
        input.next_token.clone_from(&data.next_token);
        Ok(Some(input))
    }

    fn request(client: &Self::Client, input: &Self::Input) -> Result<Self> {
        client.list_queues(input)
    }
}
