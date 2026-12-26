//! Reads of a decoded JSON response, as the generated `populateResult*()`
//! methods of the service clients do them: a field of an array with its
//! cast, and lists and maps of what they hold.
//!
//! Upstream: none

use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::value::filter::{FILTER_VALIDATE_BOOLEAN, filter_var};
use php2rs_compatibility_tools::value::{PhpArray, Value, base64, ops};

use crate::php;

/// What an enum gives for a value it does not know.
const UNKNOWN_TO_SDK: &str = "UNKNOWN_TO_SDK";

/// `isset($json[$key]) ? (string) $json[$key] : null`.
#[must_use]
pub fn string(json: &PhpArray, key: &str) -> Option<String> {
    php::get_string(json, key)
}

/// `isset($json[$key]) ? (int) $json[$key] : null`.
#[must_use]
pub fn int(json: &PhpArray, key: &str) -> Option<i64> {
    php::get(json, key).map(ops::to_int)
}

/// `isset($json[$key]) ? (float) $json[$key] : null`.
#[must_use]
pub fn float(json: &PhpArray, key: &str) -> Option<f64> {
    php::get(json, key).map(ops::to_float)
}

/// `filter_var($value, FILTER_VALIDATE_BOOLEAN)`.
#[must_use]
pub fn is_true(value: &Value) -> bool {
    filter_var(value, FILTER_VALIDATE_BOOLEAN, &Value::Null)
        .is_ok_and(|filtered| filtered.is_truthy())
}

/// `isset($json[$key]) ? filter_var($json[$key], FILTER_VALIDATE_BOOLEAN)
/// : null`.
#[must_use]
pub fn boolean(json: &PhpArray, key: &str) -> Option<bool> {
    php::get(json, key).map(is_true)
}

/// `isset($json[$key]) ? base64_decode((string) $json[$key]) : null`.
#[must_use]
pub fn bytes(json: &PhpArray, key: &str) -> Option<Vec<u8>> {
    string(json, key).map(|value| base64::decode(value.as_bytes()))
}

/// `DateTimeImmutable::createFromFormat('U.u', sprintf('%.6F', $value))`
/// of a set field, `None` when it does not parse.
#[must_use]
pub fn date(json: &PhpArray, key: &str) -> Option<DateTimeImmutable> {
    let value = ops::to_float(php::get(json, key)?);
    DateTimeImmutable::create_from_format("U.u", &format!("{value:.6}"), None).ok()
}

/// The same for a field that is always there: the epoch without it, as
/// PHP reads `null` as zero.
#[must_use]
pub fn required_date(json: &PhpArray, key: &str) -> DateTimeImmutable {
    date(json, key).unwrap_or_else(|| DateTimeImmutable::now().set_timestamp(0))
}

/// A name an enum knows, or `UNKNOWN_TO_SDK`.
fn known(value: String, exists: fn(&str) -> bool) -> String {
    if exists(&value) {
        value
    } else {
        UNKNOWN_TO_SDK.to_owned()
    }
}

/// `isset($json[$key]) ? (!Name::exists((string) $json[$key]) ?
/// Name::UNKNOWN_TO_SDK : (string) $json[$key]) : null`.
#[must_use]
pub fn enumeration(json: &PhpArray, key: &str, exists: fn(&str) -> bool) -> Option<String> {
    string(json, key).map(|value| known(value, exists))
}

/// The same for a field that is always there: `UNKNOWN_TO_SDK` without
/// it.
#[must_use]
pub fn required_enumeration(json: &PhpArray, key: &str, exists: fn(&str) -> bool) -> String {
    known(string(json, key).unwrap_or_default(), exists)
}

/// `$json[$key]` when it is a set array (`isset($json[$key])`).
#[must_use]
pub fn array<'a>(json: &'a PhpArray, key: &str) -> Option<&'a PhpArray> {
    php::get(json, key).and_then(php::as_array)
}

/// `$json[$key]` when it is a non-empty array (`!empty($json[$key])`).
#[must_use]
pub fn filled<'a>(json: &'a PhpArray, key: &str) -> Option<&'a PhpArray> {
    array(json, key).filter(|array| !array.is_empty())
}

/// The strings of a list, without its nulls.
#[must_use]
pub fn strings(json: &PhpArray) -> Vec<String> {
    json.values().filter_map(php::to_string).collect()
}

/// The floats of a list, without its nulls.
#[must_use]
pub fn floats(json: &PhpArray) -> Vec<f64> {
    json.values()
        .filter(|value| !matches!(value, Value::Null))
        .map(ops::to_float)
        .collect()
}

/// The names of a list of enum values, without its nulls.
#[must_use]
pub fn enumerations(json: &PhpArray, exists: fn(&str) -> bool) -> Vec<String> {
    strings(json)
        .into_iter()
        .map(|value| known(value, exists))
        .collect()
}

/// The base64 values of a list, decoded, without its nulls.
#[must_use]
pub fn byte_strings(json: &PhpArray) -> Vec<Vec<u8>> {
    strings(json)
        .iter()
        .map(|value| base64::decode(value.as_bytes()))
        .collect()
}

/// A list of arrays, each read by `read`.
#[must_use]
pub fn items<T>(json: &PhpArray, read: impl Fn(&PhpArray) -> T) -> Vec<T> {
    json.values()
        .map(|value| php::as_array(value).map_or_else(|| read(&PhpArray::new()), &read))
        .collect()
}

/// A map of arrays, each read by `read`.
#[must_use]
pub fn entries<T>(json: &PhpArray, read: impl Fn(&PhpArray) -> T) -> Vec<(String, T)> {
    json.iter()
        .map(|(name, value)| {
            (
                String::from_utf8_lossy(&name.bytes()).into_owned(),
                php::as_array(value).map_or_else(|| read(&PhpArray::new()), &read),
            )
        })
        .collect()
}

/// A map of strings.
#[must_use]
pub fn string_entries(json: &PhpArray) -> Vec<(String, String)> {
    json.iter()
        .map(|(name, value)| {
            (
                String::from_utf8_lossy(&name.bytes()).into_owned(),
                php::to_string(value).unwrap_or_default(),
            )
        })
        .collect()
}
