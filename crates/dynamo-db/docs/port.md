# What `php2rs-async-aws-dynamo-db` ports

The source is async-aws/dynamo-db 3.12.0, at the commit in `parity/packages.tsv` of the
repository.

- Source files: 143 of 143 ported.
- Upstream tests: 72 ported, 0 `n/a`, 0 pending.

No test is `n/a`.

The lists are `parity/classes/async-aws/dynamo-db.tsv` (files) and
`parity/async-aws/dynamo-db.tsv` (tests) in the repository. The paths in this table
are below `crates/dynamo-db/tests/`.

| Contract | Source | Evidence |
|---|---|---|
| Requests of each operation | `Input/`, `ValueObject/`, `Enum/` | `unit/input` |
| Results of each operation | `Result/` | `unit/result` |
| Client, endpoints and error classes | `*Client`, `Exception/` | `unit/dynamo_db_client_test.rs` |
| The operations on a server | `*Client` | `integration`, on LocalStack 3.0.0 |

The tests in `integration` that use a server run when
`ASYNC_AWS_TEST_ENDPOINT` names one. Without it they do nothing.
