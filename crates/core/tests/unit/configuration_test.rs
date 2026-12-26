//! Upstream: async-aws/core tests/Unit/ConfigurationTest.php

use std::{env, fs, process};

use php2rs_async_aws_core::configuration::{Configuration, DEFAULT_REGION};
use php2rs_async_aws_core::env_var;
use php2rs_compatibility_tools::value::Value;
use rstest::rstest;

use crate::support::{assoc, s, server_lock};

#[rstest]
#[case::simple_config(&[("endpoint", s("foo"))], &[], &[("endpoint", Some("foo"))])]
#[case::empty_config(&[("endpoint", s(""))], &[], &[("endpoint", Some(""))])]
#[case::default(&[], &[], &[("endpoint", Some("https://%service%.%region%.amazonaws.com"))])]
#[case::default_when_null(&[("endpoint", Value::Null)], &[], &[("endpoint", Some("https://%service%.%region%.amazonaws.com"))])]
#[case::default_when_env_missing(&[], &[], &[("profile", Some("default"))])]
#[case::fallback_env(&[], &[("AWS_PROFILE", "foo")], &[("profile", Some("foo"))])]
#[case::fallback_endpoint_env(&[], &[("AWS_ENDPOINT_URL", "http://localhost:4566")], &[("endpoint", Some("http://localhost:4566"))])]
#[case::config_priority_on_env(&[("profile", s("bar"))], &[("AWS_PROFILE", "foo")], &[("profile", Some("bar"))])]
#[case::config_with_env_group(&[("accessKeyId", s("key"))], &[], &[("accessKeyId", Some("key")), ("sessionToken", None)])]
#[case::config_with_env_group_2(&[("accessKeySecret", s("secret"))], &[], &[("accessKeySecret", Some("secret")), ("accessKeyId", None), ("sessionToken", None)])]
#[case::mix_config_and_env(&[("accessKeyId", s("key"))], &[("AWS_SESSION_TOKEN", "token")], &[("accessKeyId", Some("key")), ("sessionToken", None)])]
#[case::null_config_with_env_group(&[("accessKeyId", Value::Null)], &[("AWS_SESSION_TOKEN", "token")], &[("accessKeyId", None), ("sessionToken", Some("token"))])]
#[case::boolean_value(&[("pathStyleEndpoint", Value::Bool(true))], &[], &[("pathStyleEndpoint", Some("1"))])]
fn testCreate(
    #[case] config: &[(&str, Value)],
    #[case] env: &[(&str, &str)],
    #[case] expected: &[(&str, Option<&str>)],
) {
    let _server = server_lock();
    for (key, value) in env {
        env_var::set_server(key, value);
    }
    let config = Configuration::create(&assoc(config.iter().cloned()));
    for (key, _) in env {
        env_var::unset_server(key);
    }
    let config = config.unwrap();
    for (key, value) in expected {
        assert_eq!(*value, config.get(key).unwrap(), "{key}");
    }
}

#[test]
fn testIsDefault() {
    let config = Configuration::create(&assoc([("region", s("eu-west-3"))])).unwrap();
    assert!(config.is_default("endpoint").unwrap());
    assert!(!config.is_default("region").unwrap());
}

/// Make sure passing "null" is the same as no passing anything.
#[test]
fn testIsDefaultWhenPassingNull() {
    let config = Configuration::create(&assoc([
        ("region", Value::Null),
        ("accessKeyId", Value::Null),
        ("accessKeySecret", Value::Null),
    ]))
    .unwrap();
    assert!(!config.has("accessKeyId").unwrap());
    assert!(!config.has("accessKeySecret").unwrap());
    assert!(config.is_default("region").unwrap());
    assert!(config.is_default("accessKeyId").unwrap());
    assert!(config.is_default("accessKeySecret").unwrap());
    assert_eq!(Some(DEFAULT_REGION), config.get("region").unwrap());
    assert_eq!(None, config.get("accessKeyId").unwrap());
    assert_eq!(None, config.get("accessKeySecret").unwrap());
}

#[test]
fn testRegionFromIniFiles() {
    let file = env::temp_dir().join(format!("async-aws-config-{}.ini", process::id()));
    fs::write(
        &file,
        "[profile Other]\nregion=eu-north-1\n[profile MyCompany]\nregion=eu-central-1\n",
    )
    .unwrap();
    let config = Configuration::create(&assoc([
        ("profile", s("MyCompany")),
        ("sharedConfigFile", s(&file.to_string_lossy())),
    ]))
    .unwrap();
    let _removed = fs::remove_file(&file);
    assert!(!config.is_default("region").unwrap());
    assert_eq!(Some("eu-central-1"), config.get("region").unwrap());
}
