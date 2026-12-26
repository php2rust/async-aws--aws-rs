//! `InstanceProvider`: credentials from the EC2 instance metadata service
//! (`IMDSv2` token first, `IMDSv1` without one).
//!
//! Upstream: async-aws/core src/Credentials/InstanceProvider.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_php_fig_log::NullLogger;

use super::{CredentialProvider, Credentials, http_exception_context, metadata_credentials};
use crate::configuration::Configuration;
use crate::exception::Result;
use crate::{SharedHttpClient, SharedLogger};

const TOKEN_ENDPOINT: &str = "http://169.254.169.254/latest/api/token";
const METADATA_ENDPOINT: &str = "http://169.254.169.254/latest/meta-data/iam/security-credentials";

/// `InstanceProvider`.
pub struct InstanceProvider {
    logger: SharedLogger,
    http_client: Option<SharedHttpClient>,
    timeout: f64,
    token_ttl: i64,
}

impl InstanceProvider {
    /// `new InstanceProvider($httpClient, $logger, $timeout, $tokenTtl)`;
    /// without a client, `HttpClient::create()` is made on first use.
    #[must_use]
    pub fn new(
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
        timeout: f64,
        token_ttl: i64,
    ) -> Self {
        Self {
            logger: logger.unwrap_or_else(|| crate::shared_logger(NullLogger)),
            http_client,
            timeout,
            token_ttl,
        }
    }

    fn options(&self, headers: PhpArray) -> PhpArray {
        let mut options = PhpArray::new();
        options.insert("timeout", Value::Float(self.timeout));
        options.insert("headers", Value::Array(headers));
        options
    }

    fn token(&self, client: &SharedHttpClient) -> Option<String> {
        let mut headers = PhpArray::new();
        headers.insert(
            "X-aws-ec2-metadata-token-ttl-seconds",
            Value::Int(self.token_ttl),
        );
        let content = client
            .request("PUT", TOKEN_ENDPOINT.as_bytes(), self.options(headers))
            .and_then(|response| response.get_content(true));
        match content {
            Ok(content) => Some(content.to_string_lossy().into_owned()),
            Err(error) => {
                self.logger.info(
                    "Failed to fetch metadata token for IMDSv2, fallback to IMDSv1.",
                    vec![("exception".to_owned(), http_exception_context(&error))],
                );
                None
            }
        }
    }
}

impl CredentialProvider for InstanceProvider {
    fn get_credentials(&self, _configuration: &Configuration) -> Result<Option<Credentials>> {
        let client = match &self.http_client {
            Some(client) => client.clone(),
            None => crate::default_http_client()?,
        };
        let mut headers = PhpArray::new();
        if let Some(token) = self.token(&client) {
            headers.insert("X-aws-ec2-metadata-token", token.into());
        }
        let profile = client
            .request(
                "GET",
                METADATA_ENDPOINT.as_bytes(),
                self.options(headers.clone()),
            )
            .and_then(|response| response.get_content(true));
        let profile = match profile {
            Ok(profile) => profile.to_string_lossy().into_owned(),
            Err(error) => {
                self.logger.info(
                    "Failed to fetch Profile from Instance Metadata.",
                    vec![("exception".to_owned(), http_exception_context(&error))],
                );
                return Ok(None);
            }
        };
        let url = format!("{METADATA_ENDPOINT}/{profile}");
        metadata_credentials(
            &*client,
            &self.logger,
            "GET",
            &url,
            self.options(headers),
            true,
        )
    }
}
