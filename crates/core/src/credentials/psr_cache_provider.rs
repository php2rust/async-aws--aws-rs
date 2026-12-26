//! Upstream: async-aws/core src/Credentials/PsrCacheProvider.php

use php2rs_php_fig_cache::{CacheItemInterface as _, CacheItemPoolInterface, Throwable};
use php2rs_php_fig_log::ContextValue;

use super::{CredentialProvider, Credentials, from_cache_value, shared_cache_key, to_cache_value};
use crate::SharedLogger;
use crate::configuration::Configuration;
use crate::exception::Result;

/// `PsrCacheProvider`: keeps the credentials of a provider in a PSR-6
/// pool, until they expire. Credentials without an expiration date are
/// not kept.
pub struct PsrCacheProvider<P, C> {
    decorated: P,
    cache: C,
    logger: Option<SharedLogger>,
}

impl<P, C> PsrCacheProvider<P, C>
where
    P: CredentialProvider,
    C: CacheItemPoolInterface,
{
    /// `new PsrCacheProvider($decorated, $cache, $logger)`.
    pub const fn new(decorated: P, cache: C, logger: Option<SharedLogger>) -> Self {
        Self {
            decorated,
            cache,
            logger,
        }
    }
}

/// The message of a cache error, for the log.
pub(super) fn log_cache_error(logger: Option<&SharedLogger>, error: &Throwable) {
    if let Some(logger) = logger {
        let context = vec![(
            "exception".to_owned(),
            ContextValue::from(error.to_string()),
        )];
        logger.error("Failed to get AWS credentials from cache.", context);
    }
}

impl<P, C> CredentialProvider for PsrCacheProvider<P, C>
where
    P: CredentialProvider,
    C: CacheItemPoolInterface,
{
    fn get_credentials(&self, configuration: &Configuration) -> Result<Option<Credentials>> {
        let mut item = match self.cache.get_item(&shared_cache_key::<P>(configuration)) {
            Ok(item) => item,
            Err(error) => {
                log_cache_error(self.logger.as_ref(), &error);
                return self.decorated.get_credentials(configuration);
            }
        };
        if item.is_hit()
            && let Some(credentials) = from_cache_value(&item.get())
        {
            return Ok(Some(credentials));
        }
        let credentials = self.decorated.get_credentials(configuration)?;
        item.set(to_cache_value(credentials.as_ref()));
        if let Some(expire_date) = credentials.as_ref().and_then(Credentials::get_expire_date) {
            item.expires_at(Some(expire_date));
            self.cache.save(&item);
        }
        Ok(credentials)
    }
}
