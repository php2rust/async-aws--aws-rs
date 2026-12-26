//! Upstream: async-aws/core src/Test/SimpleResultStream.php

use std::io::Cursor;
use std::iter;

use crate::exception::Result;
use crate::stream::{Chunks, Resource, ResultStream};

/// `SimpleResultStream`: a response body for tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimpleResultStream {
    data: Vec<u8>,
}

impl SimpleResultStream {
    /// `new SimpleResultStream($data)`.
    pub fn new(data: impl Into<Vec<u8>>) -> Self {
        Self { data: data.into() }
    }
}

impl ResultStream for SimpleResultStream {
    fn get_chunks(&self) -> Chunks {
        Box::new(iter::once(Ok(self.data.clone())))
    }

    fn get_content_as_string(&self) -> Result<Vec<u8>> {
        Ok(self.data.clone())
    }

    fn get_content_as_resource(&self) -> Result<Resource> {
        Ok(Resource::new(Cursor::new(self.data.clone())))
    }
}
