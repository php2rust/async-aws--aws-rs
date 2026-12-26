//! `Response::to_stream()` and the result streams.
//!
//! Upstream: none

use std::io::{Cursor, Read as _, Seek as _, SeekFrom};

use php2rs_async_aws_core::stream::{
    Resource, ResponseBodyResourceStream, ResponseBodyStream, ResultStream,
};
use php2rs_async_aws_core::test::SimpleResultStream;

use crate::support::response;

fn body(content: &str) -> ResponseBodyStream {
    response(content, 200).to_stream().unwrap()
}

fn read(stream: &dyn ResultStream) -> Vec<u8> {
    let chunks: Vec<_> = stream.get_chunks().map(Result::unwrap).collect();
    chunks.concat()
}

fn read_resource(stream: &dyn ResultStream) -> String {
    let mut content = String::new();
    let mut resource = stream.get_content_as_resource().unwrap();
    resource.read_to_string(&mut content).unwrap();
    content
}

#[test]
fn a_response_body_can_be_read_more_than_once() {
    let stream = body("Hello world");
    assert_eq!(read(&stream), b"Hello world");
    assert_eq!(read(&stream), b"Hello world");
    assert_eq!(stream.get_content_as_string().unwrap(), b"Hello world");
    assert_eq!(read_resource(&stream), "Hello world");
    assert_eq!(read_resource(&stream), "Hello world");
}

#[test]
fn a_response_body_has_one_reader_until_its_end() {
    let stream = body("Hello world");
    let mut chunks = stream.get_chunks();
    chunks.next().unwrap().unwrap();
    let error = stream.get_content_as_string().unwrap_err();
    assert_eq!(
        error.get_message(),
        "You can not call \"AsyncAws\\Core\\Stream\\ResponseBodyStream::getChunks\". Another process doesn't reading \"getChunks\" till the end."
    );
    chunks.for_each(|chunk| drop(chunk.unwrap()));
    assert_eq!(stream.get_content_as_string().unwrap(), b"Hello world");
}

#[test]
fn an_error_response_has_no_stream() {
    let error = response("nope", 404).to_stream().unwrap_err();
    assert_eq!(error.get_code(), 404);
}

#[test]
fn a_resource_keeps_its_position() {
    let mut resource = Resource::new(Cursor::new("Hello world"));
    resource.seek(SeekFrom::Start(5)).unwrap();
    let stream = ResponseBodyResourceStream::new(resource.clone());
    assert_eq!(read(&stream), b"Hello world");
    assert_eq!(resource.stream_position().unwrap(), 5);
    assert_eq!(stream.get_content_as_string().unwrap(), b"Hello world");
    assert_eq!(resource.stream_position().unwrap(), 5);
    drop(stream.get_chunks());
    assert_eq!(resource.stream_position().unwrap(), 5);
}

#[test]
fn a_simple_result_stream_gives_its_data() {
    let stream = SimpleResultStream::new("data");
    assert_eq!(read(&stream), b"data");
    assert_eq!(stream.get_content_as_string().unwrap(), b"data");
    assert_eq!(read_resource(&stream), "data");
}
