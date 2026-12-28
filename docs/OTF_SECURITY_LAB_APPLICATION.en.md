# OTF Security Lab — audit application

**Program:** Open Technology Fund — Security Lab (Red Team Lab) in-kind security audit
**Project:** Sable — post-quantum hybrid file encryption with built-in sender signatures
**Repository:** https://github.com/Edipcm-hash/sable
**Latest release:** v2.6.0 Beta / Experimental (Zatanna — Threshold Recovery Release), 28 December 2026
**Applicant / role:** Edipcm-hash, project maintainer and developer
**Contact email:** the OTF account email used for this application
**Date:** 28 December 2026

This document contains the project-side answers prepared for the OTF Security Lab
application form, based on the project's public documentation. It intentionally makes
no claim of audit, certification, production readiness or user adoption.

---

## 1. Project title

Sable — post-quantum hybrid file encryption with built-in sender signatures

## 2. Describe your project in a few sentences

Sable is an open-source, local-first command-line tool that encrypts files for one or more
recipients with hybrid **X25519 + ML-KEM-768** key encapsulation and **AES-256-GCM**
(64 KiB authenticated chunks), and can add a hybrid **Ed25519 + ML-DSA-65** sender
signature to the same container in one command. It offers ASCII armor, a local trust
store, passphrase rotation, `rekey`, optional TPM 2.0-sealed passphrases, offline N-of-K
threshold recovery shares for the identity passphrase, and bridges for age v1 and
classical OpenPGP files. The aim is to give people who need to exchange sensitive files a
portable, auditable way to move toward post-quantum confidentiality while verifying who
produced a file — without accounts, servers, telemetry or network calls at runtime.

**Current status:** v2.6.0 **Beta / Experimental** (MIT OR Apache-2.0, Rust, single
maintainer). **No independent security audit, external testing or certification exists.**
The project explicitly tells users not to use it for production secrets yet.

## 3. What is the big challenge your project is trying to address or solve?

Two problems are converging for people who rely on file exchange under surveillance:

1. **Harvest-now, decrypt-later.** Files encrypted today with classical-only tools can be
   stored and decrypted after a cryptographically relevant quantum computer exists.
   Ordinary users and small civil-society teams have no practical, local, offline tool
   for hybrid post-quantum file encryption with an auditable format. NIST is already
   steering migration timelines (IR 8547), but usable tooling for at-risk users is
   thin.
2. **“Who sent this file?” is a separate, fragile step.** Widely used tools either
   encrypt (age) or sign (minisign) but do not bind sender authenticity to the encrypted
   file by default. At-risk users often cannot tell whether a decrypted file really came
   from the expected person, and key substitution is hard to notice.

Sable's answer is one file that is hybrid post-quantum confidential and optionally
carries a hybrid sender signature, with the format documented in
[FORMAT](FORMAT.en.md), the threat model written down in
[THREAT_MODEL](THREAT_MODEL.en.md), and the distribution made verifiable (reproducible
Windows GNU builds, SBOM, build-time SLSA provenance for CI-built packages and
release-file attestations for every release asset). It composes standard primitives and
does **not** invent a cipher.

The challenge Sable itself now faces is no longer feature coverage but **assurance**:
its hybrid constructions, container format, passphrase/TPM/recovery paths and Rust
implementation have not been independently reviewed. The project maintains an explicit
list of open cryptographic and side-channel questions in
[THREAT_MODEL §8](THREAT_MODEL.en.md) that mirrors the audit scope below.

## 4. How is your project advancing free expression online directly or indirectly?

Sable is not a censorship-circumvention or real-time messaging tool; there are strong
existing projects for those jobs. Sable supports free expression indirectly but
directly usefully: it gives journalists, human rights defenders, lawyers, researchers,
activists and civil-society groups a way to **send documents and evidence with
post-quantum confidentiality and verifiable sender authenticity over the channels they
already use** (email, chat, removable media, file shares), offline, cross-platform and
without creating accounts on a server that could be blocked, subpoenaed or compromised.

Concretely: encrypted files can be exchanged as ordinary attachments or pasted as ASCII
armor; no metadata is sent anywhere and there is no telemetry; keys stay on the user's
machine; the tool works on Linux x86_64/ARM64, macOS Apple Silicon/Intel and Windows
x64/ARM64; source, format and build steps are public, and packages carry reproducible
build evidence. The age v1 and OpenPGP bridges let people keep existing workflows while
covering classical interop, while making the post-quantum path available for sensitive
exchanges. Classical-only paths (SSH Ed25519 recipients, age, OpenPGP) and non-claims
(no metadata privacy, no forward secrecy, no PKI) are stated explicitly rather than
glossed over.

## 5. Who does your project help, who are the users, and how many of them are there?

**Intended users:** journalists and newsroom security staff, human rights defenders,
lawyers and legal-aid organisations, researchers and academics in closed environments,
activists and civil-society organisations operating under repressive surveillance and
censorship, and privacy-conscious developers/sysadmins who need post-quantum file
exchange. Secondary users: people who already use age or OpenPGP and need a PQ option
alongside them.

**How many:** currently an early-stage public project. I do not have user numbers and
will not invent them: there is no telemetry by design, and no formal user study has been
carried out. The repository is public, releases are distributed through GitHub, crates.io,
Homebrew and (pending review) winget, and the practical user base today is the maintainer
plus early testers. The user research and feedback loop is a known gap. An independent
audit is valuable now precisely so that the project can be evaluated and tested by
external users and organisations with confidence rather than depending on the maintained
author's own claims.

## 6. How much will it cost in USD?

**0 USD requested.** This is an in-kind OTF Security Lab audit application; the project
is seeking an independent security assessment, not a grant. There is no paid team, no
infrastructure to procure, and no monetary contribution is requested. All audit
materials are public and already prepared; the maintainer will support scoping and
retesting at no cost.

## 7. What are the key objectives, outputs, or ideal scope of work you expect?

**Objective:** obtain an independent security assessment of Sable v2.6.0 (tag
`v2.6.0`, commit `03e8a2971e33d540598ac94e79be2feabc9cfacc`) and a public audit report
after a responsible-disclosure period, followed by remediation support and retesting.

**Ideal scope (the project will discuss and prioritise with the Lab partner):**

1. **Cryptographic review.** Hybrid KEM combiner (X25519 + ML-KEM-768): HKDF IKM order,
   `salt = file_id`, transcript/public-key inclusion and domain separation; hybrid sender
   signature composition (Ed25519 + ML-DSA-65), signature format, hedged ML-DSA,
   parsing and binding of the signature footer to header/content; chunked AES-256-GCM
   stream (per-chunk key/nonce derivation, AAD, chunk order, truncation, reordering and
   replay resistance); Argon2id + AES-256-GCM identity seal; TPM 2.0 sealing; GF(256)
   Shamir recovery shares and the `recovery-combine` verification path.
2. **Format and parsing review.** v1/v2 container header/footer, length and field
   validation, ASCII armor, malformed/crafted input handling and denial-of-service
   behaviour, backward compatibility and the documented JSON/CLI contract.
3. **Rust implementation review.** `#![forbid(unsafe_code)]`; secret handling and
   zeroization; RNG usage and key generation; error paths and authentication-before-
   decryption; best-effort memory locking; timing/side-channel questions (the existing
   `dudect` probes are exploratory, not a proof); dependency review (`ml-kem`, `ml-dsa`,
   `x25519-dalek`, `ed25519-dalek`, `aes-gcm`, `argon2`, `pgp` 0.23.1, `hardwareseal`).
4. **Key management and operational security.** Passphrase policy and Argon2
   parameters; file permissions/ACL checks; TPM-seal design and limits; `passwd`,
   `rekey`, backup and offline threshold recovery; usability of `--from` key
   verification and fingerprint pinning.
5. **Interoperability and claim validation.** age v1 bridge (classical X25519/scrypt/
   ssh-ed25519), OpenPGP bridge (classical SEIPD v1; encrypt/decrypt/verify/sign;
   symmetric messages), SSH Ed25519 recipients (classical-only). Confirm that the
   documented scope, non-claims and warnings match the code.
6. **Threat-model validation** against the documented assets, adversaries and
   out-of-scope list, and guidance on which limitations should block wider use.
7. **Remediation and retest.** Findings with severity and practical fixes; the
   maintainer will fix and request retest before the report is published.

**Outputs expected:** a written audit report (findings, severity, reproduction and
remediation guidance); a retest confirmation; and permission to publish the report after
responsibly disclosing and fixing issues. Sable has no contentious constraints on
publishing: all source and documentation are public.

**Audit readiness:** source at a pinned tag; build instructions; 16 release assets for
seven platform targets; CycloneDX SBOM (255 components); reproducible-build evidence
(Windows GNU package) and SLSA provenance for CI packages; test suites (106 Windows /
108 Unix all-targets tests plus one doctest; Test Me v11 86 checks; GnuPG 2.4.9 OpenPGP
interop `failures=0` with 81 PASS; age testkit 128 passed / 19 skipped; recovery
cross-check 21/21; TPM 12/12); fuzz targets and prior campaigns; and an explicit list of
open questions. Details: [STATUS](STATUS.en.md), [PROVENANCE](PROVENANCE.en.md),
[ARCHITECTURE](ARCHITECTURE.en.md), [COMPATIBILITY](COMPATIBILITY.en.md),
[KEY_MANAGEMENT](KEY_MANAGEMENT.en.md), [RECOVERY](RECOVERY.en.md).

## 8. What is the ideal timeline from start to finish?

No hard deadline; the project is ready now and can start as soon as OTF and its partner
are available. Suggested shape:

- Scoping and kickoff: 1–2 weeks (maintainer available for calls, build help and
  questions).
- Audit (design/code/crypto review, with dynamic testing where useful): 6–8 weeks.
- Remediation by the maintainer and retest by the partner: 2–3 weeks.
- Report finalisation and publication after responsible disclosure.

End-to-end: roughly **10–13 weeks**, flexible around the partner's schedule. The code
is under active development, so freezing the audit target at the v2.6.0 tag and handling
later changes as follow-up is preferred.

## 9. Source code, builds and audit materials

- **Repository:** https://github.com/Edipcm-hash/sable (Rust; MIT OR Apache-2.0;
  `#![forbid(unsafe_code)]`).
- **Release:** https://github.com/Edipcm-hash/sable/releases/tag/v2.6.0 — 16 assets:
  seven platform ZIPs (Linux x86_64/ARM64, macOS Apple Silicon/Intel, Windows x64
  MSVC/GNU, Windows ARM64 MSVC), six per-platform manifests, `RELEASE_MANIFEST.json`,
  `sbom.cdx.json`, `SHA256SUMS`. The release files carry GitHub/Sigstore release-file
  attestations (run `52301144295`, 16/16 verified) and the six CI-built packages carry
  build-time SLSA provenance bound to `refs/tags/v2.6.0`.
- **Build and package instructions:** [README](../README.md),
  [RELEASE_PROCESS](RELEASE_PROCESS.en.md), `scripts/package_release.py`,
  `scripts/check_reproducible.py`.
- **Core design and claims:** [FORMAT](FORMAT.en.md), [ARCHITECTURE](ARCHITECTURE.en.md),
  [THREAT_MODEL](THREAT_MODEL.en.md), [SECURITY](../SECURITY.en.md),
  [KEY_MANAGEMENT](KEY_MANAGEMENT.en.md), [RECOVERY](RECOVERY.en.md),
  [TPM](TPM.en.md), [COMPATIBILITY](COMPATIBILITY.en.md).
- **Interop and evidence:** [AGE_INTEROP](AGE_INTEROP.en.md),
  [OPENPGP_INTEROP](OPENPGP_INTEROP.en.md), [STATUS](STATUS.en.md),
  [PROVENANCE](PROVENANCE.en.md), [TEST_ME](TEST_ME.en.md).
- **Source of truth for this application:** commit `03e8a29` and the v2.6.0 release
  assets. The maintainer can provide archive copies and pinned build containers if the
  partner prefers.

## 10. Special hardware or unique infrastructure required

No servers, accounts, network services or special infrastructure are required; all
crypto runs locally and there are no runtime network calls. For the **optional TPM 2.0
sealed-passphrase path** (`tpm-seal` on Windows/Linux), a machine with a TPM 2.0 module
is useful to validate the hardware path; the core hybrid encryption, signing, container,
recovery-share and bridge paths run on any ordinary Linux, macOS or Windows machine.
The maintainer can run TPM-specific checks on the project's own hardware if the partner
does not have a TPM-equipped test machine. Windows builds can be reproduced with the
documented GNU toolchain; CI-built MSVC/ARM64 packages are available.

## 11. Previous audits and known limitations

**Previous audits:** none. Sable has **not** been independently audited, externally
tested, formally verified or certified. It has no FIPS 140-3/ACVP validation; its 115
ACVP projections are partial test vectors, not certification. Sable has not received OTF
support previously.

**Self-checks already performed (not a substitute for an audit):** unit, integration and
CLI tests; deterministic KATs; fuzz targets with prior campaigns (120 s/target × 7
targets × 3 OS in v2.2.0; no new campaign yet for newer rpgp, TPM, signing, symmetric or
recovery paths); seven SMT framing checks; six exploratory `dudect` probes; ACVP partial
projections; independent Python cross-check of the GF(256) recovery shares; GnuPG 2.4.9
and age testkit interoperability; controlled local reproducible build of the Windows GNU
binary (`52c616ed…`, 8,869,376 bytes) and a byte-identical hosted rebuild
(`89a361f6…`, 8,877,568 bytes; the two environments are not claimed equal). See
[STATUS](STATUS.en.md).

**Known limitations stated publicly (and in scope for the audit):**

- No metadata privacy, forward secrecy, anti-replay or post-compromise security; the
  KEM is performed to recipients' static keys. A v3 format for these is deferred.
- No web of trust, revocation/expiry policy, multiple-signer policy, smartcard,
  Argon2 S2K, OpenPGP AEAD/SEIPD v2 or RFC 9980 post-quantum OpenPGP.
- SSH Ed25519 recipients, age files and OpenPGP messages are **classical-only** and are
  not Sable hybrid containers; age and OpenPGP files carry no Sable signature.
- TPM support seals a passphrase at rest (hardware possession only); no user-presence/
  biometric/PCR policy, no hardware-backed Sable keys, KMS/HSM or ssh-agent.
- Recovery shares are an offline N-of-K aid for a forgotten passphrase; they require
  the `.sdrk` file and k shares, have no verifier or cheating detection inside the
  shares, no refresh/revocation, and are not an escrow service.
- No code signing or notarization; no reliable 80%-of-age performance target; no
  production-hardened GUI; no formal security proof.
- Single maintainer; no independent audit yet (the reason for this application).

See [SECURITY](../SECURITY.en.md) and [THREAT_MODEL](THREAT_MODEL.en.md) for the full
non-claims.

## 12. Why are you, and your team members, the right people to work on this project?

I am **Edipcm-hash**, the project's creator, maintainer and sole developer. I have
designed and implemented Sable since v0.1 (37 tagged releases up to v2.6.0), including
the hybrid X25519 + ML-KEM-768 container, the hybrid Ed25519 + ML-DSA-65 signature
format, Argon2id identity sealing, TPM-sealed passphrases, the in-repo GF(256) threshold
recovery scheme, the age/OpenPGP bridges, and the release engineering (reproducible
builds, SBOM, SLSA provenance, multi-platform packages). I wrote and maintain the
format, architecture, threat-model and compatibility documentation, and I run the test
and interop suites. I am not employed by OTF and have no prior OTF funding.

What I can commit to an audit engagement: a pinned audit target, reproducible builds and
test instructions, timely answers and build support, fixes for findings with clear
severity handling, a retest, and publication of the report after a responsible
disclosure period. I have no formal cryptography research affiliation; the project's
limitations are documented explicitly rather than defended, and an independent review is
the missing piece before Sable can be recommended for wider use by at-risk
communities. I am comfortable with auditors challenging design choices and with
publishing findings that may require substantial changes.

## 13. Declaration

- The project is open source under MIT OR Apache-2.0; the audit target, source and
  documentation can be made available to OTF and its partner immediately.
- I consent to OTF sharing the application with its Security Lab partner and to
  publishing the audit report after the responsible disclosure period.
- Sable is **Beta / Experimental**; neither this application nor the project claims
  independent audit, production readiness, FIPS/ACVP certification or fitness for any
  particular high-risk deployment.

---

*Prepared from the Sable repository at commit `03e8a29` (v2.6.0). Personal profile
fields (name, contact email, location) are taken from the OTF applicant profile; the
project content above contains no personal data beyond the public maintainer handle.*

---

## Submission record

- **Submitted:** 28 December 2026 via the OTF Apply Security Lab form
  (https://apply.opentech.fund/security-lab/).
- **OTF Apply submission:** 24991 — https://apply.opentech.fund/apply/submissions/24991/.
  The confirmation page reported that a confirmation e-mail was sent to the account
  address. Viewing the submission later requires OTF account two-factor authentication,
  which had not been set up at submission time.
- **Profile fields used:** name `Edipcm-hash` (pseudonym), pronouns `Prefer not to say`,
  primary e-mail = the OTF account address, secondary e-mail left blank, technical
  contact = the same account address.
- **Selections:** audit for "My own project"; the project has not received OTF support
  before; no specific Security Lab vendor requested; available to coordinate directly
  with the vendor (yes); timeline flexible, ideally concluding within four months of
  kickoff.
- **Acknowledgements:** OTF Terms and Privacy policy; open licensing of intellectual
  property created with support; OTF does not engage in NDAs. The public-safety-audit
  information checkbox was left unchecked (not applicable).
- **AI-assisted tools disclosure (question 17, as submitted):**

> Yes. AI-assisted tools are used in both building Sable and preparing this application.
>
> Building the project: Sable is developed with AI coding agents (DeepSeek Harness;
> model: deepseek-flash) under the human maintainer's direction. The agents help write
> and edit source code, tests, documentation, interoperability and release scripts, and
> release/distribution automation. The maintainer sets requirements, reviews the
> outputs, runs the test/CI gates and approves each release. AI systems are not part of
> Sable's runtime, cryptography or product design claims. Main instruction themes given
> to the agent: "Develop Sable as a post-quantum hybrid file encryption CLI in Rust with
> hybrid X25519 + ML-KEM-768 encryption and Ed25519 + ML-DSA-65 signatures, a documented
> format and threat model, tests, reproducible builds and multi-platform release
> packaging"; "keep the Beta / Experimental label, never claim an independent audit, and
> document limitations honestly"; "harden passphrase/permission handling and add
> TPM-sealed passphrases and threshold recovery shares".
>
> This application: an AI assistant (DeepSeek Harness) drafted the answers from the
> project's public documentation at the maintainer's instruction; the maintainer
> directed the application, approved its submission, and is responsible for its content.
> No password or verification code was shared with the AI; the maintainer completed the
> OTF login directly. Prompts included: "Prepare and submit the OTF Security Lab audit
> application" and "fill the form".
