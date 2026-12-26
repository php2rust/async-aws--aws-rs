//! The results of the ported `DynamoDB` operations, and the `tableExists`
//! waiter.
//!
//! Upstream: async-aws/dynamo-db src/Result/CreateTableOutput.php src/Result/DeleteItemOutput.php src/Result/DescribeTableOutput.php src/Result/GetItemOutput.php src/Result/PutItemOutput.php src/Result/TableExistsWaiter.php src/Result/TableNotExistsWaiter.php

mod batch_get_item_output;
mod batch_write_item_output;
mod delete_table_output;
mod describe_endpoints_response;
mod execute_statement_output;
mod list_tables_output;
mod query_output;
pub(crate) mod read;
mod scan_output;
mod transact_write_items_output;
mod update_item_output;
mod update_table_output;
mod update_time_to_live_output;

pub use batch_get_item_output::{BatchGetItemData, BatchGetItemOutput};
pub use batch_write_item_output::{BatchWriteItemData, BatchWriteItemOutput};
pub use delete_table_output::{DeleteTableData, DeleteTableOutput};
pub use describe_endpoints_response::{DescribeEndpointsData, DescribeEndpointsResponse};
pub use execute_statement_output::{ExecuteStatementData, ExecuteStatementOutput};
pub use list_tables_output::{ListTablesData, ListTablesOutput};
pub use query_output::{QueryData, QueryOutput};
pub use scan_output::{ScanData, ScanOutput};
pub use transact_write_items_output::{TransactWriteItemsData, TransactWriteItemsOutput};
pub use update_item_output::{UpdateItemData, UpdateItemOutput};
pub use update_table_output::{UpdateTableData, UpdateTableOutput};
pub use update_time_to_live_output::{UpdateTimeToLiveData, UpdateTimeToLiveOutput};

use std::ops::Deref;

use php2rs_async_aws_core::exception::{HttpException, Result};
use php2rs_async_aws_core::response::Response;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;
use php2rs_async_aws_core::waiter::{Waiter, WaiterDefinition, WaiterState};
use php2rs_async_aws_core::{json, php};
use php2rs_compatibility_tools::value::Value;

use crate::dynamo_db_client::DynamoDbClient;
use crate::input::DescribeTableInput;
use crate::value_object::{
    AttributeMap, ConsumedCapacity, ItemCollectionMetrics, TableDescription,
};

/// The fields of `CreateTableOutput`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CreateTableData {
    /// `TableDescription`.
    pub table_description: Option<TableDescription>,
}

/// `CreateTableOutput`.
#[derive(Debug)]
pub struct CreateTableOutput(LazyResult<CreateTableData>);

result_type!(
    CreateTableOutput,
    CreateTableData,
    "AsyncAws\\DynamoDb\\Result\\CreateTableOutput"
);

impl CreateTableOutput {
    /// `getTableDescription()`.
    pub fn get_table_description(&self) -> Result<Option<TableDescription>> {
        let data = self.0.data(|response| {
            Ok(CreateTableData {
                table_description: json::filled(&response.to_array()?, "TableDescription")
                    .map(read::table_description),
            })
        })?;
        Ok(data.table_description.clone())
    }
}

/// The fields of `DescribeTableOutput`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DescribeTableData {
    /// `Table`.
    pub table: Option<TableDescription>,
}

/// `DescribeTableOutput`.
#[derive(Debug)]
pub struct DescribeTableOutput(LazyResult<DescribeTableData>);

result_type!(
    DescribeTableOutput,
    DescribeTableData,
    "AsyncAws\\DynamoDb\\Result\\DescribeTableOutput"
);

impl DescribeTableOutput {
    /// `getTable()`.
    pub fn get_table(&self) -> Result<Option<TableDescription>> {
        let data = self.0.data(|response| {
            Ok(DescribeTableData {
                table: json::filled(&response.to_array()?, "Table").map(read::table_description),
            })
        })?;
        Ok(data.table.clone())
    }
}

/// The fields of `PutItemOutput` and `DeleteItemOutput`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemWriteData {
    /// `Attributes`.
    pub attributes: AttributeMap,
    /// `ConsumedCapacity`.
    pub consumed_capacity: Option<ConsumedCapacity>,
    /// `ItemCollectionMetrics`.
    pub item_collection_metrics: Option<ItemCollectionMetrics>,
}

impl ItemWriteData {
    fn populate(response: &Response) -> Result<Self> {
        let data = response.to_array()?;
        Ok(Self {
            attributes: json::filled(&data, "Attributes").map_or_default(read::attribute_map),
            consumed_capacity: json::filled(&data, "ConsumedCapacity").map(read::consumed_capacity),
            item_collection_metrics: json::filled(&data, "ItemCollectionMetrics")
                .map(read::item_collection_metrics),
        })
    }
}

/// The getters of `PutItemOutput` and `DeleteItemOutput`.
macro_rules! item_write_output {
    ($output:ident, $class:literal) => {
        #[doc = concat!("`", stringify!($output), "`.")]
        #[derive(Debug)]
        pub struct $output(LazyResult<ItemWriteData>);

        result_type!($output, ItemWriteData, $class);

        impl $output {
            /// `getAttributes()`.
            pub fn get_attributes(&self) -> Result<AttributeMap> {
                Ok(self.0.data(ItemWriteData::populate)?.attributes.clone())
            }

            /// `getConsumedCapacity()`.
            pub fn get_consumed_capacity(&self) -> Result<Option<ConsumedCapacity>> {
                Ok(self
                    .0
                    .data(ItemWriteData::populate)?
                    .consumed_capacity
                    .clone())
            }

            /// `getItemCollectionMetrics()`.
            pub fn get_item_collection_metrics(&self) -> Result<Option<ItemCollectionMetrics>> {
                Ok(self
                    .0
                    .data(ItemWriteData::populate)?
                    .item_collection_metrics
                    .clone())
            }
        }
    };
}

item_write_output!(PutItemOutput, "AsyncAws\\DynamoDb\\Result\\PutItemOutput");
item_write_output!(
    DeleteItemOutput,
    "AsyncAws\\DynamoDb\\Result\\DeleteItemOutput"
);

/// The fields of `GetItemOutput`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GetItemData {
    /// `Item`.
    pub item: AttributeMap,
    /// `ConsumedCapacity`.
    pub consumed_capacity: Option<ConsumedCapacity>,
}

/// `GetItemOutput`.
#[derive(Debug)]
pub struct GetItemOutput(LazyResult<GetItemData>);

result_type!(
    GetItemOutput,
    GetItemData,
    "AsyncAws\\DynamoDb\\Result\\GetItemOutput"
);

impl GetItemOutput {
    fn data(&self) -> Result<&GetItemData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(GetItemData {
                item: json::filled(&data, "Item").map_or_default(read::attribute_map),
                consumed_capacity: json::filled(&data, "ConsumedCapacity")
                    .map(read::consumed_capacity),
            })
        })
    }

    /// `getItem()`.
    pub fn get_item(&self) -> Result<AttributeMap> {
        Ok(self.data()?.item.clone())
    }

    /// `getConsumedCapacity()`.
    pub fn get_consumed_capacity(&self) -> Result<Option<ConsumedCapacity>> {
        Ok(self.data()?.consumed_capacity.clone())
    }
}

/// `TableExistsWaiter`'s state logic: the `DescribeTable` request, sent
/// again until the table is `ACTIVE`.
struct TableExists {
    client: DynamoDbClient,
    input: DescribeTableInput,
}

impl WaiterDefinition for TableExists {
    fn wait_timeout(&self) -> f64 {
        500.0
    }

    fn wait_delay(&self) -> f64 {
        20.0
    }

    fn extract_state(
        &self,
        response: &Response,
        exception: Option<&HttpException>,
    ) -> Result<WaiterState> {
        if response.get_status_code()? == 200 {
            let data = response.to_array()?;
            let status =
                json::array(&data, "Table").and_then(|table| php::get(table, "TableStatus"));
            if matches!(status, Some(Value::String(status)) if status.as_bytes() == b"ACTIVE") {
                return Ok(WaiterState::Success);
            }
        }
        if exception
            .is_some_and(|exception| exception.get_aws_code() == Some("ResourceNotFoundException"))
        {
            return Ok(WaiterState::Pending);
        }
        Ok(if exception.is_none() {
            WaiterState::Pending
        } else {
            WaiterState::Failure
        })
    }

    fn refresh_state(&self) -> Result<Response> {
        self.client.describe_table_response(&self.input, false)
    }
}

/// `TableExistsWaiter`.
pub struct TableExistsWaiter(Waiter);

impl TableExistsWaiter {
    /// `new TableExistsWaiter($response, $client, $input)`.
    #[must_use]
    pub(crate) fn new(
        response: Response,
        client: DynamoDbClient,
        input: DescribeTableInput,
    ) -> Self {
        Self(Waiter::new(
            response,
            Box::new(TableExists { client, input }),
        ))
    }
}

impl From<Waiter> for TableExistsWaiter {
    fn from(waiter: Waiter) -> Self {
        Self(waiter)
    }
}

impl Deref for TableExistsWaiter {
    type Target = Waiter;

    fn deref(&self) -> &Waiter {
        &self.0
    }
}

/// `TableNotExistsWaiter`'s state logic: the `DescribeTable` request,
/// sent again until the table is gone.
struct TableNotExists {
    client: DynamoDbClient,
    input: DescribeTableInput,
}

impl WaiterDefinition for TableNotExists {
    fn wait_timeout(&self) -> f64 {
        500.0
    }

    fn wait_delay(&self) -> f64 {
        20.0
    }

    fn extract_state(
        &self,
        _response: &Response,
        exception: Option<&HttpException>,
    ) -> Result<WaiterState> {
        Ok(match exception {
            None => WaiterState::Pending,
            Some(exception) if exception.get_aws_code() == Some("ResourceNotFoundException") => {
                WaiterState::Success
            }
            Some(_) => WaiterState::Failure,
        })
    }

    fn refresh_state(&self) -> Result<Response> {
        self.client.describe_table_response(&self.input, false)
    }
}

/// `TableNotExistsWaiter`.
pub struct TableNotExistsWaiter(Waiter);

impl TableNotExistsWaiter {
    /// `new TableNotExistsWaiter($response, $client, $input)`.
    #[must_use]
    pub(crate) fn new(
        response: Response,
        client: DynamoDbClient,
        input: DescribeTableInput,
    ) -> Self {
        Self(Waiter::new(
            response,
            Box::new(TableNotExists { client, input }),
        ))
    }
}

impl From<Waiter> for TableNotExistsWaiter {
    fn from(waiter: Waiter) -> Self {
        Self(waiter)
    }
}

impl Deref for TableNotExistsWaiter {
    type Target = Waiter;

    fn deref(&self) -> &Waiter {
        &self.0
    }
}
