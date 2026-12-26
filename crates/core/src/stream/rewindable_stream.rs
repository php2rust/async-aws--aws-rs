//! Upstream: async-aws/core src/Stream/RewindableStream.php

use std::any::Any;
use std::io::Cursor;
use std::sync::Mutex;
use std::{fmt, iter};

use super::{
    Chunks, DEFAULT_CHUNK_SIZE, RequestStream, Resource, ResourceStream, collect, failed, lock,
};
use crate::Shared;
use crate::exception::Result;

/// `RewindableStream`: a stream that can be read more than once. The first
/// read keeps the content in memory. Read a stream to its end before you
/// use it again.
#[derive(Clone)]
pub struct RewindableStream {
    content: Shared<dyn RequestStream>,
    /// What was read, from the first read on.
    fallback: Shared<Mutex<Option<Vec<u8>>>>,
}

impl fmt::Debug for RewindableStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RewindableStream")
            .field("content", &self.content)
            .finish_non_exhaustive()
    }
}

impl RewindableStream {
    /// `RewindableStream::create($content)`.
    #[must_use]
    pub fn create(content: Shared<dyn RequestStream>) -> Self {
        let any: &dyn Any = &*content;
        if let Some(stream) = any.downcast_ref::<Self>() {
            return stream.clone();
        }
        Self {
            content,
            fallback: Shared::new(Mutex::new(None)),
        }
    }

    /// `read()`: reads the content to its end.
    ///
    /// # Errors
    ///
    /// When the content cannot be read.
    pub fn read(&self) -> Result<()> {
        self.chunks().try_for_each(|chunk| chunk.map(drop))
    }

    /// The chunks of the first read, or what the first read kept.
    fn open(&self) -> Result<Chunks> {
        let mut fallback = lock(&self.fallback)?;
        if let Some(content) = &*fallback {
            let resource = Resource::new(Cursor::new(content.clone()));
            drop(fallback);
            return Ok(ResourceStream::create(resource, DEFAULT_CHUNK_SIZE).chunks());
        }
        *fallback = Some(Vec::new());
        drop(fallback);

        let kept = self.fallback.clone();
        let mut chunks = self.content.chunks();
        Ok(Box::new(iter::from_fn(move || {
            let chunk = chunks.next()?;
            Some(chunk.and_then(|chunk| {
                if let Some(kept) = &mut *lock(&kept)? {
                    kept.extend_from_slice(&chunk);
                }
                Ok(chunk)
            }))
        })))
    }
}

impl RequestStream for RewindableStream {
    fn length(&self) -> Option<usize> {
        let kept = lock(&self.fallback).ok()?.as_ref().map(Vec::len);
        kept.or_else(|| self.content.length())
    }

    fn stringify(&self) -> Result<Vec<u8>> {
        collect(self.chunks())
    }

    fn chunks(&self) -> Chunks {
        self.open().unwrap_or_else(failed)
    }
}
