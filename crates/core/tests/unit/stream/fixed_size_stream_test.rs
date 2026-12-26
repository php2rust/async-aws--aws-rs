//! Upstream: async-aws/core tests/Unit/Stream/FixedSizeStreamTest.php

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::stream::{DEFAULT_CHUNK_SIZE, FixedSizeStream, RequestStream};
use rstest::rstest;

use super::{callable_stream, chunks, iterable_stream, string_stream, stringify};

#[rstest]
#[case::d0(string_stream(), Some(11))]
#[case::d1(callable_stream(), None)]
fn testLength(#[case] content: Shared<dyn RequestStream>, #[case] expected: Option<usize>) {
    let stream = FixedSizeStream::create(content, DEFAULT_CHUNK_SIZE);
    assert_eq!(expected, stream.length());
}

#[rstest]
#[case::d0(string_stream())]
#[case::d1(Shared::new(iterable_stream(&["Hello world"])))]
fn testStringify(#[case] content: Shared<dyn RequestStream>) {
    let stream = FixedSizeStream::create(content, DEFAULT_CHUNK_SIZE);
    assert_eq!("Hello world", stringify(&stream));
}

#[rstest]
#[case::d0(string_stream(), 3, &["Hel", "lo ", "wor", "ld"])]
#[case::d1(
    Shared::new(iterable_stream(&["Hello", "", " ", "world", ""])),
    2,
    &["He", "ll", "o ", "wo", "rl", "d"],
)]
fn testChunk(
    #[case] content: Shared<dyn RequestStream>,
    #[case] size: usize,
    #[case] expected: &[&str],
) {
    let stream = FixedSizeStream::create(content, size);
    assert_eq!(expected, chunks(&stream));
}

#[rstest]
#[case::d0(string_stream(), 3, &["Hel", "lo ", "wor", "ld"])]
#[case::d1(
    Shared::new(iterable_stream(&["Hello", "", " ", "world", ""])),
    2,
    &["He", "ll", "o ", "wo", "rl", "d"],
)]
fn testDecoratingFixedSize(
    #[case] content: Shared<dyn RequestStream>,
    #[case] size: usize,
    #[case] expected: &[&str],
) {
    let stream = FixedSizeStream::create(Shared::new(FixedSizeStream::create(content, 5)), size);
    assert_eq!(expected, chunks(&stream));
}
