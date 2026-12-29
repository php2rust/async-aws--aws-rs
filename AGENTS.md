# Instructions for agents

This repository is the Rust port of the AsyncAws packages (https://github.com/async-aws/aws) that symfony-rs (php2rust/symfony--symfony-rs) uses: async-aws/core, async-aws/sqs, async-aws/ses, async-aws/sns, async-aws/dynamo-db and async-aws/kms, and of async-aws/sso and async-aws/sso-oidc, which async-aws/core uses, pinned in `parity/packages.tsv`. The Symfony bridges amazon-sqs-messenger, amazon-mailer, amazon-sns-notifier, amazon-dynamo-db-lock and aws-key-management use them. Each Composer package is one crate (crates/core, crates/sqs, crates/ses, crates/sns, crates/dynamo-db, crates/kms, crates/sso, crates/sso-oidc; the code of the last two is in crates/core, whose credentials use it): match upstream's package boundaries, and organise the code inside each crate the Rust way; every module names the upstream files it ports in its `//! Upstream:` line. All operations are ported. Each crate has `docs/port.md` (what is ported) and `docs/differences.md` (all known differences from PHP): update them with the code. The crate names are `php2rs-async-aws-…`; `old-names/` only forwards.

Keep upstream MIT license and copyright notices, avoid unsafe code and publish = false until the owner decides to publish. Run `python scripts/port_check.py` before a merge: `cargo +nightly fmt --check`, clippy `-D warnings`, `cargo test --workspace --all-features`, the script tests and the sources, parity and classes checks (it reuses `dev_check.py full`), and run the Unix-only checks in a fresh Linux container when applicable.

## Binary files

Never add or commit binary files. No exceptions.

This rule covers all tracked files, including executables, libraries, build
output, archives, databases, raster images, fonts, media, and test fixtures.
Use text SVG source for icons. Generate binary test data from source during
tests and keep the generated files ignored. Do not use Git LFS or encode a
binary file merely to bypass this rule.

The rule applies to repository contents. Local builds and tests may create
ignored binary output; never stage or commit that output.

