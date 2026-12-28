# Contributing to Sable

> **English** | [Türkçe](CONTRIBUTING.tr.md)

Thanks for taking a look at Sable. This project is small and security-sensitive, so
small, careful changes are more useful than large rewrites.

## Before you start

- Read [SECURITY.en.md](SECURITY.en.md) and [docs/THREAT_MODEL.en.md](docs/THREAT_MODEL.en.md).
- Do not open a public issue for a security problem. Use the private channel described
  in SECURITY.en.md.
- Check existing issues before opening a new one.
- v1/v2 containers and the current JSON field sets are compatibility targets. Changing
  them needs a new format version and a design note, not a drive-by PR; while the
  project is Beta / Experimental, compatibility is not guaranteed.

## Development setup

Requires Rust 1.91 or newer.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
cargo test --doc --locked
python3 scripts/check_docs.py
```

On Windows GNU toolchains use `scripts/build.ps1`; see README for details.

Please run the tests that touch your change. New behaviour needs a test in `tests/`
and, for user-facing commands, a check in `scripts/test_me.py` where practical.

## Pull requests

- Keep a PR focused. Explain what problem it solves and what it does not change.
- Mention any new dependency and why it is needed.
- Update affected docs in both English and Turkish when you can.
- Do not add a security claim, "audited", "production-ready" or "FIPS compliant" wording.
  Independent audit is not part of this repository's test suite.
- Never paste real secrets, private keys or production data into issues, tests or logs.

## Commit messages

Short imperative subject is enough, for example:

```text
cli: reject a directory passed as --passphrase-file
docs: correct the v1.4 test count
```

## Release and versioning

The v1/v2 formats remain the current wire versions. Releases are tagged `vX.Y.0` and
named after fictional characters; the list is in [CREDITS.en.md](CREDITS.en.md).
Maintainers handle releases and release notes.

## Questions

For support scope and where to ask, see [SUPPORT.md](SUPPORT.md). Helper scripts
for validation, trust stores, interop and benchmarks are listed in
[scripts/README.md](scripts/README.md). There is no paid support and no security
audit service attached to this project.
