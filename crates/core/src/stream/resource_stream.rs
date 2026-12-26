//! Upstream: async-aws/core src/Stream/ResourceStream.php

use std::io::{self, Read, Seek, SeekFrom};
use std::sync::Mutex;
use std::{fmt, iter};

use super::{Chunks, DEFAULT_CHUNK_SIZE, RequestStream, failed, hash_final, hash_init, lock};
use crate::Shared;
use crate::exception::{Error, Result};

/// What a [`Resource`] can hold.
pub trait ReadSeek: Read + Seek + Send {}

impl<T: Read + Seek + Send> ReadSeek for T {}

/// A seekable PHP stream resource. Its clones are the same resource, with
/// one position.
#[derive(Clone)]
pub struct Resource(Shared<Mutex<dyn ReadSeek>>);

impl fmt::Debug for Resource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("resource (stream)")
    }
}

impl Resource {
    /// A resource for a file, an `io::Cursor` or another reader that can
    /// seek.
    pub fn new(content: impl ReadSeek + 'static) -> Self {
        Self(Shared::new(Mutex::new(content)))
    }

    /// `fread($resource, $size)` with all the bytes that there are: fewer
    /// than `size` at the end.
    fn read_chunk(&self, size: usize) -> Result<Vec<u8>> {
        let mut chunk = Vec::new();
        let mut content = lock(&self.0)?;
        (&mut *content)
            .take(size.try_into().unwrap_or(u64::MAX))
            .read_to_end(&mut chunk)
            .map_err(|_| Error::runtime("Unable to read the content."))?;
        drop(content);
        Ok(chunk)
    }

    /// `while (!feof($resource)) yield fread($resource, $size)`: as PHP,
    /// with an empty last chunk when the size divides the length.
    pub(super) fn read_chunks(self, size: usize) -> Chunks {
        let mut done = false;
        Box::new(iter::from_fn(move || {
            if done {
                return None;
            }
            let chunk = self.read_chunk(size);
            done = chunk.as_ref().map_or(true, |chunk| chunk.len() < size);
            Some(chunk)
        }))
    }
}

/// What a `std` reader gives for a lock that a panic left.
fn poisoned() -> io::Error {
    io::Error::other("The stream is in use by a thread that panicked.")
}

impl Read for Resource {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.0.lock().map_err(|_| poisoned())?.read(buffer)
    }
}

impl Seek for Resource {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        self.0.lock().map_err(|_| poisoned())?.seek(position)
    }
}

/// `ResourceStream`: a body that is read from a resource, from its start.
#[derive(Debug, Clone)]
pub struct ResourceStream {
    content: Resource,
    chunk_size: usize,
}

fn unseekable(_: io::Error) -> Error {
    Error::invalid_argument("Unable to seek the content.")
}

impl ResourceStream {
    /// `ResourceStream::create($content, $chunkSize)`. A chunk size of 0
    /// is 1.
    #[must_use]
    pub fn create(content: Resource, chunk_size: usize) -> Self {
        Self {
            content,
            chunk_size: chunk_size.max(1),
        }
    }

    /// `getResource()`.
    #[must_use]
    pub fn get_resource(&self) -> Resource {
        self.content.clone()
    }

    fn rewound(&self) -> Result<Resource> {
        let mut content = self.content.clone();
        content.rewind().map_err(unseekable)?;
        Ok(content)
    }
}

impl RequestStream for ResourceStream {
    /// `fstat($resource)['size'] ?? null`: the position does not change.
    fn length(&self) -> Option<usize> {
        let mut content = self.content.0.lock().ok()?;
        let position = content.stream_position().ok()?;
        let length = content.seek(SeekFrom::End(0)).ok()?;
        content.seek(SeekFrom::Start(position)).ok()?;
        drop(content);
        usize::try_from(length).ok()
    }

    fn chunks(&self) -> Chunks {
        match self.rewound() {
            Ok(content) => content.read_chunks(self.chunk_size),
            Err(error) => failed(error),
        }
    }

    fn hash(&self, algo: &str, raw: bool) -> Result<Vec<u8>> {
        let position = self
            .content
            .clone()
            .stream_position()
            .map_err(|_| Error::invalid_argument("Unable to read the content position."))?;
        let mut context = hash_init(algo)?;
        for chunk in self.rewound()?.read_chunks(DEFAULT_CHUNK_SIZE) {
            sha2::Digest::update(&mut context, chunk?);
        }
        self.content
            .clone()
            .seek(SeekFrom::Start(position))
            .map_err(unseekable)?;
        Ok(hash_final(context, raw))
    }
}
