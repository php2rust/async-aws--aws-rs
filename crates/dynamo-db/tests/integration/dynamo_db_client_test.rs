//! Upstream: async-aws/dynamo-db tests/Integration/DynamoDbClientTest.php

use php2rs_async_aws_dynamo_db::enums::{
    key_type, return_consumed_capacity, scalar_attribute_type,
};
use php2rs_async_aws_dynamo_db::input::{
    BatchGetItemInput, BatchWriteItemInput, CreateTableInput, DeleteItemInput, DeleteTableInput,
    DescribeTableInput, ExecuteStatementInput, GetItemInput, ListTablesInput, PutItemInput,
    QueryInput, ScanInput, TransactWriteItemsInput, UpdateItemInput, UpdateTableInput,
    UpdateTimeToLiveInput,
};
use php2rs_async_aws_dynamo_db::value_object::{
    AttributeDefinition, AttributeValue, KeySchemaElement, KeysAndAttributes,
    ProvisionedThroughput, Put, PutRequest, TimeToLiveSpecification, TransactWriteItem,
    WriteRequest,
};

use crate::integration::{Table, client_with};
use crate::support::entry;

fn demo_table() -> CreateTableInput {
    CreateTableInput {
        table_name: Some("demo".to_owned()),
        attribute_definitions: Some(vec![AttributeDefinition::new(
            "ForumName",
            scalar_attribute_type::S,
        )]),
        key_schema: Some(vec![KeySchemaElement::new("ForumName", key_type::HASH)]),
        provisioned_throughput: Some(ProvisionedThroughput {
            read_capacity_units: 5,
            write_capacity_units: 5,
        }),
        ..CreateTableInput::default()
    }
}

fn describe(name: &str) -> DescribeTableInput {
    DescribeTableInput {
        table_name: Some(name.to_owned()),
        ..DescribeTableInput::default()
    }
}

#[test]
fn testBatchGetItem() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = BatchGetItemInput {
        request_items: Some(vec![(
            table.name.clone(),
            KeysAndAttributes {
                keys: vec![vec![
                    (
                        "ForumName".to_owned(),
                        AttributeValue::string("Amazon DynamoDB"),
                    ),
                    (
                        "Subject".to_owned(),
                        AttributeValue::string("Maximum number of items?"),
                    ),
                ]],
                projection_expression: Some("Tags, Message".to_owned()),
                ..KeysAndAttributes::default()
            },
        )]),
        return_consumed_capacity: Some("TOTAL".to_owned()),
        ..BatchGetItemInput::default()
    };
    let result = table.client.batch_get_item(&input).unwrap();
    result.base().resolve(None).unwrap();
    assert_eq!(
        result.get_unprocessed_keys().unwrap(),
        [] as [(String, KeysAndAttributes); 0]
    );
    let responses = result.get_responses().unwrap();
    let thread_result = entry(&responses, &table.name);
    assert_eq!(
        entry(&thread_result[0], "Message").get_s(),
        Some("What is the maximum number of items?")
    );
}

#[test]
fn testBatchWriteItem() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = BatchWriteItemInput {
        request_items: Some(vec![(
            table.name.clone(),
            vec![WriteRequest {
                put_request: Some(PutRequest {
                    item: vec![
                        (
                            "LastPostDateTime".to_owned(),
                            AttributeValue::string("201303190422"),
                        ),
                        (
                            "Tags".to_owned(),
                            AttributeValue {
                                ss: Some(vec![
                                    "Update".to_owned(),
                                    "Multiple Items".to_owned(),
                                    "HelpMe".to_owned(),
                                ]),
                                ..AttributeValue::default()
                            },
                        ),
                        (
                            "ForumName".to_owned(),
                            AttributeValue::string("Amazon DynamoDB"),
                        ),
                        (
                            "Message".to_owned(),
                            AttributeValue::string("What is the maximum number of items?"),
                        ),
                        (
                            "Subject".to_owned(),
                            AttributeValue::string("Maximum number of items?"),
                        ),
                        (
                            "LastPostedBy".to_owned(),
                            AttributeValue::string("fred@example.com"),
                        ),
                    ],
                }),
                ..WriteRequest::default()
            }],
        )]),
        return_consumed_capacity: Some("TOTAL".to_owned()),
        ..BatchWriteItemInput::default()
    };
    let result = table.client.batch_write_item(&input).unwrap();
    result.base().resolve(None).unwrap();
    let capacity = &result.get_consumed_capacity().unwrap()[0];
    assert_eq!(capacity.get_table_name(), Some(table.name.as_str()));
}

#[test]
fn testCreateTable() {
    let Some(table) = Table::create() else {
        return;
    };
    let result = table.client.create_table(&demo_table()).unwrap();
    result.base().resolve(None).unwrap();
    let description = result.get_table_description().unwrap().unwrap();
    let exists = table
        .client
        .table_exists(&describe("demo"))
        .unwrap()
        .is_success();
    table
        .client
        .delete_table(&DeleteTableInput {
            table_name: Some("demo".to_owned()),
            ..DeleteTableInput::default()
        })
        .unwrap()
        .base()
        .resolve(None)
        .unwrap();

    assert_eq!(
        description.get_table_arn(),
        Some("arn:aws:dynamodb:us-east-1:000000000000:table/demo")
    );
    assert_eq!(description.get_item_count(), Some(0));
    assert!(exists.unwrap());
}

#[test]
fn testDeleteItem() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = DeleteItemInput {
        table_name: Some(table.name.clone()),
        key: Some(vec![
            (
                "ForumName".to_owned(),
                AttributeValue::string("Amazon DynamoDB"),
            ),
            (
                "Subject".to_owned(),
                AttributeValue::string("How do I update multiple items?"),
            ),
        ]),
        return_values: Some("ALL_OLD".to_owned()),
        condition_expression: Some("attribute_not_exists(Replies)".to_owned()),
        ..DeleteItemInput::default()
    };
    let result = table.client.delete_item(&input).unwrap();
    result.base().resolve(None).unwrap();
    assert_eq!(result.base().info().unwrap().status, 200);
}

#[test]
fn testDeleteTable() {
    let Some(table) = Table::create() else {
        return;
    };
    table
        .client
        .create_table(&demo_table())
        .unwrap()
        .base()
        .resolve(None)
        .unwrap();
    let result = table
        .client
        .delete_table(&DeleteTableInput {
            table_name: Some("demo".to_owned()),
            ..DeleteTableInput::default()
        })
        .unwrap();
    result.base().resolve(None).unwrap();

    assert!(
        !table
            .client
            .table_exists(&describe("demo"))
            .unwrap()
            .is_success()
            .unwrap()
    );
}

#[test]
fn testDescribeTable() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = DescribeTableInput {
        table_name: Some(table.name.clone()),
        ..DescribeTableInput::default()
    };
    let result = table.client.describe_table(&input).unwrap();
    assert_eq!(
        result.get_table().unwrap().unwrap().get_table_name(),
        Some(table.name.as_str())
    );
}

#[test]
fn testExecuteStatement() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = ExecuteStatementInput {
        statement: Some(format!(
            "SELECT * FROM \"{}\" WHERE ForumName = ?",
            table.name
        )),
        parameters: Some(vec![AttributeValue::string("Amazon DynamoDB")]),
        consistent_read: Some(true),
        ..ExecuteStatementInput::default()
    };
    let result = table.client.execute_statement(&input).unwrap();
    result.base().resolve(None).unwrap();
    assert_eq!(result.get_items().unwrap().len(), 2);
}

#[test]
fn testGetItem() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = GetItemInput {
        table_name: Some(table.name.clone()),
        key: Some(vec![
            (
                "ForumName".to_owned(),
                AttributeValue::string("Amazon DynamoDB"),
            ),
            (
                "Subject".to_owned(),
                AttributeValue::string("How do I update multiple items?"),
            ),
        ]),
        consistent_read: Some(true),
        return_consumed_capacity: Some("TOTAL".to_owned()),
        projection_expression: Some("LastPostDateTime, Message, Tags".to_owned()),
        ..GetItemInput::default()
    };
    let result = table.client.get_item(&input).unwrap();
    assert!(
        result
            .get_item()
            .unwrap()
            .iter()
            .any(|(name, _)| name == "Message")
    );
    assert_eq!(
        entry(&result.get_item().unwrap(), "Message").get_s(),
        Some("I want to update multiple items in a single call. What's the best way to do that?")
    );
}

#[test]
fn testListTables() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = ListTablesInput {
        exclusive_start_table_name: Some("Thr".to_owned()),
        limit: Some(5),
        ..ListTablesInput::default()
    };
    let names: Vec<String> = table
        .client
        .list_tables(&input)
        .unwrap()
        .get_table_names(true)
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(names.contains(&table.name));
}

#[test]
fn testPutItem() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = PutItemInput {
        table_name: Some(table.name.clone()),
        item: Some(vec![
            (
                "LastPostDateTime".to_owned(),
                AttributeValue::string("201303190422"),
            ),
            (
                "Tags".to_owned(),
                AttributeValue {
                    ss: Some(vec![
                        "Update".to_owned(),
                        "Multiple Items".to_owned(),
                        "HelpMe".to_owned(),
                    ]),
                    ..AttributeValue::default()
                },
            ),
            (
                "ForumName".to_owned(),
                AttributeValue::string("Amazon DynamoDB"),
            ),
            (
                "Message".to_owned(),
                AttributeValue::string(
                    "I want to update multiple items in a single call. What's the best way to do that?",
                ),
            ),
            (
                "Subject".to_owned(),
                AttributeValue::string("How do I update multiple items?"),
            ),
            (
                "LastPostedBy".to_owned(),
                AttributeValue::string("fred@example.com"),
            ),
        ]),
        return_consumed_capacity: Some(return_consumed_capacity::INDEXES.to_owned()),
        ..PutItemInput::default()
    };
    let result = table.client.put_item(&input).unwrap();
    assert_eq!(
        result
            .get_consumed_capacity()
            .unwrap()
            .unwrap()
            .get_capacity_units(),
        Some(1.0)
    );
}

#[test]
fn testQuery() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = QueryInput {
        table_name: Some(table.name.clone()),
        consistent_read: Some(true),
        key_condition_expression: Some("ForumName = :val".to_owned()),
        expression_attribute_values: Some(vec![(
            ":val".to_owned(),
            AttributeValue::string("Amazon DynamoDB"),
        )]),
        ..QueryInput::default()
    };
    let result = table.client.query(&input).unwrap();
    assert_eq!(result.get_count().unwrap(), Some(2));
    assert_eq!(result.get_scanned_count().unwrap(), Some(2));
}

#[test]
fn testScan() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = ScanInput {
        table_name: Some(table.name.clone()),
        return_consumed_capacity: Some("TOTAL".to_owned()),
        ..ScanInput::default()
    };
    let result = table.client.scan(&input).unwrap();
    assert_eq!(result.get_count().unwrap(), Some(2));
    assert_eq!(result.get_scanned_count().unwrap(), Some(2));
}

#[test]
fn testTableExists() {
    let Some(table) = Table::create() else {
        return;
    };
    assert!(
        table
            .client
            .table_exists(&describe(&table.name))
            .unwrap()
            .is_success()
            .unwrap()
    );
    assert!(
        !table
            .client
            .table_exists(&describe("does-not-exists"))
            .unwrap()
            .is_success()
            .unwrap()
    );
}

#[test]
fn testTableNotExists() {
    let Some(table) = Table::create() else {
        return;
    };
    assert!(
        !table
            .client
            .table_not_exists(&describe(&table.name))
            .unwrap()
            .is_success()
            .unwrap()
    );
    assert!(
        table
            .client
            .table_not_exists(&describe("does-not-exists"))
            .unwrap()
            .is_success()
            .unwrap()
    );
}

#[test]
fn testTransactWriteItems() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = TransactWriteItemsInput {
        transact_items: Some(vec![TransactWriteItem {
            put: Some(Put {
                table_name: table.name.clone(),
                item: vec![
                    (
                        "LastPostDateTime".to_owned(),
                        AttributeValue::string("201303190422"),
                    ),
                    (
                        "Tags".to_owned(),
                        AttributeValue {
                            ss: Some(vec![
                                "Update".to_owned(),
                                "Multiple Items".to_owned(),
                                "HelpMe".to_owned(),
                            ]),
                            ..AttributeValue::default()
                        },
                    ),
                    (
                        "ForumName".to_owned(),
                        AttributeValue::string("Amazon DynamoDB"),
                    ),
                    (
                        "Message".to_owned(),
                        AttributeValue::string(
                            "I want to update multiple items in a single call. What's the best way to do that?",
                        ),
                    ),
                    (
                        "Subject".to_owned(),
                        AttributeValue::string("How do I update multiple items?"),
                    ),
                    (
                        "LastPostedBy".to_owned(),
                        AttributeValue::string("fred@example.com"),
                    ),
                ],
                ..Put::default()
            }),
            ..TransactWriteItem::default()
        }]),
        return_consumed_capacity: Some("TOTAL".to_owned()),
        // Upstream has a fixed token. The server keeps a token for ten
        // minutes, and each run has its own table: so the token is new too.
        client_request_token: Some(table.name.clone()),
        ..TransactWriteItemsInput::default()
    };
    let result = table.client.transact_write_items(&input).unwrap();
    assert_eq!(result.get_consumed_capacity().unwrap().len(), 1);
    assert_eq!(
        result.get_consumed_capacity().unwrap()[0].get_capacity_units(),
        Some(4.0)
    );
}

#[test]
fn testUpdateItem() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = UpdateItemInput {
        table_name: Some(table.name.clone()),
        key: Some(vec![
            (
                "ForumName".to_owned(),
                AttributeValue::string("Amazon DynamoDB"),
            ),
            (
                "Subject".to_owned(),
                AttributeValue::string("Maximum number of items?"),
            ),
        ]),
        update_expression: Some("set LastPostedBy = :val1".to_owned()),
        condition_expression: Some("LastPostedBy = :val2".to_owned()),
        expression_attribute_values: Some(vec![
            (
                ":val1".to_owned(),
                AttributeValue::string("alice@example.com"),
            ),
            (
                ":val2".to_owned(),
                AttributeValue::string("fred@example.com"),
            ),
        ]),
        return_values: Some("ALL_NEW".to_owned()),
        ..UpdateItemInput::default()
    };
    let result = table.client.update_item(&input).unwrap();
    result.base().resolve(None).unwrap();
    assert_eq!(result.base().info().unwrap().status, 200);
}

#[test]
fn testUpdateItemWithList() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = UpdateItemInput {
        table_name: Some(table.name.clone()),
        key: Some(vec![
            (
                "ForumName".to_owned(),
                AttributeValue::string("Amazon DynamoDB"),
            ),
            (
                "Subject".to_owned(),
                AttributeValue::string("Maximum number of items?"),
            ),
        ]),
        update_expression: Some(
            "SET Answers = list_append(if_not_exists(Answers, :emptyList), :newAnswer)".to_owned(),
        ),
        expression_attribute_values: Some(vec![
            (
                ":newAnswer".to_owned(),
                AttributeValue {
                    l: Some(vec![AttributeValue::string("My answer")]),
                    ..AttributeValue::default()
                },
            ),
            (
                ":emptyList".to_owned(),
                AttributeValue {
                    l: Some(vec![]),
                    ..AttributeValue::default()
                },
            ),
        ]),
        return_values: Some("ALL_NEW".to_owned()),
        ..UpdateItemInput::default()
    };
    let result = table.client.update_item(&input).unwrap();
    result.base().resolve(None).unwrap();
    assert_eq!(result.base().info().unwrap().status, 200);
}

#[test]
fn testUpdateTable() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = UpdateTableInput {
        table_name: Some(table.name.clone()),
        provisioned_throughput: Some(ProvisionedThroughput {
            read_capacity_units: 7,
            write_capacity_units: 8,
        }),
        ..UpdateTableInput::default()
    };
    let result = table.client.update_table(&input).unwrap();
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_provisioned_throughput()
            .unwrap()
            .get_read_capacity_units(),
        Some(7)
    );
    assert_eq!(
        result
            .get_table_description()
            .unwrap()
            .unwrap()
            .get_provisioned_throughput()
            .unwrap()
            .get_write_capacity_units(),
        Some(8)
    );
}

#[test]
fn testUpdateTimeToLive() {
    let Some(table) = Table::create() else {
        return;
    };
    let input = UpdateTimeToLiveInput {
        table_name: Some(table.name.clone()),
        time_to_live_specification: Some(TimeToLiveSpecification {
            enabled: true,
            attribute_name: "attribute".to_owned(),
        }),
        ..UpdateTimeToLiveInput::default()
    };
    let result = table.client.update_time_to_live(&input).unwrap();
    result.base().resolve(None).unwrap();
    assert!(
        result
            .get_time_to_live_specification()
            .unwrap()
            .unwrap()
            .get_enabled()
    );
    assert_eq!(
        result
            .get_time_to_live_specification()
            .unwrap()
            .unwrap()
            .get_attribute_name(),
        "attribute"
    );
}

#[test]
fn testDiscoveredEndpoint() {
    let Some(table) = Table::create() else {
        return;
    };
    let client = client_with(&[("endpointDiscoveryEnabled", "true")]).unwrap();
    let input = ListTablesInput {
        exclusive_start_table_name: Some("Thr".to_owned()),
        limit: Some(5),
        ..ListTablesInput::default()
    };
    let names: Vec<String> = client
        .list_tables(&input)
        .unwrap()
        .get_table_names(true)
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(names.contains(&table.name));
}
