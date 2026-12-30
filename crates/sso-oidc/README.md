<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-async-aws-sso-oidc

A port of [async-aws/sso-oidc](https://github.com/async-aws/sso-oidc) 1.4.0 to Rust, with the
behaviour of the PHP package: the OIDC client of IAM Identity Center, which registers devices and creates tokens,
with all its operations.

```rust
use php2rs_async_aws_core::Error;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::NullProvider;
use php2rs_async_aws_sso_oidc::SsoOidcClient;
use php2rs_async_aws_sso_oidc::input::RegisterClientRequest;

fn main_example() -> Result<(), Error> {
    let configuration = Configuration::from_options([("region", Some("eu-west-1"))]);
    let client = SsoOidcClient::new(configuration, Some(Box::new(NullProvider)), None, None)?;
    let result = client.register_client(&RegisterClientRequest {
        client_name: Some("my-tool".to_owned()),
        client_type: Some("public".to_owned()),
        ..RegisterClientRequest::default()
    })?;
    println!("{:?}", result.get_client_id()?);
    Ok(())
}
```

`IniFileProvider` of `php2rs-async-aws-core` uses this client for the profiles
with single sign-on. For this reason the code is in that crate, and this crate
gives it under the name of the PHP package.

- [What is ported, and how it is checked](docs/port.md)
- [All known differences from PHP](docs/differences.md)

The version is this crate's own version, then the version of async-aws/sso-oidc it
ports: `0.1.0+1.4.0`.

MIT; AsyncAws source and tests copyright Jérémy Derussé, Tobias Nyholm and the
AsyncAws contributors. Unofficial, not affiliated with or endorsed by the
AsyncAws project, Amazon Web Services or PHP.
