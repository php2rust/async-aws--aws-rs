//! Upstream: async-aws/core tests/Unit/Stream/RewindableStreamTest.php

use std::sync::atomic::{AtomicUsize, Ordering};

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::stream::{
    CallableStream, DEFAULT_CHUNK_SIZE, RequestStream, RewindableStream,
};
use rstest::rstest;

use super::{callable_stream, chunks, iterable_stream, string_stream, stringify};

#[rstest]
#[case::d0(string_stream(), Some(11))]
#[case::d1(callable_stream(), None)]
fn testLength(#[case] content: Shared<dyn RequestStream>, #[case] expected: Option<usize>) {
    assert_eq!(expected, RewindableStream::create(content).length());
}

#[rstest]
#[case::d0(string_stream())]
#[case::d1(Shared::new(iterable_stream(&["Hello world"])))]
fn testStringify(#[case] content: Shared<dyn RequestStream>) {
    assert_eq!("Hello world", stringify(&RewindableStream::create(content)));
}

#[test]
fn testChunk() {
    let stream = RewindableStream::create(string_stream());
    assert_eq!(["Hello world"], *chunks(&stream));
}

/// The stream returns always the same value, but calls the closure once.
#[test]
fn testNoRewind() {
    let count = Shared::new(AtomicUsize::new(0));
    let calls = count.clone();
    let content = move |_size| {
        let call = calls.fetch_add(1, Ordering::SeqCst);
        Ok(if call == 0 {
            b"foo".to_vec()
        } else {
            Vec::new()
        })
    };
    let stream = RewindableStream::create(Shared::new(CallableStream::create(
        content,
        DEFAULT_CHUNK_SIZE,
    )));
    assert_eq!("foo", stringify(&stream));
    assert_eq!("foo", stringify(&stream));
    assert_eq!(2, count.load(Ordering::SeqCst));
}
