//! What the generated `requestBody()` methods of the service clients put
//! in a payload: values with their checks, lists and maps for a JSON
//! body, and the numbered names of the query protocol.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::object::StdClass;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, base64, url};

use crate::exception::{Error, Result};
use crate::request::Request;
use crate::stream;

/// The value of a required field, or `InvalidArgument('Missing parameter
/// "<name>" for "<class>". The value cannot be null.')`.
///
/// # Errors
///
/// That exception.
pub fn required<'a, T>(value: Option<&'a T>, name: &str, class: &str) -> Result<&'a T>
where
    T: ?Sized,
{
    value.ok_or_else(|| {
        Error::invalid_argument(format!(
            "Missing parameter \"{name}\" for \"{class}\". The value cannot be null."
        ))
    })
}

/// An enum: its short name and its `exists()`.
#[derive(Debug, Clone, Copy)]
pub struct Enum {
    /// The name in the message.
    pub name: &'static str,
    /// `exists($value)`.
    pub exists: fn(&str) -> bool,
}

/// The value, or `InvalidArgument('Invalid parameter "<name>" for
/// "<class>". The value "<value>" is not a valid "<enum>".')`.
///
/// # Errors
///
/// That exception.
pub fn enumeration(value: &str, name: &str, class: &str, expected: Enum) -> Result<Value> {
    if (expected.exists)(value) {
        Ok(Value::from(value))
    } else {
        Err(Error::invalid_argument(format!(
            "Invalid parameter \"{name}\" for \"{class}\". The value \"{value}\" is not a valid \"{}\".",
            expected.name
        )))
    }
}

/// Checks the names of a map: `InvalidArgument('Invalid key for "<class>".
/// The value "<name>" is not a valid "<enum>".')`.
///
/// # Errors
///
/// That exception.
pub fn check_keys<T>(entries: &[(String, T)], class: &str, expected: Enum) -> Result<()> {
    match entries.iter().find(|(name, _)| !(expected.exists)(name)) {
        None => Ok(()),
        Some((name, _)) => Err(Error::invalid_argument(format!(
            "Invalid key for \"{class}\". The value \"{name}\" is not a valid \"{}\".",
            expected.name
        ))),
    }
}

/// `base64_encode($value)`.
#[must_use]
pub fn base64(value: &[u8]) -> Value {
    Value::from(base64::encode(value))
}

/// `rawurlencode($value)`.
#[must_use]
pub fn rawurlencode(value: &str) -> String {
    String::from_utf8_lossy(&url::rawurlencode(value.as_bytes())).into_owned()
}

/// A list of strings.
#[must_use]
pub fn strings(values: &[String]) -> Value {
    Value::Array(PhpArray::list(
        values.iter().map(|value| Value::from(value.as_str())),
    ))
}

/// A list, each value written by `body`.
pub fn list_of<T>(values: &[T], body: impl Fn(&T) -> Value) -> Value {
    Value::Array(PhpArray::list(values.iter().map(body)))
}

/// A map, each value written by `body`; `new \stdClass()` when it is
/// empty, so that it encodes as `{}`.
pub fn map_of<T>(entries: &[(String, T)], body: impl Fn(&T) -> Value) -> Value {
    if entries.is_empty() {
        return StdClass::object(PhpArray::new());
    }
    let mut payload = PhpArray::new();
    for (name, value) in entries {
        payload.insert(Key::from(name.as_str()), body(value));
    }
    Value::Array(payload)
}

/// [`list_of`] with a `body` that can fail.
///
/// # Errors
///
/// What `body` gives.
pub fn list<T>(values: &[T], body: impl Fn(&T) -> Result<Value>) -> Result<Value> {
    let list: Vec<Value> = values.iter().map(body).collect::<Result<_>>()?;
    Ok(Value::Array(PhpArray::list(list)))
}

/// [`map_of`] with a `body` that can fail.
///
/// # Errors
///
/// What `body` gives.
pub fn map<T>(entries: &[(String, T)], body: impl Fn(&T) -> Result<Value>) -> Result<Value> {
    if entries.is_empty() {
        return Ok(StdClass::object(PhpArray::new()));
    }
    let mut payload = PhpArray::new();
    for (name, value) in entries {
        payload.insert(Key::from(name.as_str()), body(value)?);
    }
    Ok(Value::Array(payload))
}

/// Adds every field of `body` to a query payload, with `prefix` and a
/// point before its name.
pub fn nest(payload: &mut PhpArray, prefix: &str, body: &PhpArray) {
    for (key, value) in body.iter() {
        let key = String::from_utf8_lossy(&key.bytes()).into_owned();
        payload.insert(format!("{prefix}.{key}"), value.clone());
    }
}

/// Adds a map of strings to a query payload: `<name>.entry.1.key` and
/// `<name>.entry.1.value`, and so on.
pub fn query_map(payload: &mut PhpArray, name: &str, entries: &[(String, String)]) {
    for (index, (key, value)) in entries.iter().enumerate() {
        let index = index + 1;
        payload.insert(
            format!("{name}.entry.{index}.key"),
            Value::from(key.as_str()),
        );
        payload.insert(
            format!("{name}.entry.{index}.value"),
            Value::from(value.as_str()),
        );
    }
}

/// The request of a query-protocol operation: `http_build_query(['Action'
/// => $action, 'Version' => $version] + $payload)`.
#[must_use]
pub fn query_request(action: &str, version: &str, payload: &PhpArray) -> Request {
    let mut query = PhpArray::new();
    query.insert("Action", Value::from(action));
    query.insert("Version", Value::from(version));
    for (key, value) in payload.iter() {
        if query.get(key).is_none() {
            query.insert(key.clone(), value.clone());
        }
    }
    let body = url::http_build_query(&query, b"&").unwrap_or_default();
    Request::new(
        "POST",
        "/",
        Vec::new(),
        vec![(
            "content-type".to_owned(),
            "application/x-www-form-urlencoded".to_owned(),
        )],
        stream::create(Some(&body)),
        "",
    )
}
