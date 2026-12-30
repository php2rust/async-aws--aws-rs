<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-async-aws-ses

A port of [async-aws/ses](https://github.com/async-aws/ses) 1.17.0 to Rust, with the
behaviour of the PHP package: the
client of Amazon SES (API version 2), with all its operations.

```rust
use php2rs_async_aws_core::Error;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_ses::SesClient;
use php2rs_async_aws_ses::input::GetEmailIdentityRequest;

fn main_example() -> Result<(), Error> {
    let configuration = Configuration::from_options([("region", Some("eu-west-1"))]);
    let client = SesClient::new(configuration, None, None, None)?;
    let result = client.get_email_identity(&GetEmailIdentityRequest {
        email_identity: Some("example.com".to_owned()),
        ..GetEmailIdentityRequest::default()
    })?;
    // The request is sent when something reads the result.
    println!("{:?}", result.get_verified_for_sending_status()?);
    Ok(())
}
```

- [What is ported, and how it is checked](docs/port.md)
- [All known differences from PHP](docs/differences.md)

The version is this crate's own version, then the version of async-aws/ses it
ports: `0.1.0+1.17.0`.

MIT; AsyncAws source and tests copyright Jérémy Derussé, Tobias Nyholm and the
AsyncAws contributors. Unofficial, not affiliated with or endorsed by the
AsyncAws project, Amazon Web Services or PHP.
