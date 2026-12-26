//! Upstream: async-aws/core src/Stream/ResponseBodyResourceStream.php

use std::io::{Seek as _, SeekFrom};

use super::{Chunks, DEFAULT_CHUNK_SIZE, Resource, ResultStream, collect, failed};
use crate::exception::{Error, Result};

/// `ResponseBodyResourceStream`: a body that an HTTP response wrote to a
/// resource. Reading it does not move the resource.
#[derive(Debug, Clone)]
pub struct ResponseBodyResourceStream {
    resource: Resource,
}

/// The chunks of the resource. The position comes back at the end, or when
/// nobody reads on.
struct Restoring {
    chunks: Chunks,
    resource: Resource,
    position: u64,
}

impl Iterator for Restoring {
    type Item = Result<Vec<u8>>;

    fn next(&mut self) -> Option<Self::Item> {
        let chunk = self.chunks.next();
        if chunk.is_none() {
            self.restore();
        }
        chunk
    }
}

impl Restoring {
    fn restore(&mut self) {
        // PHP does not look at the result of this fseek() either.
        let _restored = self.resource.seek(SeekFrom::Start(self.position));
    }
}

impl Drop for Restoring {
    fn drop(&mut self) {
        self.restore();
    }
}

impl ResponseBodyResourceStream {
    /// `new ResponseBodyResourceStream($resource)`.
    #[must_use]
    pub const fn new(resource: Resource) -> Self {
        Self { resource }
    }

    fn read(&self, unknown_position: &str, not_rewindable: &str) -> Result<Chunks> {
        let mut resource = self.resource.clone();
        let position = resource
            .stream_position()
            .map_err(|_| Error::runtime(unknown_position))?;
        resource
            .rewind()
            .map_err(|_| Error::runtime(not_rewindable))?;
        Ok(Box::new(Restoring {
            chunks: resource.clone().read_chunks(DEFAULT_CHUNK_SIZE),
            resource,
            position,
        }))
    }
}

impl ResultStream for ResponseBodyResourceStream {
    fn get_chunks(&self) -> Chunks {
        self.read(
            "Unable to read the content position.",
            "The stream is not rewindable",
        )
        .unwrap_or_else(failed)
    }

    fn get_content_as_string(&self) -> Result<Vec<u8>> {
        collect(self.read(
            "Failed to read the stream position.",
            "Failed to rewind the stream",
        )?)
    }

    fn get_content_as_resource(&self) -> Result<Resource> {
        let mut resource = self.resource.clone();
        resource
            .rewind()
            .map_err(|_| Error::runtime("Failed to rewind the stream"))?;
        Ok(resource)
    }
}
