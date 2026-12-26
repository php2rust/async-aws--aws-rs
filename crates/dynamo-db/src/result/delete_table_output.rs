//! The result of `DeleteTable`.
//!
//! Upstream: async-aws/dynamo-db src/Result/DeleteTableOutput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::value_object::TableDescription;

/// The fields of `DeleteTableOutput`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeleteTableData {
    /// `TableDescription`.
    pub table_description: Option<TableDescription>,
}

/// `DeleteTableOutput`.
#[derive(Debug)]
pub struct DeleteTableOutput(LazyResult<DeleteTableData>);

result_type!(
    DeleteTableOutput,
    DeleteTableData,
    "AsyncAws\\DynamoDb\\Result\\DeleteTableOutput"
);

impl DeleteTableOutput {
    fn data(&self) -> Result<&DeleteTableData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(DeleteTableData {
                table_description: json::filled(&data, "TableDescription")
                    .map(read::table_description),
            })
        })
    }

    /// `getTableDescription()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_table_description(&self) -> Result<Option<TableDescription>> {
        Ok(self.data()?.table_description.clone())
    }
}
