# What `php2rs-async-aws-ses` ports

The source is async-aws/ses 1.17.0, at the commit in `parity/packages.tsv` of the
repository.

- Source files: 57 of 57 ported.
- Upstream tests: 20 ported, 6 `n/a`, 0 pending.

The 6 `n/a` tests need an SES server. Upstream skips them, because there is no Docker image for SES.

The lists are `parity/classes/async-aws/ses.tsv` (files) and
`parity/async-aws/ses.tsv` (tests) in the repository. The paths in this table
are below `crates/ses/tests/`.

| Contract | Source | Evidence |
|---|---|---|
| Requests of each operation | `Input/`, `ValueObject/`, `Enum/` | `unit/input` |
| Results of each operation | `Result/` | `unit/result` |
| Client, endpoints and error classes | `*Client`, `Exception/` | `unit/ses_client_test.rs` |
