//! The result of `ListAliases`.
//!
//! Upstream: async-aws/kms src/Result/ListAliasesResponse.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::pagination::{Items, PagedResult, Paginated};
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::{LazyResult, MockableResult, ResultBase};

use super::read;
use crate::input::ListAliasesRequest;
use crate::kms_client::KmsClient;
use crate::value_object::AliasListEntry;

/// The fields of `ListAliasesResponse`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListAliasesData {
    /// `Aliases`.
    pub aliases: Vec<AliasListEntry>,
    /// `NextMarker`.
    pub next_marker: Option<String>,
    /// `Truncated`.
    pub truncated: Option<bool>,
}

/// `ListAliasesResponse`.
#[derive(Debug)]
pub struct ListAliasesResponse(PagedResult<ListAliasesData, KmsClient, ListAliasesRequest>);

impl ListAliasesResponse {
    /// `new ListAliasesResponse($response, $client, $input)`.
    #[must_use]
    pub const fn new(response: Response, client: KmsClient, input: ListAliasesRequest) -> Self {
        Self(PagedResult::new(response, client, input))
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.lazy().base()
    }

    fn data(&self) -> Result<&ListAliasesData> {
        self.0.lazy().data(|response| {
            let data = response.to_array()?;
            Ok(ListAliasesData {
                aliases: json::filled(&data, "Aliases")
                    .map_or_default(|list| json::items(list, read::alias_list_entry)),
                next_marker: json::string(&data, "NextMarker"),
                truncated: json::boolean(&data, "Truncated"),
            })
        })
    }

    /// `getAliases($currentPageOnly)`: the items of this page and of the next
    /// ones, which are requested one page ahead.
    pub fn get_aliases(&self, current_page_only: bool) -> Items<'_, Self, AliasListEntry> {
        Items::new(self, current_page_only, |page| {
            Ok(page.data()?.aliases.clone())
        })
    }

    /// `getNextMarker()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_next_marker(&self) -> Result<Option<String>> {
        Ok(self.data()?.next_marker.clone())
    }

    /// `getTruncated()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_truncated(&self) -> Result<Option<bool>> {
        Ok(self.data()?.truncated)
    }

    /// `getIterator()`.
    pub fn get_iterator(&self) -> Items<'_, Self, AliasListEntry> {
        self.get_aliases(false)
    }
}

impl MockableResult for ListAliasesResponse {
    type Data = ListAliasesData;

    const CLASS: &'static str = "AsyncAws\\Kms\\Result\\ListAliasesResponse";

    fn from_lazy(lazy: LazyResult<ListAliasesData>) -> Self {
        Self(PagedResult::without_source(lazy))
    }
}

impl Paginated for ListAliasesResponse {
    type Client = KmsClient;
    type Input = ListAliasesRequest;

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
        if data.truncated != Some(true) {
            return Ok(None);
        }
        let mut input = input.clone();
        input.marker.clone_from(&data.next_marker);
        Ok(Some(input))
    }

    fn request(client: &Self::Client, input: &Self::Input) -> Result<Self> {
        client.list_aliases(input)
    }
}
