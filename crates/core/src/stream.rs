//! Request bodies: `RequestStream` and the `StringStream` that holds the
//! whole body, as the services' inputs build it.
//!
//! Upstream: async-aws/core src/Stream/RequestStream.php src/Stream/StringStream.php src/Stream/StreamFactory.php

use std::fmt;

use php_value::url;
use sha2::{Digest as _, Sha256};

use crate::exception::{Error, Result};

/// `RequestStream`: a request body.
pub trait RequestStream: Send + Sync + fmt::Debug {
    /// `length()`: the size in bytes, when it is known.
    fn length(&self) -> Option<usize>;

    /// `stringify()`: the whole body.
    fn stringify(&self) -> Vec<u8>;

    /// `getIterator()`: the body's chunks.
    fn chunks(&self) -> Vec<Vec<u8>>;

    /// `hash($algo, $raw)` for `sha256`: hex digits, or the raw bytes.
    fn hash(&self, algo: &str, raw: bool) -> Result<Vec<u8>> {
        hash(algo, &self.stringify(), raw)
    }

    /// The stream as a `StringStream`, when it is one.
    fn as_string_stream(&self) -> Option<&StringStream> {
        None
    }
}

/// `hash($algo, $data, $raw)`, for the `sha256` that `AsyncAws` uses.
pub fn hash(algo: &str, data: &[u8], raw: bool) -> Result<Vec<u8>> {
    if algo != "sha256" {
        return Err(Error::invalid_argument(format!(
            "hash(): Argument #1 ($algo) must be a valid hashing algorithm, \"{algo}\" given"
        )));
    }
    let digest = Sha256::digest(data).to_vec();
    Ok(if raw { digest } else { url::bin2hex(&digest) })
}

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
    #[must_use]
    pub fn from_stream(stream: &dyn RequestStream) -> Self {
        stream
            .as_string_stream()
            .cloned()
            .unwrap_or_else(|| Self::create(stream.stringify()))
    }
}

impl RequestStream for StringStream {
    fn length(&self) -> Option<usize> {
        Some(self.content.len())
    }

    fn stringify(&self) -> Vec<u8> {
        self.content.clone()
    }

    fn chunks(&self) -> Vec<Vec<u8>> {
        vec![self.content.clone()]
    }

    fn as_string_stream(&self) -> Option<&StringStream> {
        Some(self)
    }
}

/// `StreamFactory::create($content)` for a string or null: a
/// `StringStream`.
#[must_use]
pub fn create(content: Option<&[u8]>) -> Box<dyn RequestStream> {
    Box::new(StringStream::create(content.unwrap_or_default()))
}
