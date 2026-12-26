//! Upstream: async-aws/core src/Stream/IterableStream.php

use std::fmt;
use std::sync::Mutex;

use super::{Chunks, RequestStream, failed, lock};
use crate::Shared;
use crate::exception::{Error, Result};

/// The strings, until they are read.
type Content = Option<Box<dyn Iterator<Item = Vec<u8>> + Send>>;

/// `IterableStream`: a body from an iterator of strings. The iterator can
/// be read once, as a PHP generator.
#[derive(Clone)]
pub struct IterableStream {
    content: Shared<Mutex<Content>>,
}

impl fmt::Debug for IterableStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IterableStream").finish_non_exhaustive()
    }
}

impl IterableStream {
    /// `IterableStream::create($content)`.
    pub fn create<I>(content: I) -> Self
    where
        I: IntoIterator<Item = Vec<u8>>,
        I::IntoIter: Send + 'static,
    {
        Self {
            content: Shared::new(Mutex::new(Some(Box::new(content.into_iter())))),
        }
    }

    fn take(&self) -> Result<Box<dyn Iterator<Item = Vec<u8>> + Send>> {
        lock(&self.content)?
            .take()
            .ok_or_else(|| Error::runtime("Cannot traverse an already closed generator"))
    }
}

impl RequestStream for IterableStream {
    fn length(&self) -> Option<usize> {
        None
    }

    fn chunks(&self) -> Chunks {
        match self.take() {
            Ok(content) => Box::new(content.map(Ok)),
            Err(error) => failed(error),
        }
    }

    fn is_read_once(&self) -> bool {
        true
    }
}
