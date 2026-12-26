//! AWS Signature Version 4: signs a request's headers, or presigns its
//! URL.
//!
//! Upstream: async-aws/core src/Signer/Signer.php src/Signer/SignerV4.php src/Signer/SigningContext.php

use hmac::{Hmac, KeyInit as _, Mac as _};
use php2rs_compatibility_tools::date::{DateTimeImmutable, DateTimeZone};
use php2rs_compatibility_tools::value::{url, vars};
use sha2::Sha256;

use crate::Shared;
use crate::credentials::Credentials;
use crate::exception::{Error, Result};
use crate::request::{QueryValue, Request, rawurlencode};
use crate::request_context::RequestContext;
use crate::stream::{RewindableStream, StringStream};
use crate::{request, stream};

const ALGORITHM_REQUEST: &str = "AWS4-HMAC-SHA256";

/// Headers that are never signed.
const BLACKLIST_HEADERS: [&str; 22] = [
    "cache-control",
    "content-length",
    "expect",
    "max-forwards",
    "pragma",
    "range",
    "te",
    "if-match",
    "if-none-match",
    "if-modified-since",
    "if-unmodified-since",
    "if-range",
    "accept",
    "authorization",
    "proxy-authorization",
    "from",
    "referer",
    "user-agent",
    "x-amz-user-agent",
    "x-amzn-trace-id",
    "aws-sdk-invocation-id",
    "aws-sdk-retry",
];

/// Headers that a presigned URL leaves out as well.
const PRESIGN_BLACKLIST_HEADERS: [&str; 1] = ["content-type"];

/// `Signer`.
pub trait Signer: Send + Sync {
    /// `sign($request, $credentials, $context)`: the `Authorization`
    /// header and what it covers.
    fn sign(
        &self,
        request: &mut Request,
        credentials: &Credentials,
        context: &RequestContext,
    ) -> Result<()>;

    /// `presign($request, $credentials, $context)`: the signature in the
    /// query.
    fn presign(
        &self,
        request: &mut Request,
        credentials: &Credentials,
        context: &RequestContext,
    ) -> Result<()>;
}

/// `SigningContext`: what a signature is built from.
#[derive(Debug, Clone)]
pub struct SigningContext {
    now: DateTimeImmutable,
    credential_string: String,
    signing_key: Vec<u8>,
    signature: String,
}

impl SigningContext {
    /// `getNow()`.
    #[must_use]
    pub const fn get_now(&self) -> &DateTimeImmutable {
        &self.now
    }

    /// `getCredentialString()`.
    #[must_use]
    pub fn get_credential_string(&self) -> &str {
        &self.credential_string
    }

    /// `getSigningKey()`.
    #[must_use]
    pub fn get_signing_key(&self) -> &[u8] {
        &self.signing_key
    }

    /// `getSignature()`.
    #[must_use]
    pub fn get_signature(&self) -> &str {
        &self.signature
    }
}

/// `hash_hmac('sha256', $data, $key, true)`.
fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(key) else {
        return Vec::new();
    };
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn hex(bytes: &[u8]) -> String {
    String::from_utf8_lossy(&url::bin2hex(bytes)).into_owned()
}

/// `SignerV4`.
#[derive(Debug, Clone)]
pub struct SignerV4 {
    scope_name: String,
    region: String,
}

impl SignerV4 {
    /// `new SignerV4($scopeName, $region)`.
    pub fn new(scope_name: impl Into<String>, region: impl Into<String>) -> Self {
        Self {
            scope_name: scope_name.into(),
            region: region.into(),
        }
    }

    fn now(context: &RequestContext) -> DateTimeImmutable {
        let utc = DateTimeZone::utc();
        context
            .get_current_date()
            .cloned()
            .unwrap_or_else(DateTimeImmutable::now)
            .set_timezone(&utc)
    }

    /// `buildBodyDigest($request, $isPresign)`.
    fn build_body_digest(request: &mut Request) -> Result<String> {
        let hash = if let Some(hash) = request.get_header("X-Amz-Content-Sha256") {
            hash.to_owned()
        } else {
            if request.get_body().is_read_once() {
                let body = RewindableStream::create(request.body_handle());
                request.set_body(Shared::new(body));
            }
            String::from_utf8_lossy(&request.get_body().hash("sha256", false)?).into_owned()
        };
        if hash == "UNSIGNED-PAYLOAD" {
            request.set_header("X-Amz-Content-Sha256", hash.clone());
        }
        Ok(hash)
    }

    /// `buildCanonicalPath($request)`.
    fn build_canonical_path(request: &Request) -> String {
        let encoded = rawurlencode(request.get_uri().trim_start_matches('/'));
        format!("/{}", encoded.replace("%2F", "/"))
    }

    fn handle_signature(
        &self,
        request: &mut Request,
        credentials: &Credentials,
        now: &DateTimeImmutable,
        expires: &DateTimeImmutable,
        is_presign: bool,
    ) -> Result<()> {
        for name in [
            "X-Amz-Algorithm",
            "X-Amz-Signature",
            "X-Amz-Security-Token",
            "X-Amz-Date",
            "X-Amz-Expires",
            "X-Amz-Credential",
            "X-Amz-SignedHeaders",
        ] {
            request.remove_query_attribute(name);
        }
        Self::sanitize_host_for_header(request)?;
        Self::assign_amz_query_values(request, credentials, is_presign);
        Self::build_time(request, now, expires, is_presign)?;
        let credential_scope = self.build_credential_string(request, credentials, now, is_presign);
        let mut context = SigningContext {
            now: now.clone(),
            credential_string: credential_scope.join("/"),
            signing_key: Self::build_signing_key(credentials, &credential_scope),
            signature: String::new(),
        };
        if is_presign {
            Self::convert_body_to_query(request)?;
        } else {
            let body = StringStream::from_stream(request.get_body())?;
            request.set_body(Shared::new(body));
        }
        let body_digest = Self::build_body_digest(request)?;
        if is_presign {
            Self::convert_header_to_query(request);
        }
        let canonical_headers = Self::build_canonical_headers(request, is_presign);
        let canonical_request =
            Self::build_canonical_request(request, &canonical_headers, &body_digest);
        let string_to_sign = Self::build_string_to_sign(
            &context.now,
            &context.credential_string,
            &canonical_request,
        );
        context.signature = hex(&hmac_sha256(
            &context.signing_key,
            string_to_sign.as_bytes(),
        ));
        let signed_headers: Vec<&str> = canonical_headers
            .iter()
            .map(|(key, _)| key.as_str())
            .collect();
        if is_presign {
            request.set_query_attribute("X-Amz-Signature", context.signature.into());
        } else {
            request.set_header(
                "Authorization",
                format!(
                    "{ALGORITHM_REQUEST} Credential={}/{}, SignedHeaders={}, Signature={}",
                    credentials.get_access_key_id(),
                    credential_scope.join("/"),
                    signed_headers.join(";"),
                    context.signature
                ),
            );
        }
        Ok(())
    }

    fn sanitize_host_for_header(request: &mut Request) -> Result<()> {
        let endpoint = request.get_endpoint()?.to_owned();
        let Some(url) = url::parse_url(endpoint.as_bytes()) else {
            return Err(Error::invalid_argument(format!(
                "The endpoint \"{endpoint}\" is invalid."
            )));
        };
        let Some(host) = url.host else {
            return Ok(());
        };
        let mut host = String::from_utf8_lossy(&host).into_owned();
        if let Some(port) = url.port {
            host.push(':');
            host.push_str(&port.to_string());
        }
        request.set_header("Host", host);
        Ok(())
    }

    fn assign_amz_query_values(request: &mut Request, credentials: &Credentials, is_presign: bool) {
        if is_presign {
            request.set_query_attribute("X-Amz-Algorithm", ALGORITHM_REQUEST.into());
            if let Some(token) = credentials.get_session_token() {
                request.set_query_attribute("X-Amz-Security-Token", token.into());
            }
            return;
        }
        if let Some(token) = credentials.get_session_token() {
            request.set_header("X-Amz-Security-Token", token);
        }
    }

    fn build_time(
        request: &mut Request,
        now: &DateTimeImmutable,
        expires: &DateTimeImmutable,
        is_presign: bool,
    ) -> Result<()> {
        let date = now.format("Ymd\\THis\\Z");
        if is_presign {
            let duration = expires.get_timestamp() - now.get_timestamp();
            if duration > 604_800 {
                return Err(Error::invalid_argument(
                    "The expiration date of presigned URL must be less than one week",
                ));
            }
            if duration < 0 {
                return Err(Error::invalid_argument(
                    "The expiration date of presigned URL must be in the future",
                ));
            }
            request.set_query_attribute("X-Amz-Date", date.into());
            request.set_query_attribute("X-Amz-Expires", duration.to_string().into());
        } else {
            request.set_header("X-Amz-Date", date);
        }
        Ok(())
    }

    fn build_credential_string(
        &self,
        request: &mut Request,
        credentials: &Credentials,
        now: &DateTimeImmutable,
        is_presign: bool,
    ) -> Vec<String> {
        let scope = vec![
            now.format("Ymd"),
            self.region.clone(),
            self.scope_name.clone(),
            "aws4_request".to_owned(),
        ];
        if is_presign {
            request.set_query_attribute(
                "X-Amz-Credential",
                format!("{}/{}", credentials.get_access_key_id(), scope.join("/")).into(),
            );
        }
        scope
    }

    fn convert_header_to_query(request: &mut Request) {
        let headers = request.get_headers().to_vec();
        for (name, value) in headers {
            let lower = name.to_lowercase();
            if lower.starts_with("x-amz") {
                request.set_query_attribute(&name, value.into());
            }
            if BLACKLIST_HEADERS.contains(&lower.as_str())
                || PRESIGN_BLACKLIST_HEADERS.contains(&lower.as_str())
            {
                request.remove_header(&name);
            }
        }
        request.remove_header("X-Amz-Content-Sha256");
    }

    fn convert_body_to_query(request: &mut Request) -> Result<()> {
        if request.get_method() != "POST" {
            return Ok(());
        }
        request.set_method("GET");
        if request.get_header("Content-Type") == Some("application/x-www-form-urlencoded") {
            let params = vars::parse_str(&request.get_body().stringify()?);
            for (name, value) in request::query_from_array(&params) {
                request.set_query_attribute(&name, value);
            }
        }
        request.remove_header("content-type");
        request.remove_header("content-length");
        request.set_body(Shared::new(StringStream::create("")));
        Ok(())
    }

    fn build_canonical_headers(request: &mut Request, is_presign: bool) -> Vec<(String, String)> {
        let mut canonical: Vec<(String, String)> = Vec::new();
        for (key, value) in request.get_headers() {
            let key = key.to_lowercase();
            if BLACKLIST_HEADERS.contains(&key.as_str()) {
                continue;
            }
            let mut collapsed = String::new();
            let mut in_space = false;
            for c in value.chars() {
                if matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0B' | '\x0C') {
                    if !in_space {
                        collapsed.push(' ');
                    }
                    in_space = true;
                } else {
                    collapsed.push(c);
                    in_space = false;
                }
            }
            let line = format!("{key}:{collapsed}");
            canonical.retain(|(existing, _)| *existing != key);
            canonical.push((key, line));
        }
        canonical.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        if is_presign {
            let names: Vec<&str> = canonical.iter().map(|(key, _)| key.as_str()).collect();
            request.set_query_attribute("X-Amz-SignedHeaders", names.join(";").into());
        }
        canonical
    }

    fn build_canonical_request(
        request: &Request,
        headers: &[(String, String)],
        body_digest: &str,
    ) -> String {
        let lines: Vec<&str> = headers.iter().map(|(_, line)| line.as_str()).collect();
        let names: Vec<&str> = headers.iter().map(|(key, _)| key.as_str()).collect();
        [
            request.get_method().to_owned(),
            Self::build_canonical_path(request),
            Self::build_canonical_query(request),
            lines.join("\n"),
            String::new(),
            names.join(";"),
            body_digest.to_owned(),
        ]
        .join("\n")
    }

    fn build_canonical_query(request: &Request) -> String {
        let mut query: Vec<&(String, QueryValue)> = request
            .get_query()
            .iter()
            .filter(|(key, _)| key != "X-Amz-Signature")
            .collect();
        if query.is_empty() {
            return String::new();
        }
        query.sort_by_key(|a| rawurlencode(&a.0));
        let mut encoded = Vec::new();
        for (key, values) in query {
            match values {
                QueryValue::Single(value) => {
                    encoded.push(format!("{}={}", rawurlencode(key), rawurlencode(value)));
                }
                QueryValue::List(values) => {
                    let mut values = values.clone();
                    values.sort();
                    for value in values {
                        encoded.push(format!("{}={}", rawurlencode(key), rawurlencode(&value)));
                    }
                }
            }
        }
        encoded.join("&")
    }

    fn build_string_to_sign(
        now: &DateTimeImmutable,
        credential_string: &str,
        canonical_request: &str,
    ) -> String {
        let digest =
            stream::hash("sha256", canonical_request.as_bytes(), false).unwrap_or_default();
        [
            ALGORITHM_REQUEST.to_owned(),
            now.format("Ymd\\THis\\Z"),
            credential_string.to_owned(),
            String::from_utf8_lossy(&digest).into_owned(),
        ]
        .join("\n")
    }

    fn build_signing_key(credentials: &Credentials, scope: &[String]) -> Vec<u8> {
        let mut key = format!("AWS4{}", credentials.get_secret_key()).into_bytes();
        for part in scope {
            key = hmac_sha256(&key, part.as_bytes());
        }
        key
    }
}

impl Signer for SignerV4 {
    fn sign(
        &self,
        request: &mut Request,
        credentials: &Credentials,
        context: &RequestContext,
    ) -> Result<()> {
        let now = Self::now(context);
        self.handle_signature(request, credentials, &now, &now, false)
    }

    fn presign(
        &self,
        request: &mut Request,
        credentials: &Credentials,
        context: &RequestContext,
    ) -> Result<()> {
        let now = Self::now(context);
        let expires = context.get_expiration_date().map_or_else(
            || now.set_timestamp(now.get_timestamp() + 3600),
            Clone::clone,
        );
        self.handle_signature(request, credentials, &now, &expires, true)
    }
}
