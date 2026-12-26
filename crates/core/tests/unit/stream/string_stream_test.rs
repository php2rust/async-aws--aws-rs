//! Upstream: async-aws/core tests/Unit/Stream/StringStreamTest.php

use php2rs_async_aws_core::stream::{RequestStream as _, StringStream};
use rstest::rstest;

#[rstest]
#[case::d0("Hello world", Some(11))]
#[case::d1("H", Some(1))]
#[case::d2("é", Some(2))]
fn testLength(#[case] content: &str, #[case] expected: Option<usize>) {
    let stream = StringStream::create(content);
    assert_eq!(expected, stream.length());
}

#[rstest]
#[case::d0("Hello world", "Hello world")]
fn testStringify(#[case] content: &str, #[case] expected: &str) {
    let stream = StringStream::create(content);
    assert_eq!(expected.as_bytes(), stream.stringify().unwrap());
}

#[rstest]
#[case::d0("Hello world", &["Hello world"])]
fn testChunk(#[case] content: &str, #[case] expected: &[&str]) {
    let stream = StringStream::create(content);
    let expected: Vec<Vec<u8>> = expected
        .iter()
        .map(|chunk| chunk.as_bytes().to_vec())
        .collect();
    let chunks: Vec<_> = stream.chunks().map(Result::unwrap).collect();
    assert_eq!(expected, chunks);
}
