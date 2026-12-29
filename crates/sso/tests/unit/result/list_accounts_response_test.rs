//! Upstream: async-aws/sso tests/Unit/Result/ListAccountsResponseTest.php

use php2rs_async_aws_sso::input::ListAccountsRequest;
use php2rs_async_aws_sso::result::ListAccountsResponse;

use crate::support::{client, response};

const JSON: &str = r#"{
            "nextToken": "eyJuZXh0VG9rZW4iOm51bGx9",
            "accountList": [
                {
                    "accountId": "123456789011",
                    "accountName": "Production",
                    "emailAddress": "aws-prod@example.com"
                },
                {
                    "accountId": "210987654322",
                    "accountName": "Sandbox",
                    "emailAddress": "aws-sandbox@example.com"
                }
            ]
        }"#;

#[test]
fn testListAccountsResponse() {
    let result =
        ListAccountsResponse::new(response(JSON), client(), ListAccountsRequest::default());
    assert_eq!(
        result.get_next_token().unwrap().as_deref(),
        Some("eyJuZXh0VG9rZW4iOm51bGx9")
    );
    let account_list = result
        .get_account_list(true)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(account_list.len(), 2);
    assert_eq!(account_list[0].get_account_id(), Some("123456789011"));
    assert_eq!(account_list[0].get_account_name(), Some("Production"));
    assert_eq!(
        account_list[0].get_email_address(),
        Some("aws-prod@example.com")
    );
    assert_eq!(account_list[1].get_account_id(), Some("210987654322"));
    assert_eq!(account_list[1].get_account_name(), Some("Sandbox"));
    assert_eq!(
        account_list[1].get_email_address(),
        Some("aws-sandbox@example.com")
    );
}
