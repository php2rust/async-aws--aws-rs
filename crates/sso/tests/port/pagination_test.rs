//! A result with more than one page: `nextToken` names the next one.
//!
//! Upstream: none

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::test::SimpleMockedResponse;
use php2rs_async_aws_sso::SsoClient;
use php2rs_async_aws_sso::input::ListAccountsRequest;
use php2rs_async_aws_sso::value_object::AccountInfo;
use php2rs_compatibility_tools::value::PhpArray;
use symfony_http_client::mock_http_client::{FactoryItem, MockHttpClient, ResponseFactory};

fn client(pages: &[(&str, i64)]) -> (SsoClient, Shared<MockHttpClient>) {
    let pages: Vec<_> = pages
        .iter()
        .map(|(content, status)| {
            FactoryItem::from(SimpleMockedResponse::new(content, &[], *status).mock())
        })
        .collect();
    let http_client = Shared::new(MockHttpClient::new(ResponseFactory::sequence(pages), None));
    let client = SsoClient::new(
        Configuration::create(&PhpArray::new()).unwrap(),
        Some(Box::new(NullProvider)),
        Some(http_client.clone()),
        None,
    );
    (client.unwrap(), http_client)
}

fn input() -> ListAccountsRequest {
    ListAccountsRequest {
        access_token: Some("token".to_owned()),
        ..ListAccountsRequest::default()
    }
}

fn name(entry: Result<AccountInfo>) -> String {
    entry.unwrap().get_account_name().unwrap().to_owned()
}

const FIRST: (&str, i64) = (
    r#"{"accountList": [{"accountName": "a"}, {"accountName": "b"}], "nextToken": "2"}"#,
    200,
);
const LAST: (&str, i64) = (r#"{"accountList": [{"accountName": "c"}]}"#, 200);

#[test]
fn an_iterator_reads_all_pages() {
    let (client, http_client) = client(&[FIRST, LAST]);
    let result = client.list_accounts(&input()).unwrap();
    let accounts: Vec<_> = result.get_iterator().map(name).collect();
    assert_eq!(accounts, ["a", "b", "c"]);
    assert_eq!(http_client.get_requests_count(), 2);
}

#[test]
fn a_getter_can_read_one_page() {
    let (client, http_client) = client(&[FIRST, LAST]);
    let result = client.list_accounts(&input()).unwrap();
    let accounts: Vec<_> = result.get_account_list(true).map(name).collect();
    assert_eq!(accounts, ["a", "b"]);
    assert_eq!(http_client.get_requests_count(), 1);
}

#[test]
fn an_error_of_a_later_page_ends_the_iterator() {
    let (client, _) = client(&[FIRST, ("{}", 500)]);
    let result = client.list_accounts(&input()).unwrap();
    let mut accounts = result.get_iterator();
    assert_eq!(name(accounts.next().unwrap()), "a");
    assert_eq!(name(accounts.next().unwrap()), "b");
    assert_eq!(accounts.next().unwrap().unwrap_err().get_code(), 500);
    assert!(accounts.next().is_none());
}
