//! `Input`: an operation's input, which builds its request.
//!
//! Upstream: async-aws/core src/Input.php

use crate::exception::Result;
use crate::request::Request;

/// `Input`: the `@region` option and the request.
pub trait Input {
    /// `getRegion()`.
    fn get_region(&self) -> Option<&str>;

    /// `request()`.
    fn request(&self) -> Result<Request>;
}
