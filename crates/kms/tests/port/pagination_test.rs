//! A result with more than one page: `Truncated` says if there is a next one.
//!
//! Upstream: none

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::test::SimpleMockedResponse;
use php2rs_async_aws_kms::KmsClient;
use php2rs_async_aws_kms::input::ListAliasesRequest;
use php2rs_async_aws_kms::value_object::AliasListEntry;
use php2rs_compatibility_tools::value::PhpArray;
use symfony_http_client::mock_http_client::{FactoryItem, MockHttpClient, ResponseFactory};

fn client(pages: &[(&str, i64)]) -> (KmsClient, Shared<MockHttpClient>) {
    let pages: Vec<_> = pages
        .iter()
        .map(|(content, status)| {
            FactoryItem::from(SimpleMockedResponse::new(content, &[], *status).mock())
        })
        .collect();
    let http_client = Shared::new(MockHttpClient::new(ResponseFactory::sequence(pages), None));
    let client = KmsClient::new(
        Configuration::create(&PhpArray::new()).unwrap(),
        Some(Box::new(NullProvider)),
        Some(http_client.clone()),
        None,
    );
    (client.unwrap(), http_client)
}

fn name(entry: Result<AliasListEntry>) -> String {
    entry.unwrap().get_alias_name().unwrap().to_owned()
}

const FIRST: (&str, i64) = (
    r#"{"Aliases": [{"AliasName": "a"}, {"AliasName": "b"}], "NextMarker": "2", "Truncated": true}"#,
    200,
);
const LAST: (&str, i64) = (
    r#"{"Aliases": [{"AliasName": "c"}], "NextMarker": "3", "Truncated": false}"#,
    200,
);

#[test]
fn an_iterator_reads_all_pages() {
    let (client, http_client) = client(&[FIRST, LAST]);
    let result = client.list_aliases(&ListAliasesRequest::default()).unwrap();
    let aliases: Vec<_> = result.get_iterator().map(name).collect();
    assert_eq!(aliases, ["a", "b", "c"]);
    assert_eq!(http_client.get_requests_count(), 2);
}

#[test]
fn a_getter_can_read_one_page() {
    let (client, http_client) = client(&[FIRST, LAST]);
    let result = client.list_aliases(&ListAliasesRequest::default()).unwrap();
    let aliases: Vec<_> = result.get_aliases(true).map(name).collect();
    assert_eq!(aliases, ["a", "b"]);
    assert_eq!(http_client.get_requests_count(), 1);
}

#[test]
fn an_error_of_a_later_page_ends_the_iterator() {
    let (client, _) = client(&[FIRST, ("{}", 500)]);
    let result = client.list_aliases(&ListAliasesRequest::default()).unwrap();
    let mut aliases = result.get_iterator();
    assert_eq!(name(aliases.next().unwrap()), "a");
    assert_eq!(name(aliases.next().unwrap()), "b");
    assert_eq!(aliases.next().unwrap().unwrap_err().get_code(), 500);
    assert!(aliases.next().is_none());
}
