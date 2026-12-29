//! `AwsClientFactory`: makes the service clients with one configuration,
//! HTTP client, credential provider and logger.
//!
//! PHP has a method for each `AsyncAws` package, which throws
//! `MissingDependency` when the package is not there. Here a service crate
//! implements [`ServiceClient`], and the crates that a program has are the
//! clients that it can ask for: `factory.get::<SqsClient>()`.
//!
//! Upstream: async-aws/core src/AwsClientFactory.php

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Mutex;

use php2rs_php_fig_log::NullLogger;

use crate::configuration::Configuration;
use crate::credentials::{CacheProvider, ChainProvider, CredentialProvider};
use crate::exception::{Error, Result};
use crate::sso::SsoClient;
use crate::sso_oidc::SsoOidcClient;
use crate::sts::StsClient;
use crate::{Shared, SharedHttpClient, SharedLogger};

/// A client that [`AwsClientFactory`] can make.
pub trait ServiceClient: Any + Send + Sync + Sized {
    /// `new Client($configuration, $credentialProvider, $httpClient,
    /// $logger)`.
    ///
    /// # Errors
    ///
    /// What the constructor of the client throws.
    fn create(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self>;
}

/// `AwsClientFactory`.
pub struct AwsClientFactory {
    service_cache: Mutex<HashMap<TypeId, Shared<dyn Any + Send + Sync>>>,
    http_client: SharedHttpClient,
    configuration: Configuration,
    credential_provider: Shared<dyn CredentialProvider>,
    logger: SharedLogger,
}

impl AwsClientFactory {
    /// `new AwsClientFactory($configuration, $credentialProvider,
    /// $httpClient, $logger)`: without a client, `HttpClient::create()`;
    /// without a provider, the default chain behind a cache.
    ///
    /// # Errors
    ///
    /// What the constructors of the defaults throw.
    pub fn new(
        configuration: Configuration,
        credential_provider: Option<Box<dyn CredentialProvider>>,
        http_client: Option<SharedHttpClient>,
        logger: Option<SharedLogger>,
    ) -> Result<Self> {
        let http_client = match http_client {
            Some(client) => client,
            None => crate::default_http_client()?,
        };
        let logger = logger.unwrap_or_else(|| crate::shared_logger(NullLogger));
        let credential_provider: Shared<dyn CredentialProvider> =
            if let Some(provider) = credential_provider {
                Shared::from(provider)
            } else {
                let chain = ChainProvider::create_default_chain(
                    Some(http_client.clone()),
                    Some(logger.clone()),
                )?;
                Shared::new(CacheProvider::new(Box::new(chain)))
            };
        Ok(Self {
            service_cache: Mutex::new(HashMap::new()),
            http_client,
            configuration,
            credential_provider,
            logger,
        })
    }

    /// The client of a service, such as `sqs()` in PHP. Each call gives
    /// the same client.
    ///
    /// # Errors
    ///
    /// What the constructor of the client throws.
    pub fn get<C: ServiceClient>(&self) -> Result<Shared<C>> {
        let mut cache = self
            .service_cache
            .lock()
            .map_err(|_| Error::logic("The factory is in use by a thread that panicked."))?;
        if let Some(client) = cache.get(&TypeId::of::<C>())
            && let Ok(client) = client.clone().downcast::<C>()
        {
            return Ok(client);
        }
        let client = Shared::new(C::create(
            self.configuration.clone(),
            Some(Box::new(self.credential_provider.clone())),
            Some(self.http_client.clone()),
            Some(self.logger.clone()),
        )?);
        cache.insert(TypeId::of::<C>(), client.clone());
        drop(cache);
        Ok(client)
    }

    /// `sts()`.
    ///
    /// # Errors
    ///
    /// What the constructor of the client throws.
    pub fn sts(&self) -> Result<Shared<StsClient>> {
        self.get()
    }

    /// `sso()`.
    ///
    /// # Errors
    ///
    /// What the constructor of the client throws.
    pub fn sso(&self) -> Result<Shared<SsoClient>> {
        self.get()
    }

    /// `ssoOidc()`.
    ///
    /// # Errors
    ///
    /// What the constructor of the client throws.
    pub fn sso_oidc(&self) -> Result<Shared<SsoOidcClient>> {
        self.get()
    }
}
