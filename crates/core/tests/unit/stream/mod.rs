//! Tests of tests/Unit/Stream.
//!
//! Upstream: none

mod callable_stream_test;
mod fixed_size_stream_test;
mod iterable_stream_test;
mod resource_stream_test;
mod rewindable_stream_test;
mod string_stream_test;

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::exception::Result;
use php2rs_async_aws_core::stream::{
    CallableStream, DEFAULT_CHUNK_SIZE, IterableStream, RequestStream, StringStream,
};

/// `iterator_to_array($stream)`, as text.
pub fn chunks(stream: &dyn RequestStream) -> Vec<String> {
    stream
        .chunks()
        .map(|chunk| String::from_utf8(chunk.unwrap()).unwrap())
        .collect()
}

/// `$stream->stringify()`, as text.
pub fn stringify(stream: &dyn RequestStream) -> String {
    String::from_utf8(stream.stringify().unwrap()).unwrap()
}

/// `StringStream::create('Hello world')`.
fn string_stream() -> Shared<dyn RequestStream> {
    Shared::new(StringStream::create("Hello world"))
}

/// `CallableStream::create(function () {})`.
fn callable_stream() -> Shared<dyn RequestStream> {
    let content = |_size| Ok(Vec::new());
    Shared::new(CallableStream::create(content, DEFAULT_CHUNK_SIZE))
}

/// `IterableStream::create()` with a generator of `items`.
fn iterable_stream(items: &'static [&'static str]) -> IterableStream {
    IterableStream::create(items.iter().map(|item| item.as_bytes().to_vec()))
}

/// A callable that gives `items`, then empty strings.
fn callable(
    items: &'static [&'static str],
) -> impl FnMut(usize) -> Result<Vec<u8>> + Send + 'static {
    let mut items = items.iter();
    move |_size| {
        Ok(items
            .next()
            .map_or_else(Vec::new, |item| item.as_bytes().to_vec()))
    }
}
