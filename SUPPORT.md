# Support

> **English** | [Türkçe](SUPPORT.tr.md)

Sable is a small, maintenance-mode open-source project. Support is best effort and
there is no SLA, paid support or emergency response.

## Where to ask

- **Bug or documentation correction:** open an issue with the bug/feature template.
- **Security vulnerability:** do not open a public issue. Use
  [GitHub private vulnerability reporting](https://github.com/Edipcm-hash/sable/security/advisories/new);
  see [SECURITY.en.md](SECURITY.en.md).
- **Usage or evaluation question:** read [README.md](README.md),
  [Test Me](docs/TEST_ME.en.md), [Key management](docs/KEY_MANAGEMENT.en.md) and
  [Troubleshooting / threat model](docs/THREAT_MODEL.en.md) first; then open an issue
  if something is still unclear.

## Before opening an issue

Include:

- `sable --version` and the platform;
- the exact command and expected/actual result;
- relevant stderr or `--json` output, with paths/personal data removed;
- whether the input is synthetic test data.

Never paste real keys, passphrases, plaintext or production files.

Run the local checks if you can:

```powershell
python scripts/test_me.py --binary target/release/sable.exe
python scripts/check_docs.py
```

## Supported versions and limits

- Latest release: v2.3.0 Beta / Experimental (Blue Beetle — Key Management & Interoperability Release).
- Security fixes target the latest release only; older tags stay frozen as historical
  releases.
- There is no independent security audit, no production support contract, and no
  guarantee that a report will be answered within a particular time.
- v3 and the features listed as not delivered in
  [docs/ROADMAP_NEXT.en.md](docs/ROADMAP_NEXT.en.md) are not supported today.
