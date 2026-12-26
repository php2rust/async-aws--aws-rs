//! A result with more than one page.
//!
//! Upstream: none

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_core::test::SimpleMockedResponse;
use php2rs_async_aws_sqs::SqsClient;
use php2rs_async_aws_sqs::input::ListQueuesRequest;
use php2rs_compatibility_tools::value::PhpArray;
use symfony_http_client::mock_http_client::{FactoryItem, MockHttpClient, ResponseFactory};

fn client(pages: &[(&str, i64)]) -> (SqsClient, Shared<MockHttpClient>) {
    let pages: Vec<_> = pages
        .iter()
        .map(|(content, status)| {
            FactoryItem::from(SimpleMockedResponse::new(content, &[], *status).mock())
        })
        .collect();
    let http_client = Shared::new(MockHttpClient::new(ResponseFactory::sequence(pages), None));
    let client = SqsClient::new(
        Configuration::create(&PhpArray::new()).unwrap(),
        Some(Box::new(NullProvider)),
        Some(http_client.clone()),
        None,
    );
    (client.unwrap(), http_client)
}

const FIRST: (&str, i64) = (r#"{"QueueUrls": ["a", "b"], "NextToken": "2"}"#, 200);
const LAST: (&str, i64) = (r#"{"QueueUrls": ["c"]}"#, 200);

#[test]
fn an_iterator_reads_all_pages() {
    let (client, http_client) = client(&[FIRST, LAST]);
    let result = client.list_queues(&ListQueuesRequest::default()).unwrap();
    let urls: Vec<_> = result.get_iterator().map(Result::unwrap).collect();
    assert_eq!(urls, ["a", "b", "c"]);
    assert_eq!(http_client.get_requests_count(), 2);
}

#[test]
fn a_getter_can_read_one_page() {
    let (client, http_client) = client(&[FIRST, LAST]);
    let result = client.list_queues(&ListQueuesRequest::default()).unwrap();
    let urls: Vec<_> = result.get_queue_urls(true).map(Result::unwrap).collect();
    assert_eq!(urls, ["a", "b"]);
    assert_eq!(http_client.get_requests_count(), 1);
}

#[test]
fn an_error_of_a_later_page_ends_the_iterator() {
    let (client, _) = client(&[FIRST, ("{}", 500)]);
    let result = client.list_queues(&ListQueuesRequest::default()).unwrap();
    let mut urls = result.get_iterator();
    assert_eq!(urls.next().unwrap().unwrap(), "a");
    assert_eq!(urls.next().unwrap().unwrap(), "b");
    assert_eq!(urls.next().unwrap().unwrap_err().get_code(), 500);
    assert!(urls.next().is_none());
}
