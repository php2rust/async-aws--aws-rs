//! Upstream: async-aws/core src/Stream/CallableStream.php

use std::sync::Mutex;
use std::{fmt, iter};

use super::{Chunks, RequestStream, lock};
use crate::Shared;
use crate::exception::Result;

type Callable = dyn FnMut(usize) -> Result<Vec<u8>> + Send;

/// `CallableStream`: a function that gives a chunk at each call, and an
/// empty chunk at the last one.
#[derive(Clone)]
pub struct CallableStream {
    content: Shared<Mutex<Box<Callable>>>,
    chunk_size: usize,
}

impl fmt::Debug for CallableStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallableStream")
            .field("chunk_size", &self.chunk_size)
            .finish_non_exhaustive()
    }
}

impl CallableStream {
    /// `CallableStream::create($content, $chunkSize)`. `content` gets the
    /// chunk size.
    pub fn create(
        content: impl FnMut(usize) -> Result<Vec<u8>> + Send + 'static,
        chunk_size: usize,
    ) -> Self {
        Self {
            content: Shared::new(Mutex::new(Box::new(content))),
            chunk_size,
        }
    }
}

impl RequestStream for CallableStream {
    fn length(&self) -> Option<usize> {
        None
    }

    fn chunks(&self) -> Chunks {
        let content = self.content.clone();
        let chunk_size = self.chunk_size;
        let mut done = false;
        Box::new(iter::from_fn(move || {
            if done {
                return None;
            }
            let chunk = lock(&content).and_then(|mut content| content(chunk_size));
            done = chunk.as_ref().map_or(true, Vec::is_empty);
            chunk.map(|chunk| (!done).then_some(chunk)).transpose()
        }))
    }

    fn is_read_once(&self) -> bool {
        true
    }
}
