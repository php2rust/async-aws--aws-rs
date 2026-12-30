<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-async-aws-sqs

A port of [async-aws/sqs](https://github.com/async-aws/sqs) 2.9.0 to Rust, with the
behaviour of the PHP package: the
client of Amazon SQS, with all its operations.

```rust
use php2rs_async_aws_core::Error;
use php2rs_async_aws_core::configuration::Configuration;
use php2rs_async_aws_sqs::SqsClient;
use php2rs_async_aws_sqs::input::SendMessageRequest;

fn main_example() -> Result<(), Error> {
    let configuration = Configuration::from_options([("region", Some("eu-west-1"))]);
    let client = SqsClient::new(configuration, None, None, None)?;
    let result = client.send_message(&SendMessageRequest {
        queue_url: Some("https://sqs.eu-west-1.amazonaws.com/1/orders".to_owned()),
        message_body: Some("order 1".to_owned()),
        ..SendMessageRequest::default()
    })?;
    // The request is sent when something reads the result.
    println!("{:?}", result.get_message_id()?);
    Ok(())
}
```

- [What is ported, and how it is checked](docs/port.md)
- [All known differences from PHP](docs/differences.md)

The version is this crate's own version, then the version of async-aws/sqs it
ports: `0.1.0+2.9.0`.

MIT; AsyncAws source and tests copyright Jérémy Derussé, Tobias Nyholm and the
AsyncAws contributors. Unofficial, not affiliated with or endorsed by the
AsyncAws project, Amazon Web Services or PHP.
