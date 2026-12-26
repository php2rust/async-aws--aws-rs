//! The result of `ListTables`.
//!
//! Upstream: async-aws/dynamo-db src/Result/ListTablesOutput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::pagination::{Items, PagedResult, Paginated};
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::{LazyResult, MockableResult, ResultBase};

use crate::dynamo_db_client::DynamoDbClient;
use crate::input::ListTablesInput;

/// The fields of `ListTablesOutput`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListTablesData {
    /// `TableNames`.
    pub table_names: Vec<String>,
    /// `LastEvaluatedTableName`.
    pub last_evaluated_table_name: Option<String>,
}

/// `ListTablesOutput`.
#[derive(Debug)]
pub struct ListTablesOutput(PagedResult<ListTablesData, DynamoDbClient, ListTablesInput>);

impl ListTablesOutput {
    /// `new ListTablesOutput($response, $client, $input)`.
    #[must_use]
    pub const fn new(response: Response, client: DynamoDbClient, input: ListTablesInput) -> Self {
        Self(PagedResult::new(response, client, input))
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.lazy().base()
    }

    fn data(&self) -> Result<&ListTablesData> {
        self.0.lazy().data(|response| {
            let data = response.to_array()?;
            Ok(ListTablesData {
                table_names: json::filled(&data, "TableNames").map_or_default(json::strings),
                last_evaluated_table_name: json::string(&data, "LastEvaluatedTableName"),
            })
        })
    }

    /// `getLastEvaluatedTableName()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_last_evaluated_table_name(&self) -> Result<Option<String>> {
        Ok(self.data()?.last_evaluated_table_name.clone())
    }

    /// `getTableNames($currentPageOnly)`: the items of this page and of the next
    /// ones, which are requested one page ahead.
    pub fn get_table_names(&self, current_page_only: bool) -> Items<'_, Self, String> {
        Items::new(self, current_page_only, |page| {
            Ok(page.data()?.table_names.clone())
        })
    }

    /// `getIterator()`.
    pub fn get_iterator(&self) -> Items<'_, Self, String> {
        self.get_table_names(false)
    }
}

impl MockableResult for ListTablesOutput {
    type Data = ListTablesData;

    const CLASS: &'static str = "AsyncAws\\DynamoDb\\Result\\ListTablesOutput";

    fn from_lazy(lazy: LazyResult<ListTablesData>) -> Self {
        Self(PagedResult::without_source(lazy))
    }
}

impl Paginated for ListTablesOutput {
    type Client = DynamoDbClient;
    type Input = ListTablesInput;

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
        if data.last_evaluated_table_name.is_none() {
            return Ok(None);
        }
        let mut input = input.clone();
        input
            .exclusive_start_table_name
            .clone_from(&data.last_evaluated_table_name);
        Ok(Some(input))
    }

    fn request(client: &Self::Client, input: &Self::Input) -> Result<Self> {
        client.list_tables(input)
    }
}
