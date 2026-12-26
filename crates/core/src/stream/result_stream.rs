//! Upstream: async-aws/core src/Stream/ResultStream.php

use super::{Chunks, Resource};
use crate::exception::Result;

/// `ResultStream`: the body of a response.
pub trait ResultStream: Send + Sync {
    /// `getChunks()`: the content while it arrives.
    fn get_chunks(&self) -> Chunks;

    /// `getContentAsString()`: the whole content.
    ///
    /// # Errors
    ///
    /// When the content cannot be read.
    fn get_content_as_string(&self) -> Result<Vec<u8>>;

    /// `getContentAsResource()`: the whole content, at its start.
    ///
    /// # Errors
    ///
    /// When the content cannot be read.
    fn get_content_as_resource(&self) -> Result<Resource>;
}
