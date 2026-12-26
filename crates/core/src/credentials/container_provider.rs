//! `ContainerProvider`: credentials from the ECS or EKS container
//! credentials endpoint.
//!
//! Upstream: async-aws/core src/Credentials/ContainerProvider.php

use std::net::IpAddr;

use php2rs_compatibility_tools::value::{PhpArray, Value, string, url};
use php2rs_php_fig_log::{ContextValue, NullLogger};

use super::{
    CredentialProvider, Credentials, exception_context, metadata_credentials, token_file_content,
};
use crate::configuration::{
    Configuration, OPTION_CONTAINER_CREDENTIALS_RELATIVE_URI,
    OPTION_POD_IDENTITY_AUTHORIZATION_TOKEN_FILE, OPTION_POD_IDENTITY_CREDENTIALS_FULL_URI,
};
use crate::exception::Result;
use crate::{SharedHttpClient, SharedLogger};

const ECS_HOST: &str = "169.254.170.2";
const EKS_HOST_IPV4: &str = "169.254.170.23";
const EKS_HOST_IPV6: &str = "fd00:ec2::23";

/// `ContainerProvider`.
pub struct ContainerProvider {
    logger: SharedLogger,
    http_client: Option<SharedHttpClient>,
    timeout: f64,
}

impl ContainerProvider {
    /// `new ContainerProvider($httpClient, $logger, $timeout)`; without a
    /// client, `HttpClient::create()` is made on first use.
    #[must_use]
    pub fn new(
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
        timeout: f64,
    ) -> Self {
        Self {
            logger: logger.unwrap_or_else(|| crate::shared_logger(NullLogger)),
            http_client,
            timeout,
        }
    }

    fn full_uri(configuration: &Configuration) -> Option<String> {
        if let Some(relative) = configuration.value(OPTION_CONTAINER_CREDENTIALS_RELATIVE_URI) {
            return Some(format!("http://{ECS_HOST}{relative}"));
        }
        configuration
            .value(OPTION_POD_IDENTITY_CREDENTIALS_FULL_URI)
            .map(str::to_owned)
    }

    fn is_loop_back_address(host: &str) -> bool {
        match host.parse::<IpAddr>() {
            Ok(IpAddr::V4(ip)) => ip.octets()[0] == 127,
            Ok(IpAddr::V6(ip)) => ip.is_loopback(),
            Err(_) => false,
        }
    }

    fn is_uri_valid(uri: &str) -> bool {
        let Some(parsed) = url::parse_url(uri.as_bytes()) else {
            return false;
        };
        let Some(scheme) = parsed.scheme else {
            return false;
        };
        if scheme != b"https" {
            let host =
                String::from_utf8_lossy(parsed.host.as_deref().unwrap_or_default()).into_owned();
            let host = host.trim_matches(|c| c == '[' || c == ']');
            if host == EKS_HOST_IPV4 || host == EKS_HOST_IPV6 || host == ECS_HOST {
                return true;
            }
            return Self::is_loop_back_address(host);
        }
        true
    }
}

impl CredentialProvider for ContainerProvider {
    fn get_credentials(&self, configuration: &Configuration) -> Result<Option<Credentials>> {
        let full_uri = Self::full_uri(configuration).filter(|uri| string::truthy(uri.as_bytes()));
        let Some(full_uri) = full_uri else {
            return Ok(None);
        };
        if !Self::is_uri_valid(&full_uri) {
            self.logger.warning(
                "Invalid URI \"{uri}\" provided.",
                vec![("uri".to_owned(), ContextValue::from(full_uri.as_str()))],
            );
            return Ok(None);
        }
        let mut token = None;
        if let Some(token_file) = configuration
            .value(OPTION_POD_IDENTITY_AUTHORIZATION_TOKEN_FILE)
            .filter(|file| string::truthy(file.as_bytes()))
        {
            match token_file_content(token_file) {
                Ok(content) => token = Some(content),
                Err(error) => {
                    self.logger.warning(
                        "\"Error reading PodIdentityTokenFile \"{tokenFile}.",
                        vec![
                            ("tokenFile".to_owned(), ContextValue::from(token_file)),
                            ("exception".to_owned(), exception_context(&error)),
                        ],
                    );
                    return Ok(None);
                }
            }
        }
        let mut headers = PhpArray::new();
        if let Some(token) = token.filter(|token| string::truthy(token.as_bytes())) {
            headers.insert("Authorization", token.into());
        }
        let mut options = PhpArray::new();
        options.insert("headers", Value::Array(headers));
        options.insert("timeout", Value::Float(self.timeout));
        let client = match &self.http_client {
            Some(client) => client.clone(),
            None => crate::default_http_client()?,
        };
        metadata_credentials(&*client, &self.logger, "GET", &full_uri, options, false)
    }
}
