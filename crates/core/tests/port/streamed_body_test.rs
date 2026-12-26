//! Request bodies that are not strings.
//!
//! Upstream: none

use std::io::Cursor;
use std::sync::Mutex;

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::abstract_api::AbstractApi;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::{CredentialProvider, Credentials, NullProvider};
use php2rs_async_aws_core::request::Request;
use php2rs_async_aws_core::stream::{self, Content, RequestStream, Resource};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use symfony_http_client::http_client_trait::BodyCallback;
use symfony_http_client::mock_http_client::{MockHttpClient, ResponseFactory, Returned};
use symfony_http_client::response::mock_response::MockResponse;

use crate::port::endpoint_discovery_test::Service;

/// The body that the HTTP client gets, and whether it came in pieces.
fn sent(body: Shared<dyn RequestStream>, provider: Box<dyn CredentialProvider>) -> (Vec<u8>, bool) {
    let sent = Shared::new(Mutex::new(None));
    let seen = sent.clone();
    let http_client = MockHttpClient::new(
        ResponseFactory::callback(move |_method, _url, options| {
            let body = options.get(&Key::from("body")).unwrap();
            let read = if let Value::Object(object) = body {
                let callback = object.downcast_ref::<BodyCallback>().unwrap();
                let mut content = Vec::new();
                loop {
                    let piece = callback.read(4)?;
                    assert!(piece.len() <= 4);
                    if piece.is_empty() {
                        break (content, true);
                    }
                    content.extend(piece);
                }
            } else {
                (body.as_string().unwrap().as_bytes().to_vec(), false)
            };
            *seen.lock().unwrap() = Some(read);
            Ok(Returned::from(MockResponse::new("", PhpArray::new())))
        }),
        None,
    );
    let api = AbstractApi::new(
        Configuration::create(&PhpArray::new()).unwrap(),
        Some(provider),
        Some(Shared::new(http_client)),
        None,
        Box::new(Service::default()),
    )
    .unwrap();
    let request = Request::new("PUT", "/", vec![], vec![], body, "");
    api.get_response(request, None)
        .unwrap()
        .resolve(None)
        .unwrap();
    sent.lock().unwrap().take().unwrap()
}

fn contents() -> [Content; 3] {
    let mut calls = 0;
    [
        Content::Callable(Box::new(move |_size| {
            calls += 1;
            Ok(if calls == 1 {
                b"Hello world".to_vec()
            } else {
                Vec::new()
            })
        })),
        Content::Iterable(Box::new(
            ["Hello", "", " world"]
                .into_iter()
                .map(|item| item.as_bytes().to_vec()),
        )),
        Content::Resource(Resource::new(Cursor::new("Hello world"))),
    ]
}

#[test]
fn an_unsigned_body_is_sent_in_pieces() {
    for content in contents() {
        let body = stream::create_from(content, 64);
        let expected = (b"Hello world".to_vec(), true);
        assert_eq!(sent(body, Box::new(NullProvider)), expected);
    }
}

#[test]
fn a_signed_body_is_sent_as_a_string() {
    for content in contents() {
        let body = stream::create_from(content, 64);
        let credentials = Credentials::new("id", "secret", None, None);
        let expected = (b"Hello world".to_vec(), false);
        assert_eq!(sent(body, Box::new(credentials)), expected);
    }
}
