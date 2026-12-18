//! `EnvVar::get()`: a variable from `$_ENV`, `$_SERVER` or `getenv()`.
//!
//! Rust has no `$_ENV` or `$_SERVER`: [`set_server`] and
//! [`unset_server`] keep the entries a PHP program (or a test) writes to
//! `$_SERVER`, which win over the process environment as in PHP.
//!
//! Upstream: async-aws/core src/EnvVar.php

use std::collections::HashMap;
use std::env;
use std::sync::{LazyLock, Mutex};

static SERVER: LazyLock<Mutex<HashMap<String, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// `$_SERVER[$name] = $value`.
pub fn set_server(name: &str, value: &str) {
    if let Ok(mut server) = SERVER.lock() {
        server.insert(name.to_owned(), value.to_owned());
    }
}

/// `unset($_SERVER[$name])`.
pub fn unset_server(name: &str) {
    if let Ok(mut server) = SERVER.lock() {
        server.remove(name);
    }
}

/// `EnvVar::get($name)`.
#[must_use]
pub fn get(name: &str) -> Option<String> {
    if !name.starts_with("HTTP_")
        && let Some(value) = SERVER
            .lock()
            .ok()
            .and_then(|server| server.get(name).cloned())
    {
        return Some(value);
    }
    env::var_os(name).map(|value| value.to_string_lossy().into_owned())
}
