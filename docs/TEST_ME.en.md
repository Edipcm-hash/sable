# Test Me — Roadmap for Testing and Evaluating Sable

> [Türkçe](TEST_ME.md) | **English**

This page is for people who want to try Sable in their own environment, attempt to
break it, or evaluate it independently. It is not a security-audit report; it is an
**invitation and a roadmap**. Sable v2.3.0 Beta / Experimental has not undergone an
independent external audit.

> **Safety note:** Test only with synthetic or expendable data in an isolated
> environment. Do not use real secrets, production keys, or files you cannot afford to
> lose. If you find a vulnerability, follow [SECURITY.en.md](../SECURITY.en.md) before
> sharing details publicly.

## 0. Quick start: Test Me v11 smoke

From the repository root:

```powershell
cargo build --release --locked --offline
python scripts/test_me.py --binary target/release/sable.exe
```

On Unix the binary path is `target/release/sable`; omit `.exe` on non-Windows.
`scripts/test_me.py` uses only the Python standard library and creates synthetic
identities/files in a disposable directory. `--keep` keeps the directory for
inspection; `--work-dir <dir>` selects another temporary parent; `--timeout` bounds
each CLI command.

The script currently runs **86 checks**: two keygen calls, help/version, signed v2
encryption/decryption of 70,000 bytes crossing the 64 KiB chunk boundary,
`verify --json` and `inspect --json` fields, wrong recipient/password/pinned-signer
rejection, signature/body tampering, unsigned v1 verification rejection and decrypt
round-trip, existing-output protection, and `identity --json` fields. v3 added
help/version status, unpinned verify, v1 inspect, missing-input error shape and
directory-output rejection under `--force`. v4 added `doctor` (JSON, human output,
passphrase file, version/status), a full `quickstart` run, and help command visibility. v5
adds the local trust store (`trust add/list/check/remove`), unknown-signer rejection
with `--trusted`, and trusted verify/decrypt roundtrips. v6–v10 updated the expected
version through 1.9.0; v11 updated it to 2.0.0, and later releases update it to the
current 2.3.0. The check count is unchanged. Newer `passwd`, `rekey`, age,
OpenPGP (including `openpgp-sign` and `openpgp-encrypt --sign-key`) and TPM paths are covered by Rust/CLI tests and the dedicated
`check_age_testkit.py`, `check_openpgp_interop.py` and `check_tpm.py` scripts, not by
this 86-check smoke. The human-readable CLI output and `--help` are Turkish-only;
command names, flags and JSON keys are the stable identifiers.
v2's exact JSON field sets, types, hex lengths and failure output checks are retained.
This is a **narrow smoke test**; it does not cover every API, fuzzing, side channels or
the supply chain.

For negative cases it checks the exit code, empty stdout and non-empty stderr; details
such as stderr wording or JSON error schemas are outside the script's scope.

## 1. Roadmap: level-by-level evaluation

| Level | Approx. time | What to do | Output |
|---|---:|---|---|
| **L0 — Smoke** | 10 min | Build the release binary; run `scripts/test_me.py`; record version/commit and binary SHA-256 | PASS/FAIL, environment |
| **L1 — Functional** | 30–60 min | With your own synthetic files: multi-recipient, signed/unsigned, large files, JSON and error exit codes | Step-by-step command log |
| **L2 — Robustness** | 1–2 hours | Header/body/signature mutations, truncation, extra bytes, invalid lengths/flags, wrong password; resource use | Findings + reproduction |
| **L3 — Cryptography/format review** | Days | `FORMAT`, `ARCHITECTURE`, `THREAT_MODEL`; HKDF context, KEM combiner, AAD, chunk fields, signature transcript | Technical note/issue |
| **L4 — Side channel** | Days | `examples/timing_probe.rs`, DudeCT probes, environment and sample count; uncertainty of results | Measurement report (not proof) |
| **L5 — Memory/filesystem** | Days | `LockedBuffer`/`LockedKey` scope, `zeroize`, temporary output behavior, `--force`, permissions; document limits | Observation + limitation note |
| **L6 — Supply chain** | 1–2 days | SBOM schema/generation, `cargo deny`, lockfile, two builds, `check_reproducible.py`, dependency review | Compliance/reproducibility note |
| **L7 — Independent evaluation** | Weeks | Longer fuzz campaigns, other compilers/platforms, expert crypto review, finding management | Independent report |

### L1 — functional checklist

- Try `keygen`, `encrypt`, `decrypt`, `verify`, `inspect`, `identity` via
  [README](../README.md) and `sable --help`.
- Encrypt to two recipients; decrypt with one recipient's key only; reject the other
  as the wrong recipient.
- Compare `inspect --json`, `verify --json` and failure exit codes for signed v2 and
  unsigned v1 containers. `inspect` does not verify signatures; `signature_verified`
  is `null` (not checked); use `verify --json` / `decrypt --json` for a verified result.
- Check behavior just below/above the 64 KiB chunk boundary and with at least one large
  file (e.g. 1 GiB); observe memory/time and compare output byte-for-byte.
- Verify that writing over an existing output is refused without `--force`.

### L2 — robustness ideas

- Single-bit mutations in the container header, chunk length/flag, ciphertext,
  signature footer, and trailing bytes; record crash/panic/false success for each.
- Truncated files, huge lengths, invalid UTF-8/JSON context, empty files, multi-recipient
  headers, and zero/chunk-count edge cases.
- Read `tests/robustness.rs`, `tests/known_answer.rs` and the fuzz targets; if you find
  a new case, add the smallest reproduction (input file + command).
- Fuzz targets: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`,
  `valid_mutations`; see
  [fuzz/README.md](../fuzz/README.md) and `.github/workflows/fuzz.yml` for how to run them.

### L3–L6 — deeper review

- **Format:** [docs/FORMAT.en.md](FORMAT.en.md) (64 KiB chunks, AAD fields, v1/v2 header,
  signature transcript); compare with `src/container.rs`.
- **Architecture:** [docs/ARCHITECTURE.en.md](ARCHITECTURE.en.md) — hybrid KEM
  combiner, HKDF-SHA-256, AES-256-GCM and memory scope.
- **Threat model:** [docs/THREAT_MODEL.en.md](THREAT_MODEL.en.md) — especially what
  is not protected.
- **Side channel:** `examples/timing_probe.rs`; a small DudeCT t-value is not a
  constant-time proof. Report CPU, OS, compiler and sample count.
- **Memory:** `src/mem.rs`; `LockedKey` covers only transient CEK/KEK. Long-lived keys,
  Argon2id memory and shared-secret/IKM buffers are not locked.
- **Supply chain:** `sbom.cdx.json`, `deny.toml`, `Cargo.lock`,
  `scripts/check_reproducible.py`; reproducibility is demonstrated only in a controlled
  same environment.

## 2. How to write a good evaluation report

1. **Environment:** OS, CPU, compiler version, binary SHA-256, repository commit and
   release tag.
2. **Scope:** which levels did you attempt, which did you skip?
3. **Reproduction:** exact commands, synthetic input (or generator), expected and actual
   output, exit code.
4. **Evidence:** error output, logs, or test name; mask real secrets and personal data.
5. **Severity:** blocker/high/medium/low/info, with rationale and recommendation.
6. **Known limits:** distinguish "not tested" from "failed". Do not add claims of
   independent audit, fuzz coverage or constant-time behavior.

For vulnerabilities, follow [SECURITY.en.md](../SECURITY.en.md); non-sensitive
evaluation notes can be shared as a GitHub issue/PR.

## 3. Known limitations (summary)

- **Stable Untested; no independent external audit.** Sable must not be used in production.
- Only partial NIST ACVP vectors (ML-KEM/ML-DSA) exist; there is no official
  certification. Container KATs are deterministic regression vectors.
- No comprehensive fuzzing campaign, independent side-channel measurement, signed
  release or cross-environment reproducibility guarantee.
- `verify` verifies only the signature transcript; it does not prove AEAD validity,
  content decryptability, key ownership or freshness.
- No PKI, key revocation/rotation, forward secrecy or metadata privacy.

## 4. Evaluation matrix (fill in)

| Area | Status (PASS/FAIL/OUT OF SCOPE) | Notes |
|---|---|---|
| L0 smoke | | |
| L1 functional | | |
| L2 robustness | | |
| L3 crypto/format | | |
| L4 side channel | | |
| L5 memory/filesystem | | |
| L6 supply chain | | |
| L7 independent evaluation | | |

Thank you: trying Sable, documenting its limits and reporting findings responsibly is
the most valuable part of this project's progress. Your results may be addressed in
[ROADMAP](ROADMAP.en.md) and the release notes of a later beta.
