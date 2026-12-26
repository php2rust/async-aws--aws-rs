//! Upstream: async-aws/core src/Stream/FixedSizeStream.php

use std::any::Any;
use std::{iter, mem};

use super::{Chunks, RequestStream};
use crate::Shared;
use crate::exception::Result;

/// `FixedSizeStream`: a stream whose chunks have the same size, except the
/// last one.
#[derive(Debug, Clone)]
pub struct FixedSizeStream {
    content: Shared<dyn RequestStream>,
    chunk_size: usize,
}

impl FixedSizeStream {
    /// `FixedSizeStream::create($content, $chunkSize)`. A chunk size of 0
    /// is 1.
    #[must_use]
    pub fn create(content: Shared<dyn RequestStream>, chunk_size: usize) -> Self {
        let any: &dyn Any = &*content;
        let content = any
            .downcast_ref::<Self>()
            .map(|stream| stream.content.clone())
            .unwrap_or(content);
        Self {
            content,
            chunk_size: chunk_size.max(1),
        }
    }
}

impl RequestStream for FixedSizeStream {
    fn length(&self) -> Option<usize> {
        self.content.length()
    }

    fn stringify(&self) -> Result<Vec<u8>> {
        self.content.stringify()
    }

    fn chunks(&self) -> Chunks {
        let size = self.chunk_size;
        let mut content = self.content.chunks();
        // The bytes that no chunk had yet, from `position`.
        let mut buffer = Vec::new();
        let mut position = 0;
        let mut done = false;
        Box::new(iter::from_fn(move || {
            while !done && buffer.len() - position < size {
                match content.next() {
                    Some(Ok(chunk)) => {
                        buffer.drain(..position);
                        position = 0;
                        buffer.extend(chunk);
                    }
                    Some(Err(error)) => {
                        done = true;
                        buffer.clear();
                        position = 0;
                        return Some(Err(error));
                    }
                    None => done = true,
                }
            }
            if buffer.len() - position >= size {
                let chunk = buffer[position..position + size].to_vec();
                position += size;
                return Some(Ok(chunk));
            }
            let rest = mem::take(&mut buffer).split_off(position);
            position = 0;
            (!rest.is_empty()).then_some(Ok(rest))
        }))
    }

    fn hash(&self, algo: &str, raw: bool) -> Result<Vec<u8>> {
        self.content.hash(algo, raw)
    }
}
