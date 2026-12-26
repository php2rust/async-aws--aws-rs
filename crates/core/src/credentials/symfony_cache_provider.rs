//! Upstream: async-aws/core src/Credentials/SymfonyCacheProvider.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_php_fig_cache::{CacheItemInterface as _, Throwable, Ttl};
use symfony_cache_contracts::CacheInterface;

use super::psr_cache_provider::log_cache_error;
use super::{CredentialProvider, Credentials, from_cache_value, shared_cache_key, to_cache_value};
use crate::configuration::Configuration;
use crate::exception::Result;
use crate::{Shared, SharedLogger};

/// `SymfonyCacheProvider`: keeps the credentials of a provider in a
/// Symfony cache, until they expire. Symfony's caches protect against many
/// simultaneous requests for new credentials.
pub struct SymfonyCacheProvider<P, C> {
    decorated: P,
    cache: C,
    logger: Option<SharedLogger>,
}

impl<P, C> SymfonyCacheProvider<P, C>
where
    P: CredentialProvider,
    C: CacheInterface,
{
    /// `new SymfonyCacheProvider($decorated, $cache, $logger)`.
    pub const fn new(decorated: P, cache: C, logger: Option<SharedLogger>) -> Self {
        Self {
            decorated,
            cache,
            logger,
        }
    }
}

impl<P, C> CredentialProvider for SymfonyCacheProvider<P, C>
where
    P: CredentialProvider,
    C: CacheInterface,
{
    fn get_credentials(&self, configuration: &Configuration) -> Result<Option<Credentials>> {
        // What the provider throws goes through the cache in PHP. Here it
        // stays beside the cache, which gets a copy of the message.
        let mut thrown = None;
        let value = self.cache.get(
            &shared_cache_key::<P>(configuration),
            &mut |item, _save| {
                let credentials = match self.decorated.get_credentials(configuration) {
                    Ok(credentials) => credentials,
                    Err(error) => {
                        let copy: Throwable = Shared::new(error.clone());
                        thrown = Some(error);
                        return Err(copy);
                    }
                };
                match credentials.as_ref().and_then(Credentials::get_expire_date) {
                    Some(expire_date) => item.expires_at(Some(expire_date)),
                    None => item.expires_after(Some(Ttl::from(0))),
                };
                Ok(to_cache_value(credentials.as_ref()))
            },
            None,
            &mut PhpArray::new(),
        );
        if let Some(error) = thrown {
            return Err(error);
        }
        match value {
            Ok(value) => Ok(from_cache_value(&value)),
            Err(error) => {
                log_cache_error(self.logger.as_ref(), &error);
                self.decorated.get_credentials(configuration)
            }
        }
    }
}
