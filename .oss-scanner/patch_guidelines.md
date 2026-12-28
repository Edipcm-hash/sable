# How we would like patches made

## Size and scope of a fix

- Fix the reported root cause with the smallest change that is correct and complete;
  avoid refactors, renames and formatting-only edits.
- If the same bug class appears in a shared helper, fix it there rather than only at
  the reported call site; if a narrow fix would leave an obvious variant open, say so
  in the patch description.
- Do not change wire formats (v1/v2 container, identity, armor, recovery-share format,
  age/OpenPGP interop) or the public CLI / `--json` field sets unless the fix requires
  it; if it does, explain the compatibility consequence in the patch description.
- Preserve the `Beta / Experimental` warnings and the documented threat model; do not
  remove limitations or claim an audit.

## Code style

- Rust 2021, MSRV 1.91, formatted with `cargo fmt`; keep `cargo clippy` clean where
  practical and do not introduce `unsafe` (the library is `#![forbid(unsafe_code)]`).
- Prefer the existing helpers and error types; no new dependencies unless clearly
  necessary (justify them in the description).
- Comments only where the code is not obvious; explain security-relevant invariants.
- Keep secrets out of logs, error messages, `Debug` output and temporary files.

## Tests

- Add a regression test for the bug: a failing-crafted-input test in the nearest
  existing `tests/*.rs` file, or a unit test in the module. Reuse the existing
  helpers and temp-directory patterns.
- Tests must run offline and without real TPM hardware or external network access;
  platform-specific behavior should be gated the way existing tests are.
- Keep the existing suite passing (`cargo test --all-targets --locked` and
  `cargo test --doc --locked`).

## Branch, commit message and attribution

- Base the patch on `main` (or the audit target the report names); keep it as one
  focused commit per root cause.
- Use a conventional subject, for example `fix(container): reject reordered chunks`;
  if the report has an ID, mention it in the commit body, e.g.
  `Discovered by Anthropic's OSS Scanner, as vulnerability ANT-2026-…`.
- Patches are proposals: the maintainer reviews, may adapt them and will run the CI
  matrix (Linux/Windows, formatting, clippy, tests, interop suites). A patch that does
  not apply cleanly or needs a different design is still useful if the root cause and
  test are clear.
