//! The result of `UpdateTable`.
//!
//! Upstream: async-aws/dynamo-db src/Result/UpdateTableOutput.php

use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::json;
use php2rs_async_aws_core::result::LazyResult;
use php2rs_async_aws_core::result_type;

use super::read;
use crate::value_object::TableDescription;

/// The fields of `UpdateTableOutput`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpdateTableData {
    /// `TableDescription`.
    pub table_description: Option<TableDescription>,
}

/// `UpdateTableOutput`.
#[derive(Debug)]
pub struct UpdateTableOutput(LazyResult<UpdateTableData>);

result_type!(
    UpdateTableOutput,
    UpdateTableData,
    "AsyncAws\\DynamoDb\\Result\\UpdateTableOutput"
);

impl UpdateTableOutput {
    fn data(&self) -> Result<&UpdateTableData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(UpdateTableData {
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
