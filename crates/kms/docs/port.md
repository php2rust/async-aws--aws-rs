# What `php2rs-async-aws-kms` ports

The source is async-aws/kms 1.12.1, at the commit in `parity/packages.tsv` of the
repository.

- Source files: 67 of 67 ported.
- Upstream tests: 35 ported, 0 `n/a`, 0 pending.

The lists are `parity/classes/async-aws/kms.tsv` (files) and
`parity/async-aws/kms.tsv` (tests) in the repository. The paths in this table
are below `crates/kms/tests/`.

| Contract | Source | Evidence |
|---|---|---|
| Requests of each operation | `Input/`, `ValueObject/`, `Enum/` | `unit/input`, `port/input_test.rs` |
| Results of each operation | `Result/` | `unit/result`, `port/pagination_test.rs` |
| Client, endpoints and error classes | `KmsClient`, `Exception/` | `unit/kms_client_test.rs`, `port/client_test.rs` |
| The operations on a server | `KmsClient` | `integration`, on `nsmithuk/local-kms` |

The endpoints, bodies and messages in `port/` are recordings of the PHP
package. The tests in `integration` run when `ASYNC_AWS_KMS_TEST_ENDPOINT`
names a server. Without it they do nothing.
