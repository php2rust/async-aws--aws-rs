<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# async-aws--aws-rs

## Purpose

The main purpose of php2rust is to support the migration of applications
built on PHP's Symfony framework to Rust. The long-term goal is to replace
all non-Rust code in those applications while preserving application behavior.

Dependencies are ported as separate projects to keep the code modular,
reduce complexity, and make each component easier to develop and maintain.

**These ports are migration components, not drop-in replacements for PHP
packages.** They provide building blocks for converting applications to Rust;
they are not intended to be installed in an existing PHP application as
package substitutes. Supported behavior is limited to each project's
documented scope.

An unofficial Rust port of eight [AsyncAws](https://github.com/async-aws/aws)
packages: the core and the clients of Amazon SQS, SES, SNS, DynamoDB, AWS Key
Management Service (KMS) and AWS single sign-on (SSO), with all their operations. Symfony's Amazon
bridges and Monolog use them.

## Crates

| Crate | Ports | Status | Differences |
|---|---|---|---|
| [`php2rs-async-aws-core`](crates/core) | [async-aws/core](https://github.com/async-aws/core) 1.30.0 | all 91 source files; 81 tests ported, 3 `n/a` | [16](crates/core/docs/differences.md) |
| [`php2rs-async-aws-sqs`](crates/sqs) | [async-aws/sqs](https://github.com/async-aws/sqs) 2.9.0 | all 75 source files; 63 tests ported, 5 `n/a` | [5](crates/sqs/docs/differences.md) |
| [`php2rs-async-aws-ses`](crates/ses) | [async-aws/ses](https://github.com/async-aws/ses) 1.17.0 | all 57 source files; 20 tests ported, 6 `n/a` | [4](crates/ses/docs/differences.md) |
| [`php2rs-async-aws-sns`](crates/sns) | [async-aws/sns](https://github.com/async-aws/sns) 1.12.1 | all 54 source files; 35 tests ported, 2 `n/a` | [4](crates/sns/docs/differences.md) |
| [`php2rs-async-aws-dynamo-db`](crates/dynamo-db) | [async-aws/dynamo-db](https://github.com/async-aws/dynamo-db) 3.12.0 | all 143 source files; 72 tests ported, 0 `n/a` | [5](crates/dynamo-db/docs/differences.md) |
| [`php2rs-async-aws-kms`](crates/kms) | [async-aws/kms](https://github.com/async-aws/kms) 1.12.1 | all 67 source files; 35 tests ported, 0 `n/a` | [4](crates/kms/docs/differences.md) |
| [`php2rs-async-aws-sso`](crates/sso) | [async-aws/sso](https://github.com/async-aws/sso) 1.7.0 | all 14 source files; 9 tests ported, 3 `n/a` | [3](crates/sso/docs/differences.md) |
| [`php2rs-async-aws-sso-oidc`](crates/sso-oidc) | [async-aws/sso-oidc](https://github.com/async-aws/sso-oidc) 1.4.0 | all 22 source files; 9 tests ported, 3 `n/a` | [2](crates/sso-oidc/docs/differences.md) |

`old-names/` has the crates `async-aws-core`, `async-aws-sqs`, `async-aws-ses`, `async-aws-sns` and `async-aws-dynamo-db`. They only forward to the new names. No crate is published.

The upstream revisions are in
`parity/packages.tsv`; `parity/classes/` lists every upstream file.

## Contract notes

- Inputs and value objects are structs with public `Option` fields (required value-object fields are plain fields); build them with `..Default::default()`.
- A result is lazy, as upstream: `info()`, `resolve()` and the getters send the request when it has not been sent. Upstream's destructor that throws for an unresolved failed result is `destruct()`.
- A result with pages gives iterators that fetch the next pages: `get_x(current_page_only)` and `get_iterator()`.
- PHP passes clients by handle: `SqsClient`, `SesClient`, `SnsClient`, `DynamoDbClient`, `KmsClient`, `SsoClient` and `SsoOidcClient` are cheap clones of one shared client.

## Checks

There is no hosted CI. Run every gate locally, from any directory:

```sh
python scripts/port_check.py
```

It runs `cargo +nightly fmt --check` (rustfmt.toml has nightly-only options),
clippy with `-D warnings`, `cargo test --workspace --all-features`, the
script tests and the sources, parity and classes checks. It reuses
`dev_check.py full`. Every check runs even after a failure; the failures
are listed at the end. The configuration tests read `AWS_*` environment
variables, so run the checks without AWS credentials in the environment.

Some tests need a server for SQS, SNS, STS and DynamoDB. Start one, and give
its address; without the address these tests do nothing:

```sh
docker run -d -p 4566:4566 -e SERVICES=sqs,sns,sts,dynamodb localstack/localstack:3.0.0
export ASYNC_AWS_TEST_ENDPOINT=http://localhost:4566
```

The KMS tests use the server that upstream uses:

```sh
docker run -d -p 4579:8080 nsmithuk/local-kms
export ASYNC_AWS_KMS_TEST_ENDPOINT=http://localhost:4579
```

## License

MIT, as upstream: see `LICENSE` and `LICENSE-UPSTREAM`.

Not affiliated with or endorsed by the AsyncAws project or Amazon Web Services.
