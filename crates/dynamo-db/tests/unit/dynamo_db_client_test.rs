//! Upstream: async-aws/dynamo-db tests/Unit/DynamoDbClientTest.php

use php2rs_async_aws_dynamo_db::enums::key_type;
use php2rs_async_aws_dynamo_db::input::{
    BatchGetItemInput, BatchWriteItemInput, CreateTableInput, DeleteItemInput, DeleteTableInput,
    DescribeTableInput, ExecuteStatementInput, GetItemInput, ListTablesInput, PutItemInput,
    QueryInput, ScanInput, TransactWriteItemsInput, UpdateItemInput, UpdateTableInput,
    UpdateTimeToLiveInput,
};
use php2rs_async_aws_dynamo_db::value_object::{
    AttributeDefinition, AttributeValue, KeySchemaElement, KeysAndAttributes, Put,
    TimeToLiveSpecification, TransactWriteItem, WriteRequest,
};

use crate::support::client;

/// `['ID' => ['S' => 'foobar']]`.
fn key() -> Vec<(String, AttributeValue)> {
    vec![("ID".to_owned(), AttributeValue::string("foobar"))]
}

#[test]
fn testCreateTable() {
    let input = CreateTableInput {
        attribute_definitions: Some(vec![AttributeDefinition::new("ForumName", "S")]),
        table_name: Some("Foobar".to_owned()),
        key_schema: Some(vec![
            KeySchemaElement::new("ForumName", key_type::HASH),
            KeySchemaElement::new("Subject", key_type::RANGE),
        ]),
        ..CreateTableInput::default()
    };
    let result = client().create_table(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testDeleteItem() {
    let input = DeleteItemInput {
        table_name: Some("Foobar".to_owned()),
        key: Some(key()),
        ..DeleteItemInput::default()
    };
    let result = client().delete_item(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testDescribeTable() {
    let input = DescribeTableInput {
        table_name: Some("Foobar".to_owned()),
        ..DescribeTableInput::default()
    };
    let result = client().describe_table(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testGetItem() {
    let input = GetItemInput {
        table_name: Some("Foobar".to_owned()),
        key: Some(key()),
        ..GetItemInput::default()
    };
    let result = client().get_item(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testPutItem() {
    // Upstream also passes 'Key', which PutItemInput ignores.
    let input = PutItemInput {
        table_name: Some("Foobar".to_owned()),
        item: Some(vec![(
            "Name".to_owned(),
            AttributeValue::string("Amazon DynamoDB"),
        )]),
        ..PutItemInput::default()
    };
    let result = client().put_item(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testTableExists() {
    let input = DescribeTableInput {
        table_name: Some("Foobar".to_owned()),
        ..DescribeTableInput::default()
    };
    let result = client().table_exists(&input).unwrap();
    assert!(!result.info().unwrap().resolved);
}

#[test]
fn testBatchGetItem() {
    let input = BatchGetItemInput {
        request_items: Some(vec![(
            "change me".to_owned(),
            KeysAndAttributes {
                keys: vec![vec![("change me".to_owned(), AttributeValue::default())]],
                ..KeysAndAttributes::default()
            },
        )]),
        ..BatchGetItemInput::default()
    };
    let result = client().batch_get_item(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testBatchWriteItem() {
    let input = BatchWriteItemInput {
        request_items: Some(vec![(
            "change me".to_owned(),
            vec![WriteRequest::default()],
        )]),
        ..BatchWriteItemInput::default()
    };
    let result = client().batch_write_item(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testDeleteTable() {
    let input = DeleteTableInput {
        table_name: Some("Foobar".to_owned()),
        ..DeleteTableInput::default()
    };
    let result = client().delete_table(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testExecuteStatement() {
    let input = ExecuteStatementInput {
        statement: Some("change me".to_owned()),
        ..ExecuteStatementInput::default()
    };
    let result = client().execute_statement(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testListTables() {
    let input = ListTablesInput::default();
    let result = client().list_tables(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testQuery() {
    let input = QueryInput {
        table_name: Some("Foobar".to_owned()),
        ..QueryInput::default()
    };
    let result = client().query(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testScan() {
    let input = ScanInput {
        table_name: Some("Foobar".to_owned()),
        ..ScanInput::default()
    };
    let result = client().scan(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testTableNotExists() {
    let input = DescribeTableInput {
        table_name: Some("Foobar".to_owned()),
        ..DescribeTableInput::default()
    };
    let result = client().table_not_exists(&input).unwrap();
    assert!(!result.info().unwrap().resolved);
}

#[test]
fn testUpdateItem() {
    let input = UpdateItemInput {
        table_name: Some("Foobar".to_owned()),
        key: Some(vec![("ID".to_owned(), AttributeValue::string("foobar"))]),
        ..UpdateItemInput::default()
    };
    let result = client().update_item(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testUpdateTable() {
    let input = UpdateTableInput {
        table_name: Some("Foobar".to_owned()),
        ..UpdateTableInput::default()
    };
    let result = client().update_table(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testUpdateTimeToLive() {
    let input = UpdateTimeToLiveInput {
        table_name: Some("Foobar".to_owned()),
        time_to_live_specification: Some(TimeToLiveSpecification {
            enabled: false,
            attribute_name: "attribute".to_owned(),
        }),
        ..UpdateTimeToLiveInput::default()
    };
    let result = client().update_time_to_live(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}

#[test]
fn testTransactWriteItems() {
    let input = TransactWriteItemsInput {
        transact_items: Some(vec![TransactWriteItem {
            put: Some(Put {
                table_name: "Foobar".to_owned(),
                item: vec![("Name".to_owned(), AttributeValue::string("Amazon DynamoDB"))],
                ..Put::default()
            }),
            ..TransactWriteItem::default()
        }]),
        ..TransactWriteItemsInput::default()
    };
    let result = client().transact_write_items(&input).unwrap();
    assert!(!result.base().info().unwrap().resolved);
}
