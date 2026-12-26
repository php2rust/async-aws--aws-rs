//! Upstream: async-aws/core tests/Unit/Signer/SignerV4Test.php

use std::collections::BTreeMap;

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::credentials::Credentials;
use php2rs_async_aws_core::request::{QueryValue, Request};
use php2rs_async_aws_core::request_context::RequestContext;
use php2rs_async_aws_core::signer::{Signer as _, SignerV4};
use php2rs_async_aws_core::stream::StringStream;
use php2rs_compatibility_tools::date::DateTimeImmutable;
use rstest::rstest;

fn context(date: &str) -> RequestContext {
    RequestContext {
        current_date: Some(DateTimeImmutable::new(date, None).unwrap()),
        ..RequestContext::default()
    }
}

fn request(headers: &[(&str, &str)]) -> Request {
    let mut request = Request::new(
        "POST",
        "/foo",
        vec![("arg".to_owned(), QueryValue::from("bar"))],
        headers
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect(),
        Shared::new(StringStream::create("body")),
        "",
    );
    request
        .set_endpoint("http://localhost:1234/foo?arg=bar")
        .unwrap();
    request
}

/// `assertEqualsCanonicalizing()` of two arrays: their sorted values.
fn sorted<'a>(values: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut values: Vec<&str> = values.into_iter().collect();
    values.sort_unstable();
    values
}

fn header_values(request: &Request) -> Vec<&str> {
    sorted(
        request
            .get_headers()
            .iter()
            .map(|(_, value)| value.as_str()),
    )
}

fn query_values(request: &Request) -> Vec<&str> {
    sorted(request.get_query().iter().map(|(_, value)| match value {
        QueryValue::Single(value) => value.as_str(),
        QueryValue::List(_) => "",
    }))
}

#[test]
fn testSign() {
    let signer = SignerV4::new("sqs", "eu-west-1");
    let mut request = request(&[("header", "baz")]);
    let credentials = Credentials::new("key", "secret", Some("token".to_owned()), None);
    signer
        .sign(&mut request, &credentials, &context("2020-01-01T00:00:00Z"))
        .unwrap();
    let expected_headers = sorted([
        "baz",
        "localhost:1234",
        "token",
        "20200101T000000Z",
        "AWS4-HMAC-SHA256 Credential=key/20200101/eu-west-1/sqs/aws4_request, SignedHeaders=header;host;x-amz-date;x-amz-security-token, Signature=87e3d70ecfaf7655c24284198c90c61da166aea5bbe2eb3fe470634369acb108",
    ]);
    assert_eq!(expected_headers, header_values(&request));
}

#[test]
fn testSignWithCustomMetadata() {
    let signer = SignerV4::new("sqs", "eu-west-1");
    let mut request = request(&[("header", "baz"), ("x-amz-meta-foo", "qux")]);
    let credentials = Credentials::new("key", "secret", Some("token".to_owned()), None);
    signer
        .sign(&mut request, &credentials, &context("2020-01-01T00:00:00Z"))
        .unwrap();
    let expected_headers = sorted([
        "baz",
        "qux",
        "localhost:1234",
        "token",
        "20200101T000000Z",
        "AWS4-HMAC-SHA256 Credential=key/20200101/eu-west-1/sqs/aws4_request, SignedHeaders=header;host;x-amz-date;x-amz-meta-foo;x-amz-security-token, Signature=ca51c7ab9267efedb93598add21a9bd8e354471c7cbfdccbb5309b6da1fcc74a",
    ]);
    assert_eq!(expected_headers, header_values(&request));
}

#[test]
fn testPresign() {
    let signer = SignerV4::new("sqs", "eu-west-1");
    let mut request = request(&[("header", "baz")]);
    let credentials = Credentials::new("key", "secret", Some("token".to_owned()), None);
    signer
        .presign(&mut request, &credentials, &context("2020-01-01T00:00:00Z"))
        .unwrap();
    let expected_query = sorted([
        "bar",
        "AWS4-HMAC-SHA256",
        "token",
        "20200101T000000Z",
        "3600",
        "key/20200101/eu-west-1/sqs/aws4_request",
        "header;host",
        "27d875a8ba472ef2c315e2120e7718c4187b4b07f6b787264858227586c0445a",
    ]);
    assert_eq!(expected_query, query_values(&request));
}

#[test]
fn testPresignWithCustomMetadata() {
    let signer = SignerV4::new("sqs", "eu-west-1");
    let mut request = request(&[("header", "baz"), ("x-amz-meta-foo", "qux")]);
    let credentials = Credentials::new("key", "secret", Some("token".to_owned()), None);
    signer
        .presign(&mut request, &credentials, &context("2020-01-01T00:00:00Z"))
        .unwrap();
    let expected_query = sorted([
        "bar",
        "AWS4-HMAC-SHA256",
        "token",
        "20200101T000000Z",
        "3600",
        "key/20200101/eu-west-1/sqs/aws4_request",
        "qux",
        "header;host;x-amz-meta-foo",
        "03af97bd38e7310c6335aedce2f588fe3714240bcc390c253b8346f1380df909",
    ]);
    assert_eq!(expected_query, query_values(&request));
}

/// What `assertEquals()` compares of two requests.
#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    method: String,
    uri: String,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
    query: BTreeMap<String, QueryValue>,
    endpoint: String,
}

fn snapshot(request: &mut Request) -> Snapshot {
    let endpoint = request.get_endpoint().unwrap().to_owned();
    Snapshot {
        method: request.get_method().to_owned(),
        uri: request.get_uri().to_owned(),
        headers: request.get_headers().iter().cloned().collect(),
        body: request.get_body().stringify().unwrap(),
        query: request.get_query().iter().cloned().collect(),
        endpoint,
    }
}

fn parse_request(raw: &str, query_params: &[(&str, &str)]) -> Request {
    let mut lines = raw.split("\r\n");
    let first = lines.next().unwrap_or_default();
    let mut parts = first.split(' ');
    let method = parts.next().unwrap_or_default();
    let path = parts.next().unwrap_or_default();
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines.by_ref() {
        if line.is_empty() {
            break;
        }
        let (name, value) = line.split_once(':').unwrap();
        if let Some(existing) = headers.iter_mut().find(|(existing, _)| existing == name) {
            existing.1 = format!("{},{value}", existing.1);
        } else {
            headers.push((name.to_owned(), value.trim().to_owned()));
        }
    }
    let body = lines.collect::<Vec<_>>().join("\n");
    let host = headers
        .iter()
        .find(|(name, _)| name == "Host")
        .map_or_else(String::new, |(_, value)| value.clone());
    let mut request = Request::new(
        method,
        "/",
        Vec::new(),
        headers,
        Shared::new(StringStream::create(body)),
        "",
    );
    request
        .set_endpoint(&format!("https://{host}{path}"))
        .unwrap();
    // The library cannot parse query params that hold arrays, so they are
    // set by hand.
    for (name, value) in query_params {
        request.set_query_attribute(name, QueryValue::from(*value));
    }
    // Fills the memoized endpoint, so that the comparison is consistent.
    request.get_endpoint().unwrap();
    request
}

/// Upstream's `new \\DateTimeImmutable('20110909T233600Z')`. php-date does
/// not parse that compact ISO 8601 form yet (FOLLOW-UP for
/// compatibility-tools), so the test gives the same instant in the
/// extended form.
const COMPACT_DATE: &str = "2011-09-09T23:36:00Z";

fn credentials() -> Credentials {
    Credentials::new(
        "AKIDEXAMPLE",
        "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
        None,
        None,
    )
}

#[rstest]
#[case::d0(
    "POST / HTTP/1.1\r\nHost: host.foo.com\r\nx-AMZ-date: 20110909T233600Z\r\nZOO:zoobar\r\n\r\n",
    "POST / HTTP/1.1\r\nHost: host.foo.com\r\nZOO: zoobar\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=host;x-amz-date;zoo, Signature=b28a4d452e58edf8ff150a9518b6f4135c9960e4724dc3daab4d7ccc26e90b9b\r\n\r\n"
)]
#[case::d1(
    "GET / HTTP/1.1\r\nHost: host.foo.com\r\nx-AMZ-date: 20110909T233600Z\r\nZOO:zoobar\r\n\r\n",
    "GET / HTTP/1.1\r\nHost: host.foo.com\r\nZOO: zoobar\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=host;x-amz-date;zoo, Signature=287deb2c1249c9c415cb4b3ef74404629fcab56a8e9ec568bff88cf093196e8e\r\n\r\n"
)]
#[case::d2(
    "GET /%20/foo HTTP/1.1\r\nHost: host.foo.com\r\n\r\n",
    "GET /%20/foo HTTP/1.1\r\nHost: host.foo.com\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=host;x-amz-date, Signature=948b2292a8bcb4510013741d64c5667f75d46dd6c4896ead5d669eb8264ebe1f\r\n\r\n"
)]
#[case::d3(
    "GET /?a=foo&b=foo HTTP/1.1\r\nHost: host.foo.com\r\n\r\n",
    "GET /?a=foo&b=foo HTTP/1.1\r\nHost: host.foo.com\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=host;x-amz-date, Signature=1cfa3132ddd1b16d824aacef668c131d9096fe52e6d5718e20e43a7e47f616c6\r\n\r\n"
)]
#[case::d4(
    "POST / HTTP/1.1\r\nHost: host.foo.com\r\nContent-Length: 4\r\n\r\nTest",
    "POST / HTTP/1.1\r\nHost: host.foo.com\r\nContent-Length: 4\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=host;x-amz-date, Signature=277a7dcbb942ea6290173548feee1df1a7550354dc83e22daf5ffea86a44e0db\r\n\r\nTest"
)]
#[case::d5(
    "POST / HTTP/1.1\r\nHost: host.foo.com:443\r\nx-AMZ-date: 20110909T233600Z\r\nZOO:zoobar\r\n\r\n",
    "POST / HTTP/1.1\r\nHost: host.foo.com:443\r\nZOO: zoobar\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=host;x-amz-date;zoo, Signature=d02686375a2514d5bcdc0c4609fdeb80a149f559f7bde45c790c23f3bed62c15\r\n\r\n"
)]
#[case::d6(
    "GET / HTTP/1.1\r\nHost: host.foo.com:443\r\nx-AMZ-date: 20110909T233600Z\r\nZOO:zoobar\r\n\r\n",
    "GET / HTTP/1.1\r\nHost: host.foo.com:443\r\nZOO: zoobar\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=host;x-amz-date;zoo, Signature=69c57723eee136a804b6d4b1fd1b4d45ba059e1f758900a6b1301111e1e8c77e\r\n\r\n"
)]
#[case::d7(
    "GET /%20/foo HTTP/1.1\r\nHost: host.foo.com:443\r\n\r\n",
    "GET /%20/foo HTTP/1.1\r\nHost: host.foo.com:443\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=host;x-amz-date, Signature=5a55c5e2f146b167c3026dd5586bb1d85d530b1dd4a9dfe7cf7966eee3e92d2c\r\n\r\n"
)]
#[case::d8(
    "GET /?a=foo&b=foo HTTP/1.1\r\nHost: host.foo.com:443\r\n\r\n",
    "GET /?a=foo&b=foo HTTP/1.1\r\nHost: host.foo.com:443\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=host;x-amz-date, Signature=1c3274381ae12d8817336268d7da17672bd57e7348e39b7b9c567280f73742af\r\n\r\n"
)]
#[case::d9(
    "POST / HTTP/1.1\r\nHost: host.foo.com:443\r\nContent-Length: 4\r\n\r\nTest",
    "POST / HTTP/1.1\r\nHost: host.foo.com:443\r\nContent-Length: 4\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=host;x-amz-date, Signature=e971be49c79358595ef6214f683ac9c0489d397a5d5d13b361291e751deeca03\r\n\r\nTest"
)]
#[case::d10(
    "POST / HTTP/1.1\r\nHost: host.foo.com:443\r\nx-AMZ-date: 20110909T233600Z\r\nExpires: Thu, 21 May 20 20:54:15 +0200\r\n\r\n",
    "POST / HTTP/1.1\r\nHost: host.foo.com:443\r\nExpires:Thu, 21 May 20 20:54:15 +0200\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=expires;host;x-amz-date, Signature=7090e12acc44281b2b46ba195ee1ae09f2e8c81653fcd592abbfbc30e1a5acc6\r\n\r\n"
)]
fn testSignsRequests(#[case] raw_request: &str, #[case] raw_expected: &str) {
    let mut request = parse_request(raw_request, &[]);
    let signer = SignerV4::new("host", "us-east-1");
    signer
        .sign(&mut request, &credentials(), &context(COMPACT_DATE))
        .unwrap();
    let mut expected = parse_request(raw_expected, &[]);
    assert_eq!(snapshot(&mut expected), snapshot(&mut request));
}

#[rstest]
#[case::d0(
    "GET / HTTP/1.1\r\nHost: host.foo.com:443\r\n\r\n",
    "GET / HTTP/1.1\r\nHost: host.foo.com:443\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=host;x-amz-date, Signature=7bd9c6fed0473be1f7ea96ff34c7d79e71a92932054a24b4210b3a56e4ab46d3\r\n\r\n",
    &[
        ("foos[0]", "834127"),
        ("foos[1]", "59"),
        ("foos[2]", "90123"),
        ("foos[3]", "4708"),
        ("foos[4]", "120001"),
        ("foos[5]", "333"),
        ("foos[6]", "78005"),
        ("foos[7]", "2"),
        ("foos[8]", "string value"),
        ("foos[9]", "40617"),
        ("foos[10]", "715"),
    ],
)]
#[case::d1(
    "GET / HTTP/1.1\r\nHost: host.foo.com:443\r\n\r\n",
    "GET / HTTP/1.1\r\nHost: host.foo.com:443\r\nX-Amz-Date: 20110909T233600Z\r\nAuthorization: AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20110909/us-east-1/host/aws4_request, SignedHeaders=host;x-amz-date, Signature=1c3274381ae12d8817336268d7da17672bd57e7348e39b7b9c567280f73742af\r\n\r\n",
    &[("a", "foo"), ("b", "foo")],
)]
fn testSignsRequestsWithArrayInQueryParams(
    #[case] raw_request_without_query: &str,
    #[case] raw_expected: &str,
    #[case] query_params: &[(&str, &str)],
) {
    let mut request = parse_request(raw_request_without_query, query_params);
    let signer = SignerV4::new("host", "us-east-1");
    signer
        .sign(&mut request, &credentials(), &context(COMPACT_DATE))
        .unwrap();
    let mut expected = parse_request(raw_expected, query_params);
    assert_eq!(snapshot(&mut expected), snapshot(&mut request));
}
