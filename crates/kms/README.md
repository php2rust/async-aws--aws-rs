<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-async-aws-kms

A port of [async-aws/kms](https://github.com/async-aws/kms) 1.12.1 to Rust, with the
behaviour of the PHP package: the client of AWS Key Management Service (KMS),
with all its operations.

```rust
use php2rs_async_aws_core::Error;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_kms::KmsClient;
use php2rs_async_aws_kms::input::EncryptRequest;

fn main_example() -> Result<(), Error> {
    let configuration = Configuration::from_options([("region", Some("eu-west-1"))]);
    let client = KmsClient::new(configuration, None, None, None)?;
    let result = client.encrypt(&EncryptRequest {
        key_id: Some("alias/orders".to_owned()),
        plaintext: Some(b"order 1".to_vec()),
        ..EncryptRequest::default()
    })?;
    // The request is sent when something reads the result.
    println!("{:?}", result.get_ciphertext_blob()?);
    Ok(())
}
```

- [What is ported, and how it is checked](docs/port.md)
- [All known differences from PHP](docs/differences.md)

The version is this crate's own version, then the version of async-aws/kms it
ports: `0.1.0+1.12.1`.

MIT; AsyncAws source and tests copyright Jérémy Derussé, Tobias Nyholm and the
AsyncAws contributors. Unofficial, not affiliated with or endorsed by the
AsyncAws project, Amazon Web Services or PHP.
