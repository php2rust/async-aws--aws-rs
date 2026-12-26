//! The result of `Query`.
//!
//! Upstream: async-aws/dynamo-db src/Result/QueryOutput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::pagination::{Items, PagedResult, Paginated};
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::{LazyResult, MockableResult, ResultBase};

use super::read;
use crate::dynamo_db_client::DynamoDbClient;
use crate::input::QueryInput;
use crate::value_object::{AttributeMap, ConsumedCapacity};

/// The fields of `QueryOutput`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueryData {
    /// `Items`.
    pub items: Vec<AttributeMap>,
    /// `Count`.
    pub count: Option<i64>,
    /// `ScannedCount`.
    pub scanned_count: Option<i64>,
    /// `LastEvaluatedKey`.
    pub last_evaluated_key: AttributeMap,
    /// `ConsumedCapacity`.
    pub consumed_capacity: Option<ConsumedCapacity>,
}

/// `QueryOutput`.
#[derive(Debug)]
pub struct QueryOutput(PagedResult<QueryData, DynamoDbClient, QueryInput>);

impl QueryOutput {
    /// `new QueryOutput($response, $client, $input)`.
    #[must_use]
    pub const fn new(response: Response, client: DynamoDbClient, input: QueryInput) -> Self {
        Self(PagedResult::new(response, client, input))
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.lazy().base()
    }

    fn data(&self) -> Result<&QueryData> {
        self.0.lazy().data(|response| {
            let data = response.to_array()?;
            Ok(QueryData {
                items: json::filled(&data, "Items")
                    .map_or_default(|list| json::items(list, read::attribute_map)),
                count: json::int(&data, "Count"),
                scanned_count: json::int(&data, "ScannedCount"),
                last_evaluated_key: json::filled(&data, "LastEvaluatedKey")
                    .map_or_default(read::attribute_map),
                consumed_capacity: json::filled(&data, "ConsumedCapacity")
                    .map(read::consumed_capacity),
            })
        })
    }

    /// `getConsumedCapacity()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_consumed_capacity(&self) -> Result<Option<ConsumedCapacity>> {
        Ok(self.data()?.consumed_capacity.clone())
    }

    /// `getCount()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_count(&self) -> Result<Option<i64>> {
        Ok(self.data()?.count)
    }

    /// `getItems($currentPageOnly)`: the items of this page and of the next
    /// ones, which are requested one page ahead.
    pub fn get_items(&self, current_page_only: bool) -> Items<'_, Self, AttributeMap> {
        Items::new(self, current_page_only, |page| {
            Ok(page.data()?.items.clone())
        })
    }

    /// `getLastEvaluatedKey()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_last_evaluated_key(&self) -> Result<AttributeMap> {
        Ok(self.data()?.last_evaluated_key.clone())
    }

    /// `getScannedCount()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_scanned_count(&self) -> Result<Option<i64>> {
        Ok(self.data()?.scanned_count)
    }

    /// `getIterator()`.
    pub fn get_iterator(&self) -> Items<'_, Self, AttributeMap> {
        self.get_items(false)
    }
}

impl MockableResult for QueryOutput {
    type Data = QueryData;

    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Result\\QueryOutput";

    fn from_lazy(lazy: LazyResult<QueryData>) -> Self {
        Self(PagedResult::without_source(lazy))
    }
}

impl Paginated for QueryOutput {
    type Client = DynamoDbClient;
    type Input = QueryInput;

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
        if data.last_evaluated_key.is_empty() {
            return Ok(None);
        }
        let mut input = input.clone();
        input.exclusive_start_key = Some(data.last_evaluated_key.clone());
        Ok(Some(input))
    }

    fn request(client: &Self::Client, input: &Self::Input) -> Result<Self> {
        client.query(input)
    }
}
