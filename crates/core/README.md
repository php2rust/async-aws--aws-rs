<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-async-aws-core

A port of [async-aws/core](https://github.com/async-aws/core) 1.30.0 to Rust, with the
behaviour of the PHP package: the base
that every AWS client uses: configuration, credential providers, Signature
Version 4, requests and responses, results and their pages, waiters, streams,
endpoint discovery, the STS client and the test helpers.

```rust
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_core::credentials::Credentials;
use php2rs_async_aws_core::sts::{GetCallerIdentityRequest, StsClient};

let client = StsClient::new(
    Configuration::from_options([("region", Some("eu-west-1"))]),
    Some(Box::new(Credentials::new("key", "secret", None, None))),
    None,
    None,
)?;
// A signed URL for the operation; `client.get_caller_identity()` sends it.
let url = client
    .api()
    .presign(&GetCallerIdentityRequest::default(), None)?;
assert!(url.starts_with("https://sts.eu-west-1.amazonaws.com/?"));
# Ok::<(), php2rs_async_aws_core::Error>(())
```

- [What is ported, and how it is checked](docs/port.md)
- [All known differences from PHP](docs/differences.md)

The version is this crate's own version, then the version of async-aws/core it
ports: `0.1.0+1.30.0`.

MIT; AsyncAws source and tests copyright Jérémy Derussé, Tobias Nyholm and the
AsyncAws contributors. Unofficial, not affiliated with or endorsed by the
AsyncAws project, Amazon Web Services or PHP.
