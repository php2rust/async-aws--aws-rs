//! Reads of PHP arrays and values as `AsyncAws` does them: `$array['key']`,
//! `(string) $value` and `isset($headers['name'][0])`.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `$array[$key] ?? null`, `None` for a null.
#[must_use]
pub fn get<'a>(array: &'a PhpArray, key: &str) -> Option<&'a Value> {
    array
        .get(&Key::from(key))
        .filter(|value| !matches!(value, Value::Null))
}

/// `(string) $value`, `None` for null and for what has no string form.
#[must_use]
pub fn to_string(value: &Value) -> Option<String> {
    if matches!(value, Value::Null) {
        return None;
    }
    value
        .to_php_string()
        .map(|string| string.to_string_lossy().into_owned())
}

/// `isset($array[$key]) ? (string) $array[$key] : null`.
#[must_use]
pub fn get_string(array: &PhpArray, key: &str) -> Option<String> {
    get(array, key).and_then(to_string)
}

/// `$value` as an array, for a value that holds one.
#[must_use]
pub const fn as_array(value: &Value) -> Option<&PhpArray> {
    match value {
        Value::Array(array) => Some(array),
        _ => None,
    }
}

/// `$headers[$name][0] ?? null`: the first value of a header, by its
/// lower-case name.
#[must_use]
pub fn header(headers: &PhpArray, name: &str) -> Option<String> {
    get(headers, name)
        .and_then(as_array)
        .and_then(|values| values.get(&Key::Int(0)))
        .and_then(to_string)
}

/// `uniqid($prefix, true)`: the prefix, the time in seconds and
/// microseconds as 8 and 5 hex digits, and a random number below 10 with
/// 8 decimals.
#[must_use]
pub fn uniqid_more_entropy(prefix: &str) -> String {
    use std::hash::{BuildHasher as _, RandomState};
    use std::time::{SystemTime, UNIX_EPOCH};

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let random = RandomState::new().hash_one(now.as_nanos());
    let lcg = f64::from(u32::try_from(random % 1_000_000_000).unwrap_or(0)) / 100_000_000.0;
    format!(
        "{prefix}{:08x}{:05x}{lcg:.8}",
        now.as_secs(),
        now.subsec_micros()
    )
}
