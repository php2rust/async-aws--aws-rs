//! Tests of tests/Integration. They need a `LocalStack` server with
//! `dynamodb`: `ASYNC_AWS_TEST_ENDPOINT` names it, for example
//! `http://localhost:4566`. Without the variable they do nothing.
//!
//! Upstream: none

mod dynamo_db_client_test;

use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, process};

use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::Credentials;
use php2rs_async_aws_dynamo_db::DynamoDbClient;
use php2rs_async_aws_dynamo_db::enums::{key_type, projection_type, scalar_attribute_type};
use php2rs_async_aws_dynamo_db::input::{CreateTableInput, DeleteTableInput, PutItemInput};
use php2rs_async_aws_dynamo_db::value_object::{
    AttributeDefinition, AttributeValue, KeySchemaElement, LocalSecondaryIndex, Projection,
    ProvisionedThroughput, Tag,
};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `new DynamoDbClient(['endpoint' => ..., ...], new Credentials('aws_id',
/// 'aws_secret'))`, or `None` without a server.
pub fn client_with(options: &[(&str, &str)]) -> Option<DynamoDbClient> {
    let Ok(endpoint) = env::var("ASYNC_AWS_TEST_ENDPOINT") else {
        eprintln!("skipped: ASYNC_AWS_TEST_ENDPOINT is not set");
        return None;
    };
    let mut configuration = PhpArray::new();
    configuration.insert(Key::from("endpoint"), Value::from(endpoint.as_str()));
    for (name, value) in options {
        configuration.insert(Key::from(*name), Value::from(*value));
    }
    let client = DynamoDbClient::new(
        Configuration::create(&configuration).unwrap(),
        Some(Box::new(Credentials::new(
            "aws_id",
            "aws_secret",
            None,
            None,
        ))),
        None,
        None,
    );
    Some(client.unwrap())
}

fn item(values: &[(&str, &str)]) -> Vec<(String, AttributeValue)> {
    values
        .iter()
        .map(|(name, value)| ((*name).to_owned(), AttributeValue::string(*value)))
        .collect()
}

/// The table of `setUp()`, with its two items; `tearDown()` deletes it.
pub struct Table {
    pub client: DynamoDbClient,
    pub name: String,
}

impl Table {
    /// `setUp()`, or `None` without a server.
    pub fn create() -> Option<Self> {
        static NUMBER: AtomicU32 = AtomicU32::new(0);

        let client = client_with(&[])?;
        let name = format!(
            "Thread{}{}",
            process::id(),
            NUMBER.fetch_add(1, Ordering::Relaxed)
        );
        let string = |name: &str| AttributeDefinition::new(name, scalar_attribute_type::S);
        let hash = KeySchemaElement::new("ForumName", key_type::HASH);
        let input = CreateTableInput {
            attribute_definitions: Some(vec![
                string("ForumName"),
                string("Subject"),
                string("LastPostDateTime"),
            ]),
            table_name: Some(name.clone()),
            key_schema: Some(vec![
                hash.clone(),
                KeySchemaElement::new("Subject", key_type::RANGE),
            ]),
            local_secondary_indexes: Some(vec![LocalSecondaryIndex {
                index_name: "LastPostIndex".to_owned(),
                key_schema: vec![
                    hash,
                    KeySchemaElement::new("LastPostDateTime", key_type::RANGE),
                ],
                projection: Projection {
                    projection_type: Some(projection_type::KEYS_ONLY.to_owned()),
                    ..Projection::default()
                },
            }]),
            provisioned_throughput: Some(ProvisionedThroughput {
                read_capacity_units: 5,
                write_capacity_units: 5,
            }),
            tags: Some(vec![Tag {
                key: "Owner".to_owned(),
                value: "BlueTeam".to_owned(),
            }]),
            ..CreateTableInput::default()
        };
        let result = client.create_table(&input).unwrap();
        result.base().resolve(None).unwrap();

        for (message, subject) in [
            (
                "I want to update multiple items in a single call. What's the best way to do that?",
                "How do I update multiple items?",
            ),
            (
                "What is the maximum number of items?",
                "Maximum number of items?",
            ),
        ] {
            let mut row = item(&[
                ("LastPostDateTime", "201303190422"),
                ("ForumName", "Amazon DynamoDB"),
                ("Message", message),
                ("Subject", subject),
                ("LastPostedBy", "fred@example.com"),
            ]);
            row.push((
                "Tags".to_owned(),
                AttributeValue {
                    ss: Some(vec![
                        "Update".to_owned(),
                        "Multiple Items".to_owned(),
                        "HelpMe".to_owned(),
                    ]),
                    ..AttributeValue::default()
                },
            ));
            let input = PutItemInput {
                table_name: Some(name.clone()),
                item: Some(row),
                condition_expression: Some("ForumName <> :f and Subject <> :s".to_owned()),
                expression_attribute_values: Some(item(&[
                    (":f", "Amazon DynamoDB"),
                    (":s", "How do I update multiple items?"),
                ])),
                ..PutItemInput::default()
            };
            let result = client.put_item(&input).unwrap();
            result.base().resolve(None).unwrap();
        }
        Some(Self { client, name })
    }
}

impl Drop for Table {
    fn drop(&mut self) {
        let input = DeleteTableInput {
            table_name: Some(self.name.clone()),
            ..DeleteTableInput::default()
        };
        if let Ok(result) = self.client.delete_table(&input) {
            let _deleted = result.base().resolve(None);
        }
    }
}
