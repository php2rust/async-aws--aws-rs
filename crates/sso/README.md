<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-async-aws-sso

A port of [async-aws/sso](https://github.com/async-aws/sso) 1.7.0 to Rust, with the
behaviour of the PHP package: the client of the AWS access portal (IAM Identity Center),
with all its operations.

```rust
use php2rs_async_aws_core::Error;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_sso::SsoClient;
use php2rs_async_aws_sso::input::ListAccountsRequest;

fn main_example() -> Result<(), Error> {
    let configuration = Configuration::from_options([("region", Some("eu-west-1"))]);
    let client = SsoClient::new(configuration, Some(Box::new(NullProvider)), None, None)?;
    let result = client.list_accounts(&ListAccountsRequest {
        access_token: Some("the token of the user".to_owned()),
        ..ListAccountsRequest::default()
    })?;
    for account in result.get_account_list(false) {
        println!("{:?}", account?.get_account_name());
    }
    Ok(())
}
```

`IniFileProvider` of `php2rs-async-aws-core` uses this client for the profiles
with single sign-on. For this reason the code is in that crate, and this crate
gives it under the name of the PHP package.

- [What is ported, and how it is checked](docs/port.md)
- [All known differences from PHP](docs/differences.md)

The version is this crate's own version, then the version of async-aws/sso it
ports: `0.1.0+1.7.0`.

MIT; AsyncAws source and tests copyright Jérémy Derussé, Tobias Nyholm and the
AsyncAws contributors. Unofficial, not affiliated with or endorsed by the
AsyncAws project, Amazon Web Services or PHP.
