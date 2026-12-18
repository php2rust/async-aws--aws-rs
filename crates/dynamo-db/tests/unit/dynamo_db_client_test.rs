//! Upstream: async-aws/dynamo-db tests/Unit/DynamoDbClientTest.php

use async_aws_dynamo_db::enums::key_type;
use async_aws_dynamo_db::input::{
    CreateTableInput, DeleteItemInput, DescribeTableInput, GetItemInput, PutItemInput,
};
use async_aws_dynamo_db::value_object::{AttributeDefinition, AttributeValue, KeySchemaElement};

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
