//! `TestCase`: the request assertions of the generated service tests.
//!
//! The functions panic with a message when the assertion fails, as
//! PHPUnit's assertions throw.
//!
//! Upstream: async-aws/core src/Test/TestCase.php

use php2rs_compatibility_tools::value;
use std::collections::BTreeMap;

use php2rs_compatibility_tools::value::{PhpArray, Value, json, url};

use crate::request::{Request, build_http_query};

/// `preg_split('/[\n&\s]+/', trim($form))`.
fn form_parts(form: &str) -> Vec<String> {
    form.trim()
        .split(|c: char| c == '&' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

/// `assertHttpFormEqualsHttpForm($expected, $actual)`: the same
/// `name=value` pairs in any order.
///
/// # Panics
///
/// When the forms differ.
pub fn assert_http_form_equals_http_form(expected: &str, actual: &str) {
    let mut expected_parts = form_parts(expected);
    let mut actual_parts = form_parts(actual);
    expected_parts.sort();
    actual_parts.sort();
    assert_eq!(expected_parts, actual_parts, "The HTTP forms differ.");
}

/// The path of `url` (or `/`) and its query as name => lower-case
/// decoded value.
fn url_parts(text: &str) -> (String, BTreeMap<String, String>) {
    let parsed = url::parse_url(text.as_bytes()).unwrap_or_default();
    let path = parsed.path.map_or_else(
        || "/".to_owned(),
        |path| String::from_utf8_lossy(&path).into_owned(),
    );
    let query = parsed.query.unwrap_or_default();
    let query = String::from_utf8_lossy(&query).into_owned();
    let items = query
        .split('&')
        .filter(|item| !item.is_empty())
        .map(|item| {
            let (name, value) = item.split_once('=').unwrap_or((item, ""));
            let value = String::from_utf8_lossy(&url::urldecode(value.as_bytes())).to_lowercase();
            (name.to_lowercase(), value)
        })
        .collect();
    (path, items)
}

/// `assertUrlEqualsUrl($expected, $actual)`: the same path, and the same
/// query parameters in any order, values compared case-insensitively.
///
/// # Panics
///
/// When the URLs differ.
pub fn assert_url_equals_url(expected: &str, actual: &str) {
    let (expected_path, expected_query) = url_parts(expected);
    let (actual_path, actual_query) = url_parts(actual);
    assert_eq!(expected_path, actual_path, "The URL paths differ.");
    assert_eq!(expected_query, actual_query, "The URL queries differ.");
}

/// A JSON document with its objects' keys sorted, so that key order does
/// not count (`assertJsonStringEqualsJsonString`).
fn canonical_json(text: &str) -> Option<Value> {
    fn sort(value: Value) -> Value {
        match value {
            Value::Array(array) => {
                let is_list = array.keys().enumerate().all(|(index, key)| {
                    *key == value::Key::Int(i64::try_from(index).unwrap_or(-1))
                });
                let mut entries: Vec<_> = array
                    .iter()
                    .map(|(key, value)| (key.clone(), sort(value.clone())))
                    .collect();
                if !is_list {
                    entries.sort_by(|(left, _), (right, _)| left.bytes().cmp(&right.bytes()));
                }
                let mut sorted = PhpArray::new();
                for (key, value) in entries {
                    sorted.insert(key, value);
                }
                Value::Array(sorted)
            }
            value => value,
        }
    }
    json::decode_assoc(text.as_bytes(), 512, false)
        .ok()
        .map(sort)
}

/// `assertRequestEqualsHttpRequest($expected, $actual)`: `$expected` is
/// the request line, the headers, an empty line and the body. An XML
/// body is compared as text: none of the ported services sends XML.
///
/// # Panics
///
/// When the request differs.
pub fn assert_request_equals_http_request(expected: &str, actual: &Request) {
    let trimmed = expected.trim();
    let (head, body) = trimmed.split_once("\n\n").unwrap_or((trimmed, ""));
    let mut lines = head.split('\n').map(str::trim);
    let request_line = lines.next().unwrap_or_default();
    let mut request_parts = request_line.split(' ');
    let method = request_parts.next().unwrap_or_default();
    let url = request_parts.next().unwrap_or_default();
    assert_eq!(method, actual.get_method(), "The methods differ.");

    let mut actual_url = actual.get_uri().to_owned();
    if !actual.get_query().is_empty() {
        actual_url.push(if actual.get_uri().contains('?') {
            '&'
        } else {
            '?'
        });
        actual_url.push_str(&build_http_query(actual.get_query()));
    }
    assert_url_equals_url(url, &actual_url);

    let expected_headers: BTreeMap<String, String> = lines
        .map(|header| {
            let header = header.trim();
            let (name, value) = header.split_once(':').unwrap_or((header, ""));
            (name.to_lowercase(), value.trim().to_lowercase())
        })
        .collect();
    let actual_headers: BTreeMap<String, String> = actual
        .get_headers()
        .iter()
        .map(|(name, value)| (name.to_lowercase(), value.to_lowercase()))
        .collect();
    assert_eq!(expected_headers, actual_headers, "The headers differ.");

    let content = actual.get_body().stringify();
    assert!(content.is_ok(), "The body cannot be read.");
    let actual_body = String::from_utf8_lossy(&content.unwrap_or_default()).into_owned();
    match expected_headers.get("content-type").map(String::as_str) {
        Some("application/x-www-form-urlencoded") => {
            assert_http_form_equals_http_form(body.trim(), &actual_body);
        }
        Some("application/json" | "application/x-amz-json-1.0" | "application/x-amz-json-1.1") => {
            if body.trim().is_empty() {
                assert_eq!(body, actual_body, "The bodies differ.");
            } else {
                assert_eq!(
                    canonical_json(body.trim()),
                    canonical_json(&actual_body),
                    "The JSON bodies differ."
                );
            }
        }
        _ => assert_eq!(body.trim(), actual_body, "The bodies differ."),
    }
}
