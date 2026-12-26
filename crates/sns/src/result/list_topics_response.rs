//! The result of `ListTopics`.
//!
//! Upstream: async-aws/sns src/Result/ListTopicsResponse.php

use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_async_aws_core::pagination::{Items, PagedResult, Paginated};
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::{LazyResult, MockableResult, ResultBase};
use php2rs_async_aws_core::xml;

use super::read;
use crate::input::ListTopicsInput;
use crate::sns_client::SnsClient;
use crate::value_object::Topic;

/// The fields of `ListTopicsResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListTopicsData {
    /// `Topics`.
    pub topics: Vec<Topic>,
    /// `NextToken`.
    pub next_token: Option<String>,
}

/// `ListTopicsResponse`.
#[derive(Debug)]
pub struct ListTopicsResponse(PagedResult<ListTopicsData, SnsClient, ListTopicsInput>);

impl ListTopicsResponse {
    /// `new ListTopicsResponse($response, $client, $input)`.
    #[must_use]
    pub const fn new(response: Response, client: SnsClient, input: ListTopicsInput) -> Self {
        Self(PagedResult::new(response, client, input))
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.lazy().base()
    }

    fn data(&self) -> Result<&ListTopicsData> {
        self.0.lazy().data(|response| {
            let content = response.get_content()?;
            let document = xml::parse(content.as_bytes()).map_err(Error::runtime)?;
            let data = xml::Element::root(&document).child("ListTopicsResult");
            Ok(ListTopicsData {
                topics: data
                    .child("Topics")
                    .child("member")
                    .all()
                    .iter()
                    .map(read::topic)
                    .collect(),
                next_token: xml::text(&data, "NextToken"),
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

    /// `getTopics($currentPageOnly)`: the items of this page and of the next
    /// ones, which are requested one page ahead.
    pub fn get_topics(&self, current_page_only: bool) -> Items<'_, Self, Topic> {
        Items::new(self, current_page_only, |page| {
            Ok(page.data()?.topics.clone())
        })
    }

    /// `getIterator()`.
    pub fn get_iterator(&self) -> Items<'_, Self, Topic> {
        self.get_topics(false)
    }
}

impl MockableResult for ListTopicsResponse {
    type Data = ListTopicsData;

    const CLASS: &'static str = "AsyncAws\\Sns\\Result\\ListTopicsResponse";

    fn from_lazy(lazy: LazyResult<ListTopicsData>) -> Self {
        Self(PagedResult::without_source(lazy))
    }
}

impl Paginated for ListTopicsResponse {
    type Client = SnsClient;
    type Input = ListTopicsInput;

    const MOCKED_INPUT: bool = false;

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
        client.list_topics(input)
    }
}
