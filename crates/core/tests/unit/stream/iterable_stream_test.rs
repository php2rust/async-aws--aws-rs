//! Upstream: async-aws/core tests/Unit/Stream/IterableStreamTest.php

use php2rs_async_aws_core::stream::RequestStream as _;
use rstest::rstest;

use super::{chunks, iterable_stream, stringify};

#[test]
fn testLength() {
    assert_eq!(None, iterable_stream(&["Hello world"]).length());
}

#[rstest]
#[case::d0(&["Hello world"], "Hello world")]
#[case::d1(&["Hello", " ", "world"], "Hello world")]
#[case::d2(&["Hello", "", " ", "", "world"], "Hello world")]
fn testStringify(#[case] content: &'static [&'static str], #[case] expected: &str) {
    assert_eq!(expected, stringify(&iterable_stream(content)));
}

#[rstest]
#[case::d0(&["Hello world"])]
#[case::d1(&["Hello", " ", "world"])]
#[case::d2(&["Hello", "", " ", "", "world"])]
fn testChunk(#[case] content: &'static [&'static str]) {
    assert_eq!(content, chunks(&iterable_stream(content)));
}
