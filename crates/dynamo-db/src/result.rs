//! The results of the ported `DynamoDB` operations, and the `tableExists`
//! waiter.
//!
//! Upstream: async-aws/dynamo-db src/Result/CreateTableOutput.php src/Result/DeleteItemOutput.php src/Result/DescribeTableOutput.php src/Result/GetItemOutput.php src/Result/PutItemOutput.php src/Result/TableExistsWaiter.php

use std::ops::Deref;

use async_aws_core::exception::{HttpException, Result};
use async_aws_core::php;
use async_aws_core::response::Response;
use async_aws_core::result::{LazyResult, MockableResult};
use async_aws_core::waiter::{Waiter, WaiterDefinition, WaiterState};
use php_date::DateTimeImmutable;
use php_value::filter::{FILTER_VALIDATE_BOOLEAN, filter_var};
use php_value::{PhpArray, Value, base64, ops};

use crate::dynamo_db_client::DynamoDbClient;
use crate::enums::{
    billing_mode, global_table_settings_replication_mode, key_type, multi_region_consistency,
    scalar_attribute_type, stream_view_type, table_status,
};
use crate::input::DescribeTableInput;
use crate::value_object::{
    AttributeDefinition, AttributeMap, AttributeValue, BillingModeSummary, Capacity,
    ConsumedCapacity, ItemCollectionMetrics, KeySchemaElement, OnDemandThroughput,
    ProvisionedThroughputDescription, StreamSpecification, TableDescription, VectorCapacity,
};

/// Implements the `Result` part and `MockableResult` of a result struct.
macro_rules! result_type {
    ($result:ident, $data:ident, $class:literal) => {
        impl $result {
            /// The `Result` part.
            #[must_use]
            pub const fn base(&self) -> &async_aws_core::result::ResultBase {
                self.0.base()
            }
        }

        impl MockableResult for $result {
            type Data = $data;

            const CLASS: &'static str = $class;

            fn from_lazy(lazy: LazyResult<$data>) -> Self {
                Self(lazy)
            }
        }
    };
}

/// `$json[$key]` when it is a non-empty array (`!empty($json[$key])`).
fn filled<'a>(json: &'a PhpArray, key: &str) -> Option<&'a PhpArray> {
    php::get(json, key)
        .and_then(php::as_array)
        .filter(|array| !array.is_empty())
}

/// `$json[$key]` when it is set and an array (`isset($json[$key])`).
fn set_array<'a>(json: &'a PhpArray, key: &str) -> Option<&'a PhpArray> {
    php::get(json, key).and_then(php::as_array)
}

/// `isset($json[$key]) ? (float) $json[$key] : null`.
fn float(json: &PhpArray, key: &str) -> Option<f64> {
    php::get(json, key).map(ops::to_float)
}

/// `isset($json[$key]) ? (int) $json[$key] : null`.
fn int(json: &PhpArray, key: &str) -> Option<i64> {
    php::get(json, key).map(ops::to_int)
}

/// `filter_var($value, FILTER_VALIDATE_BOOLEAN)`.
fn boolean(value: &Value) -> bool {
    filter_var(value, FILTER_VALIDATE_BOOLEAN, &Value::Null)
        .is_ok_and(|filtered| filtered.is_truthy())
}

/// `isset($json[$key]) ? filter_var($json[$key], FILTER_VALIDATE_BOOLEAN)
/// : null`.
fn bool_field(json: &PhpArray, key: &str) -> Option<bool> {
    php::get(json, key).map(boolean)
}

/// A string enum field: `UNKNOWN_TO_SDK` for a value the enum does not
/// know.
fn enum_field(
    json: &PhpArray,
    key: &str,
    exists: fn(&str) -> bool,
    unknown: &str,
) -> Option<String> {
    php::get_string(json, key).map(|value| {
        if exists(&value) {
            value
        } else {
            unknown.to_owned()
        }
    })
}

/// `DateTimeImmutable::createFromFormat('U.u', sprintf('%.6F', $value))`
/// of a set field, `null` when it does not parse.
fn date(json: &PhpArray, key: &str) -> Option<DateTimeImmutable> {
    let value = ops::to_float(php::get(json, key)?);
    DateTimeImmutable::create_from_format("U.u", &format!("{value:.6}"), None).ok()
}

/// The strings of a list, without its nulls.
fn strings(json: &PhpArray) -> Vec<String> {
    json.values().filter_map(php::to_string).collect()
}

/// The keys of a map as strings.
fn key_string(key: &php_value::Key) -> String {
    String::from_utf8_lossy(&key.bytes()).into_owned()
}

/// `populateResultAttributeValue()`.
fn attribute_value(json: &PhpArray) -> AttributeValue {
    AttributeValue {
        s: php::get_string(json, "S"),
        n: php::get_string(json, "N"),
        b: php::get_string(json, "B").map(|value| base64::decode(value.as_bytes())),
        ss: set_array(json, "SS").map(strings),
        ns: set_array(json, "NS").map(strings),
        bs: set_array(json, "BS").map(|values| {
            strings(values)
                .iter()
                .map(|value| base64::decode(value.as_bytes()))
                .collect()
        }),
        m: set_array(json, "M").map(attribute_map_of),
        l: set_array(json, "L").map(|values| {
            values
                .values()
                .map(|value| attribute_value(&php::as_array(value).cloned().unwrap_or_default()))
                .collect()
        }),
        null: bool_field(json, "NULL"),
        bool: bool_field(json, "BOOL"),
    }
}

/// `populateResultAttributeMap()` of a map.
fn attribute_map_of(json: &PhpArray) -> AttributeMap {
    json.iter()
        .map(|(name, value)| {
            (
                key_string(name),
                attribute_value(&php::as_array(value).cloned().unwrap_or_default()),
            )
        })
        .collect()
}

/// `empty($data[$key]) ? [] : populateResultAttributeMap($data[$key])`.
pub(crate) fn attribute_map(data: &PhpArray, key: &str) -> AttributeMap {
    filled(data, key).map_or_else(Vec::new, attribute_map_of)
}

fn capacity(json: &PhpArray) -> Capacity {
    Capacity {
        read_capacity_units: float(json, "ReadCapacityUnits"),
        write_capacity_units: float(json, "WriteCapacityUnits"),
        capacity_units: float(json, "CapacityUnits"),
    }
}

fn capacity_map(json: &PhpArray) -> Vec<(String, Capacity)> {
    json.iter()
        .map(|(name, value)| {
            (
                key_string(name),
                capacity(&php::as_array(value).cloned().unwrap_or_default()),
            )
        })
        .collect()
}

fn vector_capacity_map(json: &PhpArray) -> Vec<(String, VectorCapacity)> {
    json.iter()
        .map(|(name, value)| {
            let value = php::as_array(value).cloned().unwrap_or_default();
            (
                key_string(name),
                VectorCapacity {
                    vector_search_request_bytes: float(&value, "VectorSearchRequestBytes"),
                    vector_write_request_bytes: float(&value, "VectorWriteRequestBytes"),
                },
            )
        })
        .collect()
}

fn consumed_capacity(json: &PhpArray) -> ConsumedCapacity {
    ConsumedCapacity {
        table_name: php::get_string(json, "TableName"),
        capacity_units: float(json, "CapacityUnits"),
        read_capacity_units: float(json, "ReadCapacityUnits"),
        write_capacity_units: float(json, "WriteCapacityUnits"),
        table: filled(json, "Table").map(capacity),
        local_secondary_indexes: set_array(json, "LocalSecondaryIndexes").map(capacity_map),
        global_secondary_indexes: set_array(json, "GlobalSecondaryIndexes").map(capacity_map),
        vector_indexes: set_array(json, "VectorIndexes").map(vector_capacity_map),
    }
}

fn item_collection_metrics(json: &PhpArray) -> ItemCollectionMetrics {
    ItemCollectionMetrics {
        item_collection_key: set_array(json, "ItemCollectionKey").map(attribute_map_of),
        size_estimate_range_gb: set_array(json, "SizeEstimateRangeGB").map(|values| {
            values
                .values()
                .filter(|value| !matches!(value, Value::Null))
                .map(ops::to_float)
                .collect()
        }),
    }
}

/// A list of objects, each read from its array.
fn list_of<T>(json: &PhpArray, read: impl Fn(&PhpArray) -> T) -> Vec<T> {
    json.values()
        .map(|value| read(&php::as_array(value).cloned().unwrap_or_default()))
        .collect()
}

fn table_description(json: &PhpArray) -> TableDescription {
    TableDescription {
        attribute_definitions: set_array(json, "AttributeDefinitions").map(|values| {
            list_of(values, |json| AttributeDefinition {
                attribute_name: php::get_string(json, "AttributeName").unwrap_or_default(),
                attribute_type: enum_field(
                    json,
                    "AttributeType",
                    scalar_attribute_type::exists,
                    scalar_attribute_type::UNKNOWN_TO_SDK,
                )
                .unwrap_or_else(|| scalar_attribute_type::UNKNOWN_TO_SDK.to_owned()),
            })
        }),
        table_name: php::get_string(json, "TableName"),
        key_schema: set_array(json, "KeySchema").map(|values| {
            list_of(values, |json| KeySchemaElement {
                attribute_name: php::get_string(json, "AttributeName").unwrap_or_default(),
                key_type: enum_field(json, "KeyType", key_type::exists, key_type::UNKNOWN_TO_SDK)
                    .unwrap_or_else(|| key_type::UNKNOWN_TO_SDK.to_owned()),
            })
        }),
        table_status: enum_field(
            json,
            "TableStatus",
            table_status::exists,
            table_status::UNKNOWN_TO_SDK,
        ),
        creation_date_time: date(json, "CreationDateTime"),
        provisioned_throughput: filled(json, "ProvisionedThroughput").map(|json| {
            ProvisionedThroughputDescription {
                last_increase_date_time: date(json, "LastIncreaseDateTime"),
                last_decrease_date_time: date(json, "LastDecreaseDateTime"),
                number_of_decreases_today: int(json, "NumberOfDecreasesToday"),
                read_capacity_units: int(json, "ReadCapacityUnits"),
                write_capacity_units: int(json, "WriteCapacityUnits"),
            }
        }),
        table_size_bytes: int(json, "TableSizeBytes"),
        item_count: int(json, "ItemCount"),
        table_arn: php::get_string(json, "TableArn"),
        table_id: php::get_string(json, "TableId"),
        billing_mode_summary: filled(json, "BillingModeSummary").map(|json| BillingModeSummary {
            billing_mode: enum_field(
                json,
                "BillingMode",
                billing_mode::exists,
                billing_mode::UNKNOWN_TO_SDK,
            ),
            last_update_to_pay_per_request_date_time: date(
                json,
                "LastUpdateToPayPerRequestDateTime",
            ),
        }),
        stream_specification: filled(json, "StreamSpecification").map(|json| StreamSpecification {
            stream_enabled: boolean(php::get(json, "StreamEnabled").unwrap_or(&Value::Null)),
            stream_view_type: enum_field(
                json,
                "StreamViewType",
                stream_view_type::exists,
                stream_view_type::UNKNOWN_TO_SDK,
            ),
        }),
        latest_stream_label: php::get_string(json, "LatestStreamLabel"),
        latest_stream_arn: php::get_string(json, "LatestStreamArn"),
        global_table_version: php::get_string(json, "GlobalTableVersion"),
        global_table_settings_replication_mode: enum_field(
            json,
            "GlobalTableSettingsReplicationMode",
            global_table_settings_replication_mode::exists,
            global_table_settings_replication_mode::UNKNOWN_TO_SDK,
        ),
        deletion_protection_enabled: bool_field(json, "DeletionProtectionEnabled"),
        on_demand_throughput: filled(json, "OnDemandThroughput").map(|json| OnDemandThroughput {
            max_read_request_units: int(json, "MaxReadRequestUnits"),
            max_write_request_units: int(json, "MaxWriteRequestUnits"),
        }),
        multi_region_consistency: enum_field(
            json,
            "MultiRegionConsistency",
            multi_region_consistency::exists,
            multi_region_consistency::UNKNOWN_TO_SDK,
        ),
    }
}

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
                table_description: filled(&response.to_array()?, "TableDescription")
                    .map(table_description),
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
                table: filled(&response.to_array()?, "Table").map(table_description),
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
            attributes: attribute_map(&data, "Attributes"),
            consumed_capacity: filled(&data, "ConsumedCapacity").map(consumed_capacity),
            item_collection_metrics: filled(&data, "ItemCollectionMetrics")
                .map(item_collection_metrics),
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
                item: attribute_map(&data, "Item"),
                consumed_capacity: filled(&data, "ConsumedCapacity").map(consumed_capacity),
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
            let status = set_array(&data, "Table").and_then(|table| php::get(table, "TableStatus"));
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
        self.client.describe_table_response(&self.input)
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
