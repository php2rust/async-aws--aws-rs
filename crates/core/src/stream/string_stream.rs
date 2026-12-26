//! Upstream: async-aws/core src/Stream/StringStream.php

use std::any::Any;
use std::iter;

use super::{Chunks, RequestStream};
use crate::exception::Result;

/// `StringStream`: a body held as one string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringStream {
    content: Vec<u8>,
}

impl StringStream {
    /// `StringStream::create($content)` from a string.
    pub fn create(content: impl Into<Vec<u8>>) -> Self {
        Self {
            content: content.into(),
        }
    }

    /// `StringStream::create($content)` from another stream: the same
    /// string stream, or its content.
    ///
    /// # Errors
    ///
    /// When the content of the other stream cannot be read.
    pub fn from_stream(stream: &dyn RequestStream) -> Result<Self> {
        let any: &dyn Any = stream;
        any.downcast_ref::<Self>()
            .cloned()
            .map_or_else(|| Ok(Self::create(stream.stringify()?)), Ok)
    }
}

impl RequestStream for StringStream {
    fn length(&self) -> Option<usize> {
        Some(self.content.len())
    }

    fn stringify(&self) -> Result<Vec<u8>> {
        Ok(self.content.clone())
    }

    fn chunks(&self) -> Chunks {
        Box::new(iter::once(Ok(self.content.clone())))
    }
}
