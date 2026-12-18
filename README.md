# async-aws--aws-rs

<a href="https://www.php2rust.io/"><img src="php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://www.php2rust.io/) · [All projects](https://github.com/php2rust)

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

An unofficial Rust port of the [AsyncAws](https://github.com/async-aws/aws) packages that Symfony's Amazon bridges use: async-aws/core 1.30.0 (configuration, credential providers, Signature V4, the HTTP layer, results, waiters, the STS client and the test helpers) and the operations of async-aws/sqs 2.9.0 (Amazon SQS Messenger transport), async-aws/ses 1.17.0 (`SendEmail`, Amazon mailer) and async-aws/sns 1.12.1 (`Publish`, Amazon SNS notifier) and async-aws/dynamo-db 3.12.0 (`PutItem`, `DeleteItem`, `GetItem`, `CreateTable`, `DescribeTable` and the `tableExists` waiter, DynamoDB lock store). Each Composer package is one crate (`crates/core`, `crates/sqs`, `crates/ses`, `crates/sns`, `crates/dynamo-db`). The upstream revisions are pinned in `parity/packages.tsv`; `parity/classes/` lists every upstream file and whether it is ported.

## Status

| Package | Tests | Ported | n/a | Pending |
|---|---:|---:|---:|---:|
| async-aws/core | 84 | 52 | 2 | 30 |
| async-aws/sqs | 68 | 21 | 0 | 47 |
| async-aws/ses | 26 | 6 | 0 | 20 |
| async-aws/sns | 37 | 3 | 0 | 34 |
| async-aws/dynamo-db | 72 | 16 | 0 | 56 |
| **Total** | 287 | 98 | 2 | 187 |

Only the parts the Symfony bridges use are ported. The pending tests are the operations the bridges do not call, the integration tests (they need a LocalStack server), endpoint discovery and the stream types other than `StringStream`. DynamoDB's `TableDescription` keeps the table fields only (no index, replica, restore, encryption, archival, warm throughput or vector index descriptions), and `CreateTableInput` has no `VectorIndexes`. The 2 n/a tests check that `ResultMockFactory` rejects an unknown class or parameter, which the Rust types make a compile-time error.

## Contract notes

- Inputs and value objects are structs with public `Option` fields (required value-object fields are plain fields); build them with `..Default::default()`.
- A result is lazy, as upstream: `info()`, `resolve()` and the getters send the request when it has not been sent. Upstream's destructor that throws for an unresolved failed result is `destruct()`.
- PHP passes clients by handle: `SqsClient`, `SesClient`, `SnsClient` and `DynamoDbClient` are cheap clones of one shared client.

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

## License

MIT, as upstream: see `LICENSE` and `LICENSE-UPSTREAM`.
