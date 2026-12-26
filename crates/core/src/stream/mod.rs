//! Request bodies (`RequestStream`) and response bodies (`ResultStream`).
//!
//! A stream is a value that gives its chunks as an iterator. The iterator
//! owns what it reads, so that an HTTP client can keep it; a chunk that
//! cannot be read is an error, after which the iterator ends.
//!
//! PHP's `resource` is a [`Resource`]: a shared handle to anything that
//! can be read and that can seek, such as a file.
//!
//! Upstream: async-aws/core src/Stream/RequestStream.php src/Stream/ReadOnceResultStream.php src/Stream/StreamFactory.php

mod callable_stream;
mod fixed_size_stream;
mod iterable_stream;
mod resource_stream;
mod response_body_resource_stream;
mod response_body_stream;
mod result_stream;
mod rewindable_stream;
mod string_stream;

use std::any::Any;
use std::sync::{Mutex, MutexGuard};
use std::{fmt, iter};

pub use callable_stream::CallableStream;
pub use fixed_size_stream::FixedSizeStream;
pub use iterable_stream::IterableStream;
use php2rs_compatibility_tools::value::url;
pub use resource_stream::{ReadSeek, Resource, ResourceStream};
pub use response_body_resource_stream::ResponseBodyResourceStream;
pub use response_body_stream::ResponseBodyStream;
pub use result_stream::ResultStream;
pub use rewindable_stream::RewindableStream;
use sha2::{Digest as _, Sha256};
pub use string_stream::StringStream;

use crate::Shared;
use crate::exception::{Error, Result};

/// The `$chunkSize` of the upstream constructors.
pub const DEFAULT_CHUNK_SIZE: usize = 64 * 1024;

/// The chunks of a body. An error ends them.
pub type Chunks = Box<dyn Iterator<Item = Result<Vec<u8>>> + Send>;

/// `RequestStream`: a request body.
pub trait RequestStream: Any + Send + Sync + fmt::Debug {
    /// `length()`: the size in bytes, when it is known.
    fn length(&self) -> Option<usize>;

    /// `stringify()`: the whole body.
    ///
    /// # Errors
    ///
    /// When the content cannot be read.
    fn stringify(&self) -> Result<Vec<u8>> {
        collect(self.chunks())
    }

    /// `getIterator()`: the body's chunks.
    fn chunks(&self) -> Chunks;

    /// `hash($algo, $raw)`: hex digits, or the raw bytes. `AsyncAws` uses
    /// `sha256` only, and so does the port.
    ///
    /// # Errors
    ///
    /// When the content cannot be read, or for another algorithm.
    fn hash(&self, algo: &str, raw: bool) -> Result<Vec<u8>> {
        let mut context = hash_init(algo)?;
        for chunk in self.chunks() {
            context.update(chunk?);
        }
        Ok(hash_final(context, raw))
    }

    /// `instanceof ReadOnceResultStream`: the content can be read only
    /// once.
    fn is_read_once(&self) -> bool {
        false
    }
}

/// `implode('', iterator_to_array($stream))`.
fn collect(chunks: Chunks) -> Result<Vec<u8>> {
    let mut content = Vec::new();
    for chunk in chunks {
        content.extend(chunk?);
    }
    Ok(content)
}

/// Chunks that are one error.
fn failed(error: Error) -> Chunks {
    Box::new(iter::once(Err(error)))
}

/// The state that a stream shares with its iterators.
fn lock<T: ?Sized>(state: &Mutex<T>) -> Result<MutexGuard<'_, T>> {
    state
        .lock()
        .map_err(|_| Error::logic("The stream is in use by a thread that panicked."))
}

/// `hash_init($algo)`.
fn hash_init(algo: &str) -> Result<Sha256> {
    if algo == "sha256" {
        Ok(Sha256::new())
    } else {
        Err(Error::invalid_argument(format!(
            "hash(): Argument #1 ($algo) must be a valid hashing algorithm, \"{algo}\" given"
        )))
    }
}

/// `hash_final($context, $raw)`.
fn hash_final(context: Sha256, raw: bool) -> Vec<u8> {
    let digest = context.finalize().to_vec();
    if raw { digest } else { url::bin2hex(&digest) }
}

/// `hash($algo, $data, $raw)`, for the `sha256` that `AsyncAws` uses.
///
/// # Errors
///
/// For another algorithm.
pub fn hash(algo: &str, data: &[u8], raw: bool) -> Result<Vec<u8>> {
    let mut context = hash_init(algo)?;
    context.update(data);
    Ok(hash_final(context, raw))
}

/// `StreamFactory::create($content)` for a string or null.
#[must_use]
pub fn create(content: Option<&[u8]>) -> Shared<dyn RequestStream> {
    Shared::new(StringStream::create(content.unwrap_or_default()))
}

/// What `StreamFactory::create()` makes a stream of, except a string.
pub enum Content {
    /// A callable, which gives the next piece for a size, and an empty
    /// piece at the end.
    Callable(Box<dyn FnMut(usize) -> Result<Vec<u8>> + Send>),
    /// An iterable of strings.
    Iterable(Box<dyn Iterator<Item = Vec<u8>> + Send>),
    /// A resource.
    Resource(Resource),
}

impl fmt::Debug for Content {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Callable(_) => "Callable",
            Self::Iterable(_) => "Iterable",
            Self::Resource(_) => "Resource",
        })
    }
}

/// `StreamFactory::create($content, $preferredChunkSize)` for the other
/// contents.
#[must_use]
pub fn create_from(content: Content, preferred_chunk_size: usize) -> Shared<dyn RequestStream> {
    match content {
        Content::Callable(content) => {
            Shared::new(CallableStream::create(content, preferred_chunk_size))
        }
        Content::Iterable(content) => Shared::new(IterableStream::create(content)),
        Content::Resource(content) => {
            Shared::new(ResourceStream::create(content, preferred_chunk_size))
        }
    }
}
