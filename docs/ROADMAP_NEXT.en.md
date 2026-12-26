# Sable — Growth and competition roadmap without independent testing (v1.3 → v1.6)

> [Türkçe](ROADMAP_NEXT.md) | **English**
>
> **Status:** Draft · 27 December 2026
> **Baseline:** `v1.2 Format-Frozen, Unaudited` (`2e95df8`)
> **Horizon:** 24 weeks / v1.3 – v1.5; v1.6 decision at the end of v1.5
> **Implementation:** v1.4 (Starfire) shipped — local trust store, `--trusted`, Test Me v5. Next:
> v1.5 (Cyborg) with interop/benchmark, KMS/hardware PoC and v3 research.

This is the product, engineering, distribution, interoperability and community
roadmap we will execute **with our own team** to move Sable ahead of similar
projects. Independent security audits, external testing/pentesting, certification
and external validation reports are **not** deliverables, dependencies or success
gates of this plan. See [§0](#0-scope-boundary).

---

## 0. Scope boundary

### Out of scope (not work items in this plan)

- Third-party independent security audit, external penetration testing, red-team work
- Independent verification/audit reports, external lab testing, external benchmark endorsement
- Certifications such as FIPS 140-3, Common Criteria or ISO 27001
- External bug-bounty platforms or external expert retainers

These are not forbidden; they may be added later as a separate work item. This
roadmap does **not assume, wait for or promise** them. Without independent testing:

- The release label stays `Format-Frozen, Unaudited` / `Stable Untested`.
- We do not say "independently audited", "production-ready" or "FIPS compliant".
- Internal assurance reports are labelled **internal assessments** and are never
  presented as a substitute for an independent audit.

### In scope

- Productisation, CLI/UX, packaging, multi-platform support, identity and trust management
- Interoperability (age 1.4 and RFC 9980/OpenPGP bridges)
- Internal engineering assurance: tests, KATs, fuzzing, SMT, Test Me, reproducible
  builds, SBOM, internal threat model
- Performance, large files/scale, integrations
- Documentation, use cases, community and design partners

> **Note:** Leaving independent testing out of scope does not strengthen any
> security claim. This plan strengthens internal assurance and keeps claims that
> require external audit separate.

---

## 1. North star and three bets

**North star:** *Sable will be the easiest-to-install, verifiable and interoperable
tool on Windows for "signed, recipient-specific file delivery".*

Three strategic bets:

1. **Signed delivery.** age has no embedded sender signature; Sable's hybrid
   Ed25519 + ML-DSA-65 signature, `verify` without decryption and `--from` pinning
   fill that gap. Our job is to make them **default, understandable and manageable**.
2. **Frictionless distribution.** Many competitors lean on Linux/macOS or package
   ecosystems; Sable must install on Windows in one step and produce a safe file in
   the first five minutes.
3. **Bridge to standards, do not invent one.** Sable's KEM and signature choices
   match RFC 9980's mandatory profile. Keep the custom format, but bridge to age 1.4
   and RFC 9980/OpenPGP to attract users from those ecosystems.

---

## 2. Competitive frame (December 2026)

| Competitor | Strength | Our move |
|---|---|---|
| **age 1.4 / rage 0.13** | 25k+ stars, PQ by default, C2SP specification, broad plugin ecosystem | Do not fight on crypto; win "signed delivery" with **embedded sender signature + verify before decrypt + JSON + Windows packaging**. Gain visibility with an age-plugin/bridge. |
| **jfcrypt** | Rust; X-Wing, ML-DSA-87, keyring/trust, attached signatures, 1 MiB streaming, armoring, extensive tests | Match its keyring/trust/revocation/armor/parallel verification; differentiate with **Ed25519 + ML-DSA-65 hybrid signing**, one-step Windows install, internal assurance depth and TR/EN documentation. |
| **pqfe / PostQuantum.FileEncryption** | .NET; hybrid KEM, AES-256-GCM, Argon2id, detached Ed25519+ML-DSA-65, SBOM/provenance, KMS, cross-implementation tests | Differentiate with a Rust single binary, embedded signature, full CLI recipient flow and Windows simplicity; match SBOM/provenance/KAT/benchmark quality. |
| **fcrypt** | Rust; ML-KEM-1024 + HQC-256, AES-256-GCM, ML-DSA-87, parallel streaming, npm/prebuilt | Classical + PQ hybrid (X25519 + ML-KEM-768) and RFC 9980-aligned signature suite; close the packaging/scale gap. |
| **RFC 9980 / OpenPGP** | IETF standard; GnuPG `--allow-9980`, RNP 0.19, Thunderbird 2027 plan; huge ecosystem | Not a rival to replace: treat as a **bridge**. Do export/import and verification PoCs without taking on full OpenPGP envelope complexity; keep Sable's simple UX. |
| **SAFE (IETF draft)** | Large files, multi-recipient, multi-factor locks, random access; similar design | Not a mature product; monitor. Publish a profile/compatibility note if useful; do not chase it. |

A detailed sources/comparison note is a W8 deliverable.

---

## 3. Principles

1. **Reliable delivery before features.** New features are not new cryptography;
   v1/v2 wire formats stay frozen.
2. **Format changes are a separate gate.** Metadata, key commitment or new primitives
   only through a v3 design + threat model + KATs + migration plan; not in v1.3/v1.4.
3. **No claim without measurement.** Every benchmark, fuzz, test and usage claim ties
   to a reproducible command/document.
4. **Internal assurance ≠ independent assurance.** Internal reports are labelled honestly.
5. **Small, frequent releases.** v1.3, v1.4, v1.5; each with migration and rollback plans.
6. **Secure defaults.** Unsigned/unverified flows must not be silent; an explicit choice is required.
7. **Respect the ecosystem.** Bridge to age/OpenPGP users without forcing migration.

---

## 4. Release plan

| Release | Time | Theme | Main outputs | Wire impact |
|---|---|---|---|---|
| **v1.3 — Delivery** | 0–6 weeks | Install and trust | W1 distribution, W2 UX, W3 identity/trust core, W8 docs/community, continuous W5 | None (v1/v2 fixed) |
| **v1.4 — Interop & Scale** | 6–14 weeks | Bridges and scale | W4 age 1.4 / RFC 9980 bridges, W6 benchmark/parallel streaming, complete keyring/revocation | None (optional new CLI) |
| **v1.5 — Managed & Integrated** | 14–24 weeks | Enterprise/adoption | W7 KMS/HSM/hardware PoC, GUI prototype, W9 v3 research | v3 only if gate passes |
| **v1.6 — Signed Delivery 2.0** | After v1.5 | Decision release | v3 if gate passes; otherwise focused maintenance | Gate-dependent |

Weekly rhythm: Monday backlog selection → daily CI/fuzz → short weekly status note
(done / risk / next). Every release runs `Test Me` + release checklist.

---

## 5. Workstreams and acceptance criteria

### W1 — Distribution and platform (P0 · v1.3)

- [ ] **R1.1** Windows MSVC signed build and Authenticode; keep the existing GNU artifact.
- [ ] **R1.2** Linux x86_64/arm64 and macOS x86_64/arm64 release archives; CI matrix.
- [ ] **R1.3** Windows `winget`, `scoop`, `choco`; Homebrew tap; `cargo install --git` (or a `publish` decision) docs.
- [ ] **R1.4** Shell completions + man page; platform and build details in version/help output.
- [ ] **R1.5** One-command install on a clean machine; `release-verify` script; source archive; reproducibility check on another machine.

**Acceptance:** one-command install on a clean Windows VM and `sable --version`;
Linux/macOS tarballs work; every asset passes checksum + signature verification; CI
matrix green on all three OSes.

### W2 — First-run and CLI experience (P0 · v1.3)

- [ ] **U2.1** `sable quickstart` / guided `init`: generate key, import recipient, encrypt with signature, verify, decrypt.
- [ ] **U2.2** Recipient shortcuts: import `.sdrpub`, `--to` / name-based selection; existing commands stay compatible.
- [ ] **U2.3** `sable doctor`: passphrase-file permissions, Windows DACL, version, config/environment checks; repair hints.
- [ ] **U2.4** Every error has "what happened / why / what to do" + doc link; `--json` error contract.
- [ ] **U2.5** Test Me v4: at least **70 checks**; covers quickstart, keyring/trust, revocation and new JSON fields.

**Acceptance:** a new user reaches a verified file in **under 5 minutes** using only
README guidance; Test Me v4 passes; existing CLI tests have no regressions.

### W3 — Identity, trust and key lifecycle (P0/P1 · v1.3–v1.4)

- [ ] **K3.1** Local keyring/trust store: recipient and signer fingerprints; TOFU; `sable trust list/add/remove`.
- [ ] **K3.2** Pinning and identity binding: persistent pin alongside `--from`; wrong/missing identity rejected **before** decryption.
- [ ] **K3.3** Revocation and rotation: revoked signer warning/rejection; verification rule for old files documented.
- [ ] **K3.4** Encrypted identity backup and restore; passphrase change; secure export for use on two devices.
- [ ] **K3.5** Improve `encrypt --sign` guidance and unsigned warning; signed-by-default considered only with release notes + migration plan.

**Acceptance:** key revocation/rotation tests; wrong pin fails before decrypt; keyring
backup/restore tests; threat model and docs updated.

### W4 — Interoperability and specification (P1 · v1.4)

- [ ] **I4.1** age 1.4 bridge: age-plugin and/or `sable age-import` / `sable age-export` PoC; two-way test with a real age 1.4 file. Security delta (age has no signatures, uses scrypt) documented.
- [ ] **I4.2** RFC 9980 bridge: verification/export PoC using official test vectors; no full OpenPGP compliance claim; gaps reported.
- [ ] **I4.3** Standalone, versioned format specification + `conformance/` test vectors + an in-repo second-language reference reader (e.g. Python).
- [ ] **I4.4** Migration guide: age/OpenPGP/Picocrypt users "moving to Sable" and "using side by side".

**Acceptance:** at least one real roundtrip with age 1.4; a passing bridge test against
at least one RFC 9980 vector; KAT/conformance runner; guides; main format unchanged.

### W5 — Internal engineering assurance and supply chain (P0 · continuous)

- [ ] **A5.1** Nightly/long runs for the seven fuzz targets (beyond 180 s/target); corpus growth; weekly trend report. In our own CI without depending on an external service.
- [ ] **A5.2** Coverage/measurement: line + branch coverage; mutation testing; Miri for parser bounds; candidate SMT obligations (identity KDF domain separation, signature transcript length limits, JSON surface); 7 → at least 10 UNSAT.
- [ ] **A5.3** Supply chain: continue `cargo-deny`/`cargo-audit`; internal review log akin to `cargo-vet`, SBOM diff, dependency hashes, `--locked`, OSV scanning.
- [ ] **A5.4** Reproducible binary on a different clean runner and a local machine; source archive and build instructions; signing/provenance.
- [ ] **A5.5** Published **internal assessment report** (tests run, known limits, open risks); its title and text say "not an independent audit".

**Acceptance:** CI gates; nightly fuzz green/tracked; coverage report; 10+ SMT; SBOM/checksums;
pre-release internal assessment signed off.

### W6 — Performance, large files and scale (P1 · v1.4)

- [ ] **P6.1** Reproducible benchmark on Windows and Linux: age 1.4, jfcrypt, fcrypt, pqfe, pqcrypt; 64 MiB / 1 GiB; CPU, RSS, time, binary size; hardware/commands documented.
- [ ] **P6.2** Parallel chunk AEAD research for large files; thread pool with identical format/AAD/nonce; memory cap.
- [ ] **P6.3** 10 GiB+ test, low memory, stdin/stdout streaming, progress and cancellation; temp-file behaviour.
- [ ] **P6.4** Target: at least **80% of age 1.4 throughput** for 1 GiB (if measurements support it; otherwise revise with rationale); peak RSS < 32 MiB (single-stream).

**Acceptance:** benchmark report in repo; regression threshold in CI; 10 GiB test
passes; crypto/format tests unchanged.

### W7 — Integrations and managed keys (P2 · v1.5)

- [ ] **E7.1** Envelope key provider interface: PKCS#11 and at least one cloud KMS PoC; key never arrives in plaintext in the Sable process. Design first if v3 wire change is needed.
- [ ] **E7.2** Hardware-backed key research: Windows Hello/TPM or FIDO2/passkey; PoC + threat model only, not default.
- [ ] **E7.3** Optional Windows GUI/Explorer context menu: choose file, recipient, sign/verify; uses the core CLI engine, no new crypto.
- [ ] **E7.4** Language/process integration: Python/Node examples over CLI `--json`; FFI only if demand and resources exist.

**Acceptance:** design doc + working PoC; new dependency/performance/risk assessment;
no change to default flows.

### W8 — Documentation, community and adoption (P0/P1 · continuous)

- [ ] **D8.1** `Related work` comparison table + "Sable vs age / jfcrypt / pqfe / OpenPGP" FAQ; measured positioning, no hype.
- [ ] **D8.2** Use cases: legal/newsroom, air-gapped transfer, backup, software release asset; each with a working example.
- [ ] **D8.3** `CONTRIBUTING`, issue/PR templates, support policy, vulnerability disclosure; "good first issue" list.
- [ ] **D8.4** At least **3 design partners** (legal, journalism, backup, software distribution); feed their feedback into the roadmap.
- [ ] **D8.5** TR/EN parity, link and language audit; release notes and changelog.

**Acceptance:** FAQ/tables published; feedback from 3 partners; measured time from
install to first verified file; link scan reports 0 missing.

### W9 — Format v3 research (P2 · gate at end of v1.5)

Research only; implementation decision after the gate:

- [ ] Optional metadata privacy (file names, recipient IDs)
- [ ] Key commitment and context binding
- [ ] Multi-factor recipients (passphrase + key) / enterprise approval flow
- [ ] Anti-replay/freshness and forward-secrecy requirements
- [ ] Algorithm agility and alignment with the RFC 9980 profile
- [ ] Lifetime readability of v1/v2 files and migration path

**Gate conditions:** written threat model, format spec, KAT vectors, migration/rollback
plan, internal format review, performance and risk analysis. Decision: implement v3 /
defer / reject.

---

## 6. Priority matrix

| ID | Stream | Priority | Release | Effort | Dependency |
|---|---|---|---|---|---|
| W1 | Distribution/platform | P0 | v1.3 | M | — |
| W2 | UX/quickstart | P0 | v1.3 | M | W1 |
| W3 | Keyring/trust/revocation | P0→P1 | v1.3–v1.4 | L | W2 |
| W5 | Internal assurance/supply chain | P0 | continuous | M | — |
| W8 | Docs/community | P0–P1 | continuous | S–M | — |
| W4 | Interop/standards | P1 | v1.4 | L | W3, W5 |
| W6 | Performance/scale | P1 | v1.4 | M | W5 |
| W7 | KMS/HSM/GUI | P2 | v1.5 | L | W1, W3 |
| W9 | v3 research | P2 | end of v1.5 | L | W3–W6 |

Effort: S ≤ 2 days · M ≈ 1 week · L > 1 week (rough planning; not a commitment).

---

## 7. 24-week timeline

| Week | Focus | Output |
|---|---|---|
| 1–2 | W1 packaging, W2 quickstart design, W8 Related Work | Install prototype, draft tables |
| 3–4 | W2 quickstart/doctor, W3 keyring core, W5 CI/fuzz | Test Me v4 draft |
| 5–6 | **v1.3 Delivery** freeze | Windows/Linux/macOS artifacts, Test Me v4, release notes |
| 7–9 | W4 age 1.4 PoC, W6 benchmark, W3 pin/revocation | Interop report, benchmark table |
| 10–12 | W4 RFC 9980 PoC, W5 SMT/coverage, W2 accessibility | Conformance package |
| 13–14 | **v1.4 Interop & Scale** | Bridge demo, benchmark, keyring/revocation |
| 15–18 | W7 KMS/HSM PoC, GUI prototype, W8 partner feedback | Design + PoC reports |
| 19–22 | W9 v3 research, W4 documentation, W6 10 GiB tests | v3 decision document |
| 23–24 | **v1.5 Managed & Integrated** + v3 gate | Release, decision record, next horizon |

---

## 8. Success measures (without independent testing)

| Area | v1.2 baseline | 24-week target |
|---|---|---|
| Platforms | Windows x86_64 GNU | Windows + Linux + macOS; x86_64/arm64 |
| Installation | ZIP | At least 3 Windows package managers + Homebrew/tarball + `cargo install` docs |
| First verified file | not measured | **< 5 minutes** (README + quickstart) |
| Rust tests | 62 Windows / 64 Unix | At least current; new W3/W4/W6 tests |
| Test Me | 55 checks | **≥ 70 checks** (v4) |
| Fuzzing | 7 targets, 60 s smoke + weekly 180 s | Nightly long runs + trend report |
| SMT | 7 UNSAT | **≥ 10 UNSAT** (model level) |
| Interop | none | age 1.4 roundtrip + RFC 9980 vector bridge |
| Performance | no baseline | Reproducible benchmark; ≥ 80% of age (1 GiB) |
| Docs | existing | Related Work, 4 use cases, migration guide, FAQ |
| Community | — | 3 design partners, 10 external feedback items, regular issue triage |
| Supply chain | SBOM, signing, same-machine reproducible | Different-runner verification, provenance, internal review log |

> Because independent audit is not targeted, there is no "independent verification"
> row and the release label does not change. This table is an engineering tracking
> board, not marketing.

---

## 9. Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Scope growth (every competitor feature) | v1.3 slips | At most 3 P0s per release; P2s move to v1.5 |
| Windows MSVC / arm64 transition cost | Platform coverage remains limited | Parallel MSVC without breaking the GNU artifact; CI matrix |
| age/RFC 9980 bridge complexity | Interop remains partial | PoC + test vectors only; no full-compliance promise |
| "Trustworthy" perception without independent audit | Slow adoption | Publish internal assurance transparently; keep "unaudited" warning; deliver value through bridges and ease of use |
| Competitor pace (age/jfcrypt/pqfe) | Gap closes | Competitive review every 6 weeks; focus on the signature/UX wedge |
| New crypto/format features | Security and compatibility risk | v3 gate; freeze v1/v2; every feature needs KAT + threat model |
| Single-maintainer bottleneck | Sustainability | Small releases, automation, good-first issues, external contributions |

---

## 10. Deliberately not doing (this horizon)

- Independent audit/certification (out of scope; a separate decision)
- FIPS/CC certification, official ACVP validation claims
- Full OpenPGP implementation or PKI/CA
- Cloud sync, mobile app, disk/volume encryption
- Compression, file deduplication, random-access editing
- Masking/DPA claims; full formal verification; SLH-DSA; multi-signature protocols
- Cramming the v3 format into v1.3/v1.4

---

## 11. Next 14 days (immediate start)

1. W1: Windows MSVC + `winget` manifest draft; Linux/macOS CI matrix.
2. W2: write the `sable quickstart` flow and a 5-minute user test.
3. W3: keyring/trust design note (TOFU, pin, revocation).
4. W5: nightly fuzz + coverage report; 3 additional SMT candidates.
5. W8: Related Work table, "Sable vs age" FAQ, 2 use cases.
6. Decide: freeze v1.3 scope (P0: W1, W2, W3, W5, W8).

---

*This document is a prioritisation and decision tool, not a commitment. Claims that
require independent testing are outside this roadmap; release labels and security
warnings remain in force.*
