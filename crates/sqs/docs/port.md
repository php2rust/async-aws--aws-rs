# What `php2rs-async-aws-sqs` ports

The source is async-aws/sqs 2.9.0, at the commit in `parity/packages.tsv` of the
repository.

- Source files: 75 of 75 ported.
- Upstream tests: 63 ported, 5 `n/a`, 0 pending.

Upstream skips all the tests with a server, because its server does not read JSON requests. The port runs 14 of them on LocalStack. The 5 `n/a` tests have only placeholder values that no server gives.

The lists are `parity/classes/async-aws/sqs.tsv` (files) and
`parity/async-aws/sqs.tsv` (tests) in the repository. The paths in this table
are below `crates/sqs/tests/`.

| Contract | Source | Evidence |
|---|---|---|
| Requests of each operation | `Input/`, `ValueObject/`, `Enum/` | `unit/input` |
| Results of each operation | `Result/` | `unit/result` |
| Client, endpoints and error classes | `*Client`, `Exception/` | `unit/sqs_client_test.rs` |
| The operations on a server | `*Client` | `integration`, on LocalStack 3.0.0 |

The tests in `integration` that use a server run when
`ASYNC_AWS_TEST_ENDPOINT` names one. Without it they do nothing.
