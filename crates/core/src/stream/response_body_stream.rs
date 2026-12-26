//! Upstream: async-aws/core src/Stream/ResponseBodyStream.php

use std::io::Cursor;
use std::sync::Mutex;
use std::{fmt, iter, mem};

use symfony_http_client::contracts::ResponseStream;

use super::{Chunks, Resource, ResponseBodyResourceStream, ResultStream, failed, lock};
use crate::Shared;
use crate::exception::{Error, Result};

enum State {
    /// Nothing was read.
    Waiting(ResponseStream),
    /// `$partialRead`: somebody reads the chunks.
    Reading,
    /// `$fallback`: all was read.
    Read(ResponseBodyResourceStream),
}

/// `ResponseBodyStream`: the body of an HTTP response while it arrives.
/// Read all the chunks before you call a method again. The other methods
/// wait for the whole body, which stays in memory.
#[derive(Clone)]
pub struct ResponseBodyStream {
    state: Shared<Mutex<State>>,
}

impl fmt::Debug for ResponseBodyStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResponseBodyStream").finish_non_exhaustive()
    }
}

impl ResponseBodyStream {
    /// `new ResponseBodyStream($responseStream)`.
    #[must_use]
    pub fn new(response_stream: ResponseStream) -> Self {
        Self {
            state: Shared::new(Mutex::new(State::Waiting(response_stream))),
        }
    }

    fn open(&self) -> Result<Chunks> {
        let mut state = lock(&self.state)?;
        let mut stream = match mem::replace(&mut *state, State::Reading) {
            State::Waiting(stream) => stream,
            State::Read(fallback) => {
                let chunks = fallback.get_chunks();
                *state = State::Read(fallback);
                return Ok(chunks);
            }
            State::Reading => {
                return Err(Error::logic(
                    "You can not call \"AsyncAws\\Core\\Stream\\ResponseBodyStream::getChunks\". Another process doesn't reading \"getChunks\" till the end.",
                ));
            }
        };
        drop(state);

        let shared = self.state.clone();
        let mut content = Vec::new();
        let mut done = false;
        Ok(Box::new(iter::from_fn(move || {
            if done {
                return None;
            }
            let chunk = stream
                .next()
                .map(|item| item.and_then(|(_, chunk)| chunk.get_content()));
            match chunk {
                Some(Ok(chunk)) => {
                    let chunk = chunk.as_bytes().to_vec();
                    content.extend_from_slice(&chunk);
                    Some(Ok(chunk))
                }
                Some(Err(error)) => {
                    done = true;
                    Some(Err(Error::network(error)))
                }
                None => {
                    done = true;
                    let resource = Resource::new(Cursor::new(mem::take(&mut content)));
                    match lock(&shared) {
                        Ok(mut state) => {
                            *state = State::Read(ResponseBodyResourceStream::new(resource));
                            None
                        }
                        Err(error) => Some(Err(error)),
                    }
                }
            }
        })))
    }

    /// `$this->fallback`, after all chunks were read.
    fn fallback(&self) -> Result<ResponseBodyResourceStream> {
        if let State::Read(fallback) = &*lock(&self.state)? {
            return Ok(fallback.clone());
        }
        self.open()?.try_for_each(|chunk| chunk.map(drop))?;
        match &*lock(&self.state)? {
            State::Read(fallback) => Ok(fallback.clone()),
            State::Waiting(_) | State::Reading => {
                Err(Error::runtime("Unable to read the content."))
            }
        }
    }
}

impl ResultStream for ResponseBodyStream {
    fn get_chunks(&self) -> Chunks {
        self.open().unwrap_or_else(failed)
    }

    fn get_content_as_string(&self) -> Result<Vec<u8>> {
        self.fallback()?.get_content_as_string()
    }

    fn get_content_as_resource(&self) -> Result<Resource> {
        self.fallback()?.get_content_as_resource()
    }
}
