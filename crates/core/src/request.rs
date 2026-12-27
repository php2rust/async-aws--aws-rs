//! `Request`: the HTTP request an input builds, which the signer then
//! completes; and `BuildHttpQueryTrait::buildHttpQuery()`.
//!
//! Upstream: async-aws/core src/Request.php src/HttpClient/BuildHttpQueryTrait.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, json, url, vars};

use crate::exception::{Error, Result};
use crate::stream::RequestStream;
use crate::{Shared, php, stream};

/// A query parameter's value: one string, or a list of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryValue {
    /// One value.
    Single(String),
    /// A list of values (`name=a&name=b`).
    List(Vec<String>),
}

impl From<&str> for QueryValue {
    fn from(value: &str) -> Self {
        Self::Single(value.to_owned())
    }
}

impl From<String> for QueryValue {
    fn from(value: String) -> Self {
        Self::Single(value)
    }
}

/// Query parameters in order.
pub type Query = Vec<(String, QueryValue)>;

/// `rawurlencode($value)` as a string.
#[must_use]
pub fn rawurlencode(value: &str) -> String {
    String::from_utf8_lossy(&url::rawurlencode(value.as_bytes())).into_owned()
}

/// `buildHttpQuery($query)`: `name=value` pairs, RFC 3986 encoded, one per
/// value of a list.
#[must_use]
pub fn build_http_query(query: &Query) -> String {
    let mut pairs = Vec::new();
    for (key, value) in query {
        let key = rawurlencode(key);
        match value {
            QueryValue::Single(value) => pairs.push(format!("{key}={}", rawurlencode(value))),
            QueryValue::List(values) => {
                for value in values {
                    pairs.push(format!("{key}={}", rawurlencode(value)));
                }
            }
        }
    }
    pairs.join("&")
}

/// `strtr($name, UPPER, LOWER)`: lower case, `_` as `-`.
fn normalize(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c == '_' {
                '-'
            } else {
                c.to_ascii_lowercase()
            }
        })
        .collect()
}

/// The parts of an endpoint `setEndpoint()` keeps.
#[derive(Debug, Clone)]
struct Parsed {
    scheme: String,
    host: String,
    port: Option<i64>,
}

/// `Request`.
#[derive(Debug)]
pub struct Request {
    method: String,
    uri: String,
    headers: Vec<(String, String)>,
    body: Shared<dyn RequestStream>,
    query_string: Option<String>,
    query: Query,
    endpoint: String,
    host_prefix: String,
    parsed: Option<Parsed>,
}

impl Request {
    /// `new Request($method, $uri, $query, $headers, $body, $hostPrefix)`.
    pub fn new(
        method: impl Into<String>,
        uri: impl Into<String>,
        query: Query,
        headers: Vec<(String, String)>,
        body: Shared<dyn RequestStream>,
        host_prefix: impl Into<String>,
    ) -> Self {
        let mut request = Self {
            method: method.into(),
            uri: uri.into(),
            headers: Vec::new(),
            body,
            query_string: None,
            query,
            endpoint: String::new(),
            host_prefix: host_prefix.into(),
            parsed: None,
        };
        for (name, value) in headers {
            request.headers.retain(|(existing, _)| *existing != name);
            request.headers.push((name, value));
        }
        request
    }

    /// `getMethod()`.
    #[must_use]
    pub fn get_method(&self) -> &str {
        &self.method
    }

    /// `setMethod($method)`.
    pub fn set_method(&mut self, method: impl Into<String>) {
        self.method = method.into();
    }

    /// `getUri()`.
    #[must_use]
    pub fn get_uri(&self) -> &str {
        &self.uri
    }

    fn header_index(&self, name: &str) -> Option<usize> {
        let normalized = normalize(name);
        self.headers
            .iter()
            .rposition(|(existing, _)| normalize(existing) == normalized)
    }

    /// `hasHeader($name)`, case-insensitive (`_` is `-`).
    #[must_use]
    pub fn has_header(&self, name: &str) -> bool {
        self.header_index(name).is_some()
    }

    /// `setHeader($name, $value)`: replaces the header of the same
    /// normalized name.
    pub fn set_header(&mut self, name: &str, value: impl Into<String>) {
        if let Some(index) = self.header_index(name) {
            self.headers.remove(index);
        }
        self.headers.retain(|(existing, _)| existing != name);
        self.headers.push((name.to_owned(), value.into()));
    }

    /// `getHeaders()`: names as they were set, in order.
    #[must_use]
    pub fn get_headers(&self) -> &[(String, String)] {
        &self.headers
    }

    /// `getHeader($name)`.
    #[must_use]
    pub fn get_header(&self, name: &str) -> Option<&str> {
        self.header_index(name)
            .map(|index| self.headers[index].1.as_str())
    }

    /// `removeHeader($name)`.
    pub fn remove_header(&mut self, name: &str) {
        if let Some(index) = self.header_index(name) {
            self.headers.remove(index);
        }
    }

    /// `getBody()`.
    #[must_use]
    pub fn get_body(&self) -> &dyn RequestStream {
        &*self.body
    }

    /// `getBody()` as a handle, for a reader that keeps the body.
    #[must_use]
    pub fn body_handle(&self) -> Shared<dyn RequestStream> {
        self.body.clone()
    }

    /// `setBody($body)`.
    pub fn set_body(&mut self, body: Shared<dyn RequestStream>) {
        self.body = body;
    }

    /// `hasQueryAttribute($name)`.
    #[must_use]
    pub fn has_query_attribute(&self, name: &str) -> bool {
        self.query.iter().any(|(key, _)| key == name)
    }

    /// `removeQueryAttribute($name)`.
    pub fn remove_query_attribute(&mut self, name: &str) {
        self.query.retain(|(key, _)| key != name);
        self.query_string = None;
        self.endpoint.clear();
    }

    /// `setQueryAttribute($name, $value)`.
    pub fn set_query_attribute(&mut self, name: &str, value: QueryValue) {
        if let Some(entry) = self.query.iter_mut().find(|(key, _)| key == name) {
            entry.1 = value;
        } else {
            self.query.push((name.to_owned(), value));
        }
        self.query_string = None;
        self.endpoint.clear();
    }

    /// `getQueryAttribute($name)`.
    #[must_use]
    pub fn get_query_attribute(&self, name: &str) -> Option<&QueryValue> {
        self.query
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }

    /// `getQuery()`.
    #[must_use]
    pub const fn get_query(&self) -> &Query {
        &self.query
    }

    /// `getHostPrefix()`.
    #[must_use]
    pub fn get_host_prefix(&self) -> &str {
        &self.host_prefix
    }

    /// `setHostPrefix($hostPrefix)`.
    pub fn set_host_prefix(&mut self, host_prefix: impl Into<String>) {
        self.host_prefix = host_prefix.into();
        self.endpoint.clear();
    }

    /// `getEndpoint()`: the full URL, once `setEndpoint()` was called.
    pub fn get_endpoint(&mut self) -> Result<&str> {
        if self.endpoint.is_empty() {
            let Some(parsed) = self.parsed.clone() else {
                return Err(Error::logic(
                    "Request::$endpoint must be set before using it.",
                ));
            };
            let mut endpoint = format!("{}://{}{}", parsed.scheme, self.host_prefix, parsed.host);
            if let Some(port) = parsed.port {
                endpoint.push(':');
                endpoint.push_str(&port.to_string());
            }
            endpoint.push_str(&self.uri);
            if !self.query.is_empty() {
                endpoint.push(if self.uri.contains('?') { '&' } else { '?' });
                endpoint.push_str(&self.query_string());
            }
            self.endpoint = endpoint;
        }
        Ok(&self.endpoint)
    }

    /// `setEndpoint($endpoint)`: the scheme, host and port, the path as
    /// the URI and the query as the query attributes.
    pub fn set_endpoint(&mut self, endpoint: &str) -> Result<()> {
        if self.parsed.is_some() {
            return Err(Error::logic(
                "Request::$endpoint cannot be changed after it has a value.",
            ));
        }
        let invalid =
            || Error::invalid_argument(format!("The endpoint \"{endpoint}\" is invalid."));
        let url = url::parse_url(endpoint.as_bytes()).ok_or_else(invalid)?;
        let (Some(scheme), Some(host)) = (url.scheme, url.host) else {
            return Err(invalid());
        };
        self.parsed = Some(Parsed {
            scheme: String::from_utf8_lossy(&scheme).into_owned(),
            host: String::from_utf8_lossy(&host).into_owned(),
            port: url.port,
        });
        let query = url.query.unwrap_or_default();
        self.query_string = Some(String::from_utf8_lossy(&query).into_owned());
        self.query = query_from_array(&vars::parse_str(&query));
        self.uri = url.path.map_or_else(
            || "/".to_owned(),
            |path| String::from_utf8_lossy(&path).into_owned(),
        );
        Ok(())
    }

    fn query_string(&mut self) -> String {
        if self.query_string.is_none() {
            self.query_string = Some(build_http_query(&self.query));
        }
        self.query_string.clone().unwrap_or_default()
    }
}

/// A `parse_str()` result as query attributes: strings, and lists of the
/// strings of an array.
#[must_use]
pub fn query_from_array(array: &PhpArray) -> Query {
    array
        .iter()
        .map(|(key, value)| {
            let key = match key {
                Key::Int(int) => int.to_string(),
                Key::Str(string) => string.to_string_lossy().into_owned(),
            };
            let value = match value {
                Value::Array(values) => QueryValue::List(
                    values
                        .values()
                        .map(|value| php::to_string(value).unwrap_or_default())
                        .collect(),
                ),
                value => QueryValue::Single(php::to_string(value).unwrap_or_default()),
            };
            (key, value)
        })
        .collect()
}

/// What the generated JSON inputs build: `json_encode($payload,
/// JSON_THROW_ON_ERROR)`, or `{}` for an empty payload.
///
/// # Errors
///
/// A `RuntimeException` when the payload does not encode (`\JsonException`).
pub fn json_body(payload: &PhpArray) -> Result<String> {
    if payload.is_empty() {
        return Ok("{}".to_owned());
    }
    json::encode(
        &Value::Array(payload.clone()),
        json::JSON_THROW_ON_ERROR,
        512,
    )
    .ok()
    .and_then(|encoded| encoded.json)
    .ok_or_else(|| Error::runtime("The request body does not encode as JSON."))
}

/// `new Request('POST', '/', [], $headers, StreamFactory::create($body))`
/// of an `application/x-amz-json-1.0` operation: the `X-Amz-Target` header
/// names it.
///
/// # Errors
///
/// What [`json_body`] gives.
pub fn json_rpc_request(target: &str, payload: &PhpArray) -> Result<Request> {
    json_target_request("application/x-amz-json-1.0", target, payload)
}

/// [`json_rpc_request`] of an `application/x-amz-json-1.1` operation.
///
/// # Errors
///
/// What [`json_body`] gives.
pub fn json_rpc_1_1_request(target: &str, payload: &PhpArray) -> Result<Request> {
    json_target_request("application/x-amz-json-1.1", target, payload)
}

fn json_target_request(content_type: &str, target: &str, payload: &PhpArray) -> Result<Request> {
    let body = json_body(payload)?;
    Ok(Request::new(
        "POST",
        "/",
        Vec::new(),
        vec![
            ("Content-Type".to_owned(), content_type.to_owned()),
            ("X-Amz-Target".to_owned(), target.to_owned()),
            ("Accept".to_owned(), "application/json".to_owned()),
        ],
        stream::create(Some(body.as_bytes())),
        "",
    ))
}
