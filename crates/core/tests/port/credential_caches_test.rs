//! `PsrCacheProvider` and `SymfonyCacheProvider`.
//!
//! Upstream: none

use std::collections::HashMap;
use std::result;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use php2rs_async_aws_core::Shared;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::{
    CredentialProvider, Credentials, PsrCacheProvider, SymfonyCacheProvider,
};
use php2rs_async_aws_core::exception::{Error, Result};
use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_php_fig_cache::{CacheItemInterface, CacheItemPoolInterface, Throwable, Ttl};
use rstest::rstest;
use symfony_cache_contracts::{CacheInterface, Callback};

#[derive(Clone)]
struct Item {
    key: Vec<u8>,
    value: Value,
    hit: bool,
    expires_at: Option<i64>,
}

fn now() -> i64 {
    DateTimeImmutable::now().get_timestamp()
}

impl CacheItemInterface for Item {
    fn get_key(&self) -> &[u8] {
        &self.key
    }

    fn get(&self) -> Value {
        self.value.clone()
    }

    fn is_hit(&self) -> bool {
        self.hit
    }

    fn set(&mut self, value: Value) -> &mut Self {
        self.value = value;
        self
    }

    fn expires_at(&mut self, expiration: Option<&DateTimeImmutable>) -> &mut Self {
        self.expires_at = expiration.map(DateTimeImmutable::get_timestamp);
        self
    }

    fn expires_after(&mut self, time: Option<Ttl>) -> &mut Self {
        self.expires_at = match time {
            Some(Ttl::Seconds(seconds)) => Some(now() + seconds),
            _ => None,
        };
        self
    }
}

/// A pool in memory, or one that always fails.
#[derive(Clone, Default)]
struct Pool {
    items: Shared<Mutex<HashMap<Vec<u8>, Item>>>,
    broken: bool,
}

impl CacheItemPoolInterface for Pool {
    type Item = Item;

    fn get_item(&self, key: &[u8]) -> result::Result<Item, Throwable> {
        if self.broken {
            return Err(Shared::new(Error::runtime("The pool is broken.")));
        }
        let known = self.items.lock().unwrap().get(key).cloned();
        let known = known.filter(|item| item.expires_at.is_none_or(|time| time > now()));
        Ok(known.unwrap_or_else(|| Item {
            key: key.to_vec(),
            value: Value::Null,
            hit: false,
            expires_at: None,
        }))
    }

    fn get_items(&self, keys: &[&[u8]]) -> result::Result<Vec<Item>, Throwable> {
        keys.iter().map(|key| self.get_item(key)).collect()
    }

    fn has_item(&self, key: &[u8]) -> result::Result<bool, Throwable> {
        Ok(self.get_item(key)?.hit)
    }

    fn clear(&self) -> bool {
        self.items.lock().unwrap().clear();
        true
    }

    fn delete_item(&self, key: &[u8]) -> result::Result<bool, Throwable> {
        self.items.lock().unwrap().remove(key);
        Ok(true)
    }

    fn delete_items(&self, keys: &[&[u8]]) -> result::Result<bool, Throwable> {
        keys.iter().try_fold(true, |_, key| self.delete_item(key))
    }

    fn save(&self, item: &Item) -> bool {
        let mut item = item.clone();
        item.hit = true;
        self.items.lock().unwrap().insert(item.key.clone(), item);
        true
    }

    fn save_deferred(&self, item: &Item) -> bool {
        self.save(item)
    }

    fn commit(&self) -> bool {
        true
    }
}

impl CacheInterface for Pool {
    type Item = Item;

    fn get(
        &self,
        key: &[u8],
        callback: &mut Callback<'_, Item>,
        _beta: Option<f64>,
        _metadata: &mut PhpArray,
    ) -> result::Result<Value, Throwable> {
        let mut item = self.get_item(key)?;
        if !item.hit {
            let mut save = true;
            let value = callback(&mut item, &mut save)?;
            item.set(value);
            self.save(&item);
        }
        Ok(item.get())
    }

    fn delete(&self, key: &[u8]) -> result::Result<bool, Throwable> {
        self.delete_item(key)
    }
}

/// Counts its calls.
struct Provider {
    calls: Shared<AtomicUsize>,
    answer: Result<Option<Credentials>>,
}

impl CredentialProvider for Provider {
    fn get_credentials(&self, _configuration: &Configuration) -> Result<Option<Credentials>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.answer.clone()
    }
}

/// Asks a cached provider twice: the answers, and the calls of the
/// provider behind the cache.
fn ask_twice(
    symfony: bool,
    pool: Pool,
    answer: Result<Option<Credentials>>,
) -> (Vec<Result<Option<Credentials>>>, usize) {
    let calls = Shared::new(AtomicUsize::new(0));
    let provider = Provider {
        calls: calls.clone(),
        answer,
    };
    let cached: Box<dyn CredentialProvider> = if symfony {
        Box::new(SymfonyCacheProvider::new(provider, pool, None))
    } else {
        Box::new(PsrCacheProvider::new(provider, pool, None))
    };
    let configuration = Configuration::create(&PhpArray::new()).unwrap();
    let answers = (0..2)
        .map(|_| cached.get_credentials(&configuration))
        .collect();
    (answers, calls.load(Ordering::SeqCst))
}

fn credentials(expires_in: Option<i64>) -> Credentials {
    let expire_date = expires_in.map(|seconds| {
        let now = DateTimeImmutable::now();
        let time = now.get_timestamp() + seconds;
        now.set_timestamp(time)
    });
    Credentials::new("id", "secret", Some("token".to_owned()), expire_date)
}

#[rstest]
fn credentials_stay_in_the_cache_until_they_expire(#[values(false, true)] symfony: bool) {
    let expected = credentials(Some(600));
    let answer = Ok(Some(expected.clone()));
    let (answers, calls) = ask_twice(symfony, Pool::default(), answer);
    assert_eq!(calls, 1);
    for answer in answers {
        let answer = answer.unwrap().unwrap();
        assert_eq!(answer.get_access_key_id(), "id");
        assert_eq!(answer.get_secret_key(), "secret");
        assert_eq!(answer.get_session_token(), Some("token"));
        assert_eq!(
            answer.get_expire_date().unwrap().get_timestamp(),
            expected.get_expire_date().unwrap().get_timestamp()
        );
    }
}

#[rstest]
fn credentials_without_a_date_do_not_stay(#[values(false, true)] symfony: bool) {
    for answer in [None, Some(credentials(None))] {
        let (answers, calls) = ask_twice(symfony, Pool::default(), Ok(answer.clone()));
        assert_eq!(calls, 2);
        for given in answers {
            assert_eq!(given.unwrap(), answer);
        }
    }
}

#[rstest]
fn a_broken_cache_is_not_used(#[values(false, true)] symfony: bool) {
    let pool = Pool {
        broken: true,
        ..Pool::default()
    };
    let (answers, calls) = ask_twice(symfony, pool, Ok(Some(credentials(Some(600)))));
    assert_eq!(calls, 2);
    assert!(answers.iter().all(Result::is_ok));
}

#[rstest]
fn an_error_of_the_provider_is_not_an_error_of_the_cache(#[values(false, true)] symfony: bool) {
    let answer = Err(Error::runtime("No credentials."));
    let (answers, calls) = ask_twice(symfony, Pool::default(), answer);
    assert_eq!(calls, 2);
    for answer in answers {
        assert_eq!(answer.unwrap_err().get_message(), "No credentials.");
    }
}
