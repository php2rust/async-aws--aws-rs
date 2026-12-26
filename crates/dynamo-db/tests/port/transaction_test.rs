//! The reasons of a cancelled transaction, and the token of a request.
//!
//! Upstream: none

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_core::input::Input as _;
use php2rs_async_aws_core::test::SimpleMockedResponse;
use php2rs_async_aws_dynamo_db::DynamoDbClient;
use php2rs_async_aws_dynamo_db::exception::transaction_cancellation_reasons;
use php2rs_async_aws_dynamo_db::input::TransactWriteItemsInput;
use php2rs_compatibility_tools::value::PhpArray;
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory};

fn input() -> TransactWriteItemsInput {
    TransactWriteItemsInput {
        transact_items: Some(Vec::new()),
        ..TransactWriteItemsInput::default()
    }
}

#[test]
fn a_cancelled_transaction_has_reasons() {
    let response = SimpleMockedResponse::new(
        r#"{"__type": "com.amazonaws.dynamodb.v20120810#TransactionCanceledException", "message": "cancelled", "CancellationReasons": [{"Code": "None"}, {"Code": "ConditionalCheckFailed", "Message": "The conditional request failed"}]}"#,
        &[],
        400,
    );
    let http_client = MockHttpClient::new(ResponseFactory::response(response.mock()), None);
    let client = DynamoDbClient::new(
        Configuration::create(&PhpArray::new()).unwrap(),
        Some(Box::new(NullProvider)),
        Some(Shared::new(http_client)),
        None,
    )
    .unwrap();
    let result = client.transact_write_items(&input()).unwrap();
    let error = result.base().resolve(None).unwrap_err();
    assert_eq!(
        error.class(),
        "AsyncAws\\DynamoDb\\Exception\\TransactionCanceledException"
    );
    let reasons = transaction_cancellation_reasons(error.as_http().unwrap());
    let codes: Vec<_> = reasons.iter().map(|reason| reason.get_code()).collect();
    assert_eq!(codes, [Some("None"), Some("ConditionalCheckFailed")]);
}

#[test]
fn a_missing_token_is_a_new_uuid() {
    let body = || {
        let request = input().request().unwrap();
        String::from_utf8(request.get_body().stringify().unwrap()).unwrap()
    };
    let first = body();
    let (_, token) = first.split_once("\"ClientRequestToken\":\"").unwrap();
    let token = &token[..36];
    assert_eq!(token.as_bytes()[14], b'4');
    assert!(!body().contains(token));
}
