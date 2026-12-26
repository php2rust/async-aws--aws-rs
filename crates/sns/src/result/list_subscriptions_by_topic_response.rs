//! The result of `ListSubscriptionsByTopic`.
//!
//! Upstream: async-aws/sns src/Result/ListSubscriptionsByTopicResponse.php

use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_async_aws_core::pagination::{Items, PagedResult, Paginated};
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::{LazyResult, MockableResult, ResultBase};
use php2rs_async_aws_core::xml;

use super::read;
use crate::input::ListSubscriptionsByTopicInput;
use crate::sns_client::SnsClient;
use crate::value_object::Subscription;

/// The fields of `ListSubscriptionsByTopicResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListSubscriptionsByTopicData {
    /// `Subscriptions`.
    pub subscriptions: Vec<Subscription>,
    /// `NextToken`.
    pub next_token: Option<String>,
}

/// `ListSubscriptionsByTopicResponse`.
#[derive(Debug)]
pub struct ListSubscriptionsByTopicResponse(
    PagedResult<ListSubscriptionsByTopicData, SnsClient, ListSubscriptionsByTopicInput>,
);

impl ListSubscriptionsByTopicResponse {
    /// `new ListSubscriptionsByTopicResponse($response, $client, $input)`.
    #[must_use]
    pub const fn new(
        response: Response,
        client: SnsClient,
        input: ListSubscriptionsByTopicInput,
    ) -> Self {
        Self(PagedResult::new(response, client, input))
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.lazy().base()
    }

    fn data(&self) -> Result<&ListSubscriptionsByTopicData> {
        self.0.lazy().data(|response| {
            let content = response.get_content()?;
            let document = xml::parse(content.as_bytes()).map_err(Error::runtime)?;
            let data = xml::Element::root(&document).child("ListSubscriptionsByTopicResult");
            Ok(ListSubscriptionsByTopicData {
                subscriptions: data
                    .child("Subscriptions")
                    .child("member")
                    .all()
                    .iter()
                    .map(read::subscription)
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

    /// `getSubscriptions($currentPageOnly)`: the items of this page and of the next
    /// ones, which are requested one page ahead.
    pub fn get_subscriptions(&self, current_page_only: bool) -> Items<'_, Self, Subscription> {
        Items::new(self, current_page_only, |page| {
            Ok(page.data()?.subscriptions.clone())
        })
    }

    /// `getIterator()`.
    pub fn get_iterator(&self) -> Items<'_, Self, Subscription> {
        self.get_subscriptions(false)
    }
}

impl MockableResult for ListSubscriptionsByTopicResponse {
    type Data = ListSubscriptionsByTopicData;

    const CLASS: &'static str = "AsyncAws\\Sns\\Result\\ListSubscriptionsByTopicResponse";

    fn from_lazy(lazy: LazyResult<ListSubscriptionsByTopicData>) -> Self {
        Self(PagedResult::without_source(lazy))
    }
}

impl Paginated for ListSubscriptionsByTopicResponse {
    type Client = SnsClient;
    type Input = ListSubscriptionsByTopicInput;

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
        client.list_subscriptions_by_topic(input)
    }
}
