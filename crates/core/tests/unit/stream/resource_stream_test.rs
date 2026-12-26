//! Upstream: async-aws/core tests/Unit/Stream/ResourceStreamTest.php

use std::fs::{self, File};
use std::io::{Cursor, Seek as _, SeekFrom};

use php2rs_async_aws_core::stream::{
    DEFAULT_CHUNK_SIZE, RequestStream as _, Resource, ResourceStream,
};
use rstest::rstest;

use super::{chunks, stringify};

/// A resource with `Hello World`, at `position`.
fn resource(position: u64) -> Resource {
    let mut resource = Resource::new(Cursor::new("Hello World"));
    resource.seek(SeekFrom::Start(position)).unwrap();
    resource
}

#[test]
fn testLength() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/LICENSE-UPSTREAM");
    let file = Resource::new(File::open(path).unwrap());
    let size = usize::try_from(fs::metadata(path).unwrap().len()).unwrap();
    for (content, expected) in [(file, size), (resource(11), 11), (resource(5), 11)] {
        let stream = ResourceStream::create(content, DEFAULT_CHUNK_SIZE);
        assert_eq!(Some(expected), stream.length());
    }
}

#[rstest]
#[case::d0(11)]
#[case::d1(5)]
fn testStringify(#[case] position: u64) {
    let stream = ResourceStream::create(resource(position), DEFAULT_CHUNK_SIZE);
    assert_eq!("Hello World", stringify(&stream));
}

#[test]
fn testChunk() {
    let stream = ResourceStream::create(resource(11), 3);
    assert_eq!(["Hel", "lo ", "Wor", "ld"], *chunks(&stream));
}
