//! The result of `BatchGetItem`.
//!
//! Upstream: async-aws/dynamo-db src/Result/BatchGetItemOutput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::pagination::{Items, PagedResult, Paginated};
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::{LazyResult, MockableResult, ResultBase};

use super::read;
use crate::dynamo_db_client::DynamoDbClient;
use crate::input::BatchGetItemInput;
use crate::value_object::{AttributeMap, ConsumedCapacity, KeysAndAttributes};

/// The fields of `BatchGetItemOutput`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BatchGetItemData {
    /// `Responses`.
    pub responses: Vec<(String, Vec<AttributeMap>)>,
    /// `UnprocessedKeys`.
    pub unprocessed_keys: Vec<(String, KeysAndAttributes)>,
    /// `ConsumedCapacity`.
    pub consumed_capacity: Vec<ConsumedCapacity>,
}

/// `BatchGetItemOutput`.
#[derive(Debug)]
pub struct BatchGetItemOutput(PagedResult<BatchGetItemData, DynamoDbClient, BatchGetItemInput>);

impl BatchGetItemOutput {
    /// `new BatchGetItemOutput($response, $client, $input)`.
    #[must_use]
    pub const fn new(response: Response, client: DynamoDbClient, input: BatchGetItemInput) -> Self {
        Self(PagedResult::new(response, client, input))
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.lazy().base()
    }

    fn data(&self) -> Result<&BatchGetItemData> {
        self.0.lazy().data(|response| {
            let data = response.to_array()?;
            Ok(BatchGetItemData {
                responses: json::filled(&data, "Responses").map_or_default(|map| {
                    json::entries(map, |list| json::items(list, read::attribute_map))
                }),
                unprocessed_keys: json::filled(&data, "UnprocessedKeys")
                    .map_or_default(|map| json::entries(map, read::keys_and_attributes)),
                consumed_capacity: json::filled(&data, "ConsumedCapacity")
                    .map_or_default(|list| json::items(list, read::consumed_capacity)),
            })
        })
    }

    /// `getConsumedCapacity($currentPageOnly)`: the items of this page and of the next
    /// ones, which are requested one page ahead.
    pub fn get_consumed_capacity(
        &self,
        current_page_only: bool,
    ) -> Items<'_, Self, ConsumedCapacity> {
        Items::new(self, current_page_only, |page| {
            Ok(page.data()?.consumed_capacity.clone())
        })
    }

    /// `getResponses()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_responses(&self) -> Result<Vec<(String, Vec<AttributeMap>)>> {
        Ok(self.data()?.responses.clone())
    }

    /// `getUnprocessedKeys()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_unprocessed_keys(&self) -> Result<Vec<(String, KeysAndAttributes)>> {
        Ok(self.data()?.unprocessed_keys.clone())
    }

    /// `getIterator()`.
    pub fn get_iterator(&self) -> Items<'_, Self, ConsumedCapacity> {
        self.get_consumed_capacity(false)
    }
}

impl MockableResult for BatchGetItemOutput {
    type Data = BatchGetItemData;

    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Result\\BatchGetItemOutput";

    fn from_lazy(lazy: LazyResult<BatchGetItemData>) -> Self {
        Self(PagedResult::without_source(lazy))
    }
}

impl Paginated for BatchGetItemOutput {
    type Client = DynamoDbClient;
    type Input = BatchGetItemInput;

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
        if data.unprocessed_keys.is_empty() {
            return Ok(None);
        }
        let mut input = input.clone();
        input.request_items = Some(data.unprocessed_keys.clone());
        Ok(Some(input))
    }

    fn request(client: &Self::Client, input: &Self::Input) -> Result<Self> {
        client.batch_get_item(input)
    }
}
