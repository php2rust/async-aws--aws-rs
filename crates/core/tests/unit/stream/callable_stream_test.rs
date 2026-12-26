//! Upstream: async-aws/core tests/Unit/Stream/CallableStreamTest.php

use php2rs_async_aws_core::stream::{CallableStream, DEFAULT_CHUNK_SIZE, RequestStream as _};
use rstest::rstest;

use super::{callable, chunks, stringify};

#[test]
fn testLength() {
    let stream = CallableStream::create(|_| Ok(b"Hello world".to_vec()), DEFAULT_CHUNK_SIZE);
    assert_eq!(None, stream.length());
}

#[rstest]
#[case::d0(&["Hello world"], "Hello world")]
#[case::d1(&["Hello", " ", "world"], "Hello world")]
#[case::d2(&["Hello", " ", "", "world"], "Hello ")]
fn testStringify(#[case] content: &'static [&'static str], #[case] expected: &str) {
    let stream = CallableStream::create(callable(content), DEFAULT_CHUNK_SIZE);
    assert_eq!(expected, stringify(&stream));
}

#[rstest]
#[case::d0(&["Hello world"], &["Hello world"])]
#[case::d1(&["Hello", " ", "world"], &["Hello", " ", "world"])]
#[case::d2(&["Hello", " ", "", "world"], &["Hello", " "])]
fn testChunk(#[case] content: &'static [&'static str], #[case] expected: &[&str]) {
    let stream = CallableStream::create(callable(content), DEFAULT_CHUNK_SIZE);
    assert_eq!(expected, chunks(&stream));
}
