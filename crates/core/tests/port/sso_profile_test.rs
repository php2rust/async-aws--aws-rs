//! A profile that needs the SSO packages.
//!
//! Upstream: none

use std::{env, fs, process};

use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::{CredentialProvider as _, IniFileProvider};

#[test]
fn an_sso_profile_gives_no_credentials() {
    let file = env::temp_dir().join(format!("php2rs-async-aws-sso-{}", process::id()));
    fs::write(
        &file,
        "[profile session]\nsso_session = work\n[profile legacy]\nsso_start_url = https://a.example.com\n",
    )
    .unwrap();
    let path = file.to_str().unwrap();
    for profile in ["session", "legacy"] {
        let configuration = Configuration::from_options([
            ("sharedConfigFile", Some(path)),
            ("sharedCredentialsFile", Some("/does/not/exist")),
            ("profile", Some(profile)),
        ]);
        let provider = IniFileProvider::new(None, None, None);
        let credentials = provider.get_credentials(&configuration).unwrap();
        assert_eq!(credentials, None);
    }
    fs::remove_file(&file).unwrap();
}
