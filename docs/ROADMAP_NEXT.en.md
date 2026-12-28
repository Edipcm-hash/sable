# Sable roadmap closure — v1.3–v2.6.0

> [Türkçe](ROADMAP_NEXT.md) | **English**

This is the closing record of the plan that followed v1.2. It finished
with v1.6 on 27 December 2026; v1.7 was the first maintenance release, v1.8 the
dependency-migration release, v1.9 the verification/prototype release and v2.0 the
Beta / Experimental distribution and ASCII armor release.
Independent security audit, external testing and certification were outside its
scope; release labels and security warnings did not change.

> **Update for v2.3.0 (Blue Beetle):** native age v1 bridges (X25519, scrypt,
> ssh-ed25519, ASCII armor), a classical OpenPGP encrypt/decrypt/verify bridge,
> `sable passwd`, and an optional TPM 2.0-sealed passphrase are now published in
> v2.3.0. RFC 9980 post-quantum OpenPGP and a web of trust/policy engine,
> KMS/HSM/ssh-agent, hardware-backed key operations and v3 remain unimplemented. See
> [AGE_INTEROP](AGE_INTEROP.en.md),
> [OPENPGP_INTEROP](OPENPGP_INTEROP.en.md) and [TPM](TPM.en.md).

> **Update for v2.4.0 (Jericho — OpenPGP Signing & Provenance Release):** OpenPGP
> signing (detached, clearsigned, signed-only) and signed+encrypted messages now ship
> in v2.4.0, and the CI-built platform packages carry build-time SLSA provenance.
> RFC 9980 post-quantum OpenPGP and a web of trust/policy engine, KMS/HSM/ssh-agent,
> hardware-backed key operations and v3 remain unimplemented. See
> [OPENPGP_INTEROP](OPENPGP_INTEROP.en.md) and [PROVENANCE](PROVENANCE.en.md).

> **Update for v2.6.0 (Zatanna — Threshold Recovery Release):** offline N-of-K threshold
> recovery shares for the identity passphrase now ship in v2.6.0 (`recovery-split` /
> `recovery-combine`, Shamir over GF(256)). They are an offline aid, not a recovery
> service or escrow, and still need the `.sdrk` file. KMS/HSM/ssh-agent, hardware-backed
> key operations and v3 remain unimplemented. See [RECOVERY](RECOVERY.en.md).

> **Update for v2.5.0 (Killer Frost — OpenPGP Symmetric Messages Release):**
> Password-based (symmetric) OpenPGP messages with optional OpenPGP signatures now ship
> in v2.5.0, interoperable with GnuPG 2.4.9 in both directions. RFC 9980 post-quantum
> OpenPGP and a web of trust/policy engine, KMS/HSM/ssh-agent, hardware-backed key
> operations and v3 remain unimplemented. See [OPENPGP_INTEROP](OPENPGP_INTEROP.en.md).

## What shipped

| Release | Name | Work |
|---|---|---|
| v1.3 | Raven | `sable doctor`, `sable quickstart`, Test Me v4 (70 checks), delivery tests |
| v1.4 | Starfire | Local trust store (`sable trust`), `--trusted` verify/decrypt, Test Me v5 (86), trust tests |
| v1.5 | Cyborg | [INTEROP](INTEROP.en.md) decision note, [BENCHMARK](BENCHMARK.en.md) baseline, Test Me v6 |
| v1.6 | Beast Boy — Decision Release | [v3 decision](V3_DECISION.en.md), v1.6 visuals, CREDITS, maintenance mode |
| v1.7 | Aqualad — Maintenance Release | post-v1.6 CI/tooling/benchmark/docs, platform packages, Test Me v8 |
| v1.8 | Kid Flash — Dependency Migration | rand 0.10 / aes 0.9 / aes-gcm 0.11 / argon2 0.6 migration, SBOM 130/131, Test Me v9 |
| v1.9 | Speedy — Verification & Prototype Release | bounded-memory/cold-cache, pqfe benchmark, GUI prototype, fuzz rerun, blocking Windows reproducibility, Test Me v10 |
| v2.0 | Terra — Distribution & ASCII Armor Release | Beta label, user-focused README, `--armor`, installers, crate packaging prep, story/demo/thanks, Test Me v11 |
| v2.1 | Bumblebee — SSH Classical Recipient Release | `-R`/`--ssh-key` SSH Ed25519 recipients, classical-only suite 2 (no ML-KEM), explicit security label |
| v2.1.1 | Bumblebee — Windows ARM64 & dependency refresh | `field-offset 0.3.8`, Windows ARM64, `install.ps1` arch, binstall metadata, macOS Homebrew install |
| v2.2.0 | Nightwing — Parallel & age Interop Release | parallel chunk streaming, `rekey`, native age v1 classical X25519 bridge, SLSA release attestation |
| v2.3.0 | Blue Beetle — Key Management & Interoperability Release | `passwd`, age scrypt/ssh-ed25519/armor, OpenPGP encrypt/decrypt/verify, TPM-sealed passphrase, escrow/recovery runbook |
| v2.4.0 | Jericho — OpenPGP Signing & Provenance Release | OpenPGP signing and signed+encrypted messages, build-time SLSA provenance for CI-built packages |
| v2.5.0 | Killer Frost — OpenPGP Symmetric Messages Release | Password-based (symmetric) OpenPGP messages, optional signatures, GnuPG 2.4.9 interop |
| v2.6.0 | Zatanna — Threshold Recovery Release | Offline N-of-K threshold recovery shares for the identity passphrase, independent Python cross-check |

Details are in the release notes: [v1.3](../release-notes/RELEASE_NOTES_v1.3.en.md),
[v1.4](../release-notes/RELEASE_NOTES_v1.4.en.md),
[v1.5](../release-notes/RELEASE_NOTES_v1.5.en.md),
[v1.6](../release-notes/RELEASE_NOTES_v1.6.en.md),
[v1.7](../release-notes/RELEASE_NOTES_v1.7.en.md),
[v1.8](../release-notes/RELEASE_NOTES_v1.8.en.md),
[v1.9](../release-notes/RELEASE_NOTES_v1.9.en.md),
[v2.0](../release-notes/RELEASE_NOTES_v2.0.en.md),
[v2.1](../release-notes/RELEASE_NOTES_v2.1.en.md),
[v2.2.0](../release-notes/RELEASE_NOTES_v2.2.0.en.md),
[v2.3.0](../release-notes/RELEASE_NOTES_v2.3.0.en.md),
[v2.4.0](../release-notes/RELEASE_NOTES_v2.4.0.en.md),
[v2.5.0](../release-notes/RELEASE_NOTES_v2.5.0.en.md),
[v2.6.0](../release-notes/RELEASE_NOTES_v2.6.0.en.md).

## What came out of the plan

- For non-audit work the order was: usability first (`doctor`, `quickstart`), then
  signer trust (`trust`, `--trusted`), then research and decision notes.
- v1.3 and v1.4 changed things users actually touch. v1.5 added no CLI feature; it
  documented interoperability options and a baseline measurement. v1.6 opened no new
  format.
- The product focus stayed "signed, recipient-specific file delivery". We did not
  compete with age 1.4 or OpenPGP/RFC 9980 on file compatibility.

## Not done

Open items as of v2.6.0 (some earlier plan items are now partially or fully done):

- Direct file bridge to age 1.4 or RFC 9980/OpenPGP. The native age v1 bridge
  (X25519, scrypt, ssh-ed25519, ASCII armor) and classical OpenPGP
  encrypt/decrypt/verify bridge shipped in v2.3.0; detached/clearsigned/signed-only and
  signed+encrypted OpenPGP signing shipped in v2.4.0; password-based (symmetric)
  messages shipped in v2.5.0. RFC 9980 post-quantum OpenPGP and a web of trust/policy
  engine remain unimplemented. An assisted
  age 1.4 converter ([scripts/interop_age.py](../scripts/interop_age.py)) also exists.
  See [INTEROP](INTEROP.en.md).
- KMS/HSM, ssh-agent and hardware-backed keys. An optional TPM 2.0-sealed passphrase
  exists (hardware possession only); TPM is not a hardware-backed Sable key. Offline
  N-of-K threshold recovery shares for the passphrase exist (v2.6.0) but are not a
  recovery service or hardware protection. A Tkinter GUI prototype now exists
  (`scripts/sable_gui.py`); it is unaudited and not packaged.
- Full comparative benchmark set: age 1.4, fcrypt 0.3.8 and pqcrypt 0.2.0
  (64/128/1024 MiB) were measured; Sable is at roughly 39–41% of age's
  speed and the 80% target was not met. All four were also run once at 10 GiB;
  jfcrypt (Windows build fails on Unix fd APIs) was not measured; pqfe 1.7.1 was
  later measured as a passphrase container. See [BENCHMARK](BENCHMARK.en.md).
- Parallel chunk streaming shipped in v2.2.0; a one-run 10 GiB scale check and
  OS-reported peak working set at 1 and 10 GiB exist. Bounded-memory runs (32 MiB
  Windows Job Object, 96 MiB Linux RLIMIT_AS) and a best-effort Linux cold-cache run
  now exist; Windows cold-cache was not run.
- v3 format. Reasons and reopening conditions: [V3_DECISION](V3_DECISION.en.md).

## Next

v1.6 moved the project to maintenance mode; v1.7 was the first maintenance release
and v1.8 is the dependency-migration release. Priorities are dependency and security
fixes, bug reports, documentation corrections and feedback from existing users. A new
feature request gets its own decision record; v1/v2 formats stay unchanged outside
routine maintenance.

Claims that need independent testing/audit remain outside this plan. If they are done
later, they will be a separate work item; until then we do not say "audited" or
"production-ready".

## Follow-up work, 27 December 2026

- CI: `osv-scan` passes with justified suppressions for the dev-only dependency
  chain. Windows reproducibility root cause isolated: the default MSVC-host
  toolchain targeting windows-gnu emitted a PE TimeDateStamp and RSDS PDB GUID (24
  differing bytes). Pinning GNU-host Rust 1.100.0 made the two hosted builds
  byte-identical (`6d62866a…`, run `52094140380`); the job is now blocking. Hosted and
  local hashes are not claimed equal.
- `Platform builds` builds Linux x86_64 GNU, macOS native and Windows MSVC packages
  and runs Test Me and packaging; v1.8 publishes those packages as release assets.
- 180 s/target × 7 targets × 3 OS fuzz runs passed: v1.7 run `52032046784`;
  v1.8 migrated-dependency run `52090590125` (Ubuntu, Windows, macOS).
- End-to-end comparison with age 1.4, fcrypt 0.3.8 and pqcrypt 0.2.0: the v1.6 run
  reached roughly 39–47% of age's speed. The v1.8 dependency migration re-measured
  Sable at 77.7/77.4/74.9% of age encrypt and 62.9/66.0/74.5% decrypt at
  64/128/1024 MiB; the 1 GiB 80% target remains unmet. 10 GiB is a one-run cached/sparse
  check: [BENCHMARK](BENCHMARK.en.md).
- `CONTRIBUTING` and issue/PR templates were added.
- Key management and operations guide added: [KEY_MANAGEMENT](KEY_MANAGEMENT.en.md).
- Release process updated to v1.8: four platform packages, combined checksums,
  no signature bundle: [RELEASE_PROCESS](RELEASE_PROCESS.en.md).
- v1.8 and v1.9 release notes/visuals published; Test Me v9/v10; Cargo 1.8.0/v1.9.0.
- v1.9 adds `bench_memory.py`, `bench_pqfe.py`, `sable_gui.py` and `memory-check.yml`;
  Windows reproducibility root cause was isolated (MSVC-host PE timestamp/PDB GUID)
  and fixed with GNU-host Rust 1.100.0; the job is now blocking.
- `scripts/check_docs.py` checks links, versions, Test Me counts and support-table
  consistency; it runs locally and in CI. `scripts/trust_store.py` provides checked
  trust-store validation, export and import with a CI self-test.
- Dependabot is configured for monthly Cargo and GitHub Actions updates. The Actions
  update was merged (checkout v7.0.1, upload-artifact v7.0.2, osv-scanner v2.8.1);
  major Cargo upgrades are left for a separate migration. CI cancels superseded runs
  on the same ref; fuzz runs queue without cancelling an in-progress campaign.
- Support and security entry points: `SUPPORT.md`/`.tr.md`, issue-template contact
  links, GitHub private vulnerability reporting, and a `scripts/README` index.
- Working-set measurements at 1 and 10 GiB use `GetProcessMemoryInfo` peaks (Sable
  encrypt 7.1 MiB, decrypt 24.8 MiB; age 8.7 MiB). Bounded-memory checks now enforce
  32 MiB (Windows Job Object) and 96 MiB (Linux RLIMIT_AS), and a best-effort Linux
  cold-cache run exists; Windows cold-cache and 10 GiB cold-cache runs do not.
