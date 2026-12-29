# What `php2rs-async-aws-sso-oidc` ports

The source is async-aws/sso-oidc 1.4.0, at the commit in `parity/packages.tsv` of the
repository. The code is in `crates/core/src/sso_oidc`.

- Source files: 22 of 22 ported.
- Upstream tests: 9 ported, 3 `n/a`, 0 pending.

The lists are `parity/classes/async-aws/sso-oidc.tsv` (files) and
`parity/async-aws/sso-oidc.tsv` (tests) in the repository. The paths in this table
are below `crates/sso-oidc/tests/`.

| Contract | Source | Evidence |
|---|---|---|
| Requests of each operation | `Input/` | `unit/input` |
| Results of each operation | `Result/` | `unit/result`, `port/client_test.rs` |
| Client, endpoints and error classes | `SsoOidcClient`, `Exception/` | `unit/sso_oidc_client_test.rs`, `port/client_test.rs` |

The upstream tests on a server are always skipped: there is no server for them.
The endpoints, messages and errors in `port/` are recordings of the PHP package
(`oracle/recorders/sso_clients.php`).
