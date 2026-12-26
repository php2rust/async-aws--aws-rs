# What `php2rs-async-aws-sns` ports

The source is async-aws/sns 1.12.1, at the commit in `parity/packages.tsv` of the
repository.

- Source files: 54 of 54 ported.
- Upstream tests: 35 ported, 2 `n/a`, 0 pending.

Upstream marks the 2 `n/a` tests as incomplete: they need a mobile platform application.

The lists are `parity/classes/async-aws/sns.tsv` (files) and
`parity/async-aws/sns.tsv` (tests) in the repository. The paths in this table
are below `crates/sns/tests/`.

| Contract | Source | Evidence |
|---|---|---|
| Requests of each operation | `Input/`, `ValueObject/`, `Enum/` | `unit/input` |
| Results of each operation | `Result/` | `unit/result` |
| Client, endpoints and error classes | `*Client`, `Exception/` | `unit/sns_client_test.rs` |
| The operations on a server | `*Client` | `integration`, on LocalStack 3.0.0 |

The tests in `integration` that use a server run when
`ASYNC_AWS_TEST_ENDPOINT` names one. Without it they do nothing.
