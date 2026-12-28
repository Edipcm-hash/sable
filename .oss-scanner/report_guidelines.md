# How we would like OSS Scanner reports written

## Layout and length

One root cause per report, under about one page where possible. Start with a title in
the form `component: short description`, then these sections:

1. **Summary** — what is wrong and why it matters, in two or three sentences.
2. **Target** — `main` and/or the v2.6.0 tag (`03e8a29…`); platform/config; the exact
   file, function and line range.
3. **Attacker position and threat-model fit** — who can trigger it, what untrusted input
   is needed, and which security claim/asset is affected.
4. **Reproduction** — exact CLI commands with a minimal crafted file, or a failing
   `cargo test`; include the expected vs actual result. A reproducer is required.
5. **Impact** — concrete consequences (plaintext disclosure, signature bypass,
   passphrase/key recovery, DoS, etc.), with the severity you propose and why.
6. **Suggested fix** — the smallest change that addresses the root cause.
7. **Confidence and limits** — anything not verified (e.g. requires a TPM, a
   non-default configuration or a platform), and whether the issue is already covered
   by a documented non-claim in `docs/THREAT_MODEL.en.md`.

## What every report should state

- Affected version/commit and whether the bug is in production code (`src/`, shipped
  scripts) or only in tests/fuzz harness/docs.
- The attacker's starting position (malicious file, malicious sender, local
  unprivileged user, malformed public key/certificate, etc.).
- The public CLI command or library entry point that reaches the faulty code.
- Whether the behavior is reachable with default settings and on which platforms.
- For cryptographic findings: the exact nonce/key/AAD/domain-separation inputs and why
  the claimed property fails. For parsing findings: the smallest input that triggers
  it, and the observed panic/abort/allocation.

## Style

- English, plain text/Markdown, concise and technical.
- One root cause per report; split independent issues and merge duplicates.
- Cite evidence (file/line, test name, command output). Do not just describe code
  smells.
- Do not include real secrets, private keys or third-party data in PoCs; use freshly
  generated test keys.
- Do not paste exploit code beyond what is needed to reproduce the issue. Do not test
  third-party systems or services.
- If you are unsure, say so and explain what would confirm the finding. Do not inflate
  severity; a clear low/medium finding is more useful than an overstated one.
- Findings that are already documented as out of scope or non-claims (metadata
  privacy, forward secrecy, PKI/WoT, KMS/HSM, code signing, FIPS/ACVP, classical-only
  bridges, endpoint compromise) should only be filed if the implementation contradicts
  the documented claim or has a reachable vulnerability beyond the stated limitation.
