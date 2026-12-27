# Sable GUI prototype

> [Türkçe](GUI_PROTOTYPE.md) | **English**

**Status:** prototype, 27 December 2026. **Format-Frozen, Unaudited** — no
independent audit, no external UX/security review, not for production or real secrets.

`scripts/sable_gui.py` is a small Tkinter desktop prototype for the existing Sable
CLI. It does not implement new cryptography or a second code path; it builds argument
lists and runs a chosen Sable binary with `subprocess` (no shell).

## What it offers

- **Key generation:** chooses a `.sdrk` path, asks for a passphrase (masked), runs
  `sable keygen --out <key> --passphrase-file <temporary file>`. The matching
  `.sdrpub` is produced by the CLI.
- **Encrypt:** input file, recipient `.sdrpub`, output `.sdr`; runs
  `sable encrypt <input> --to <pubkey> --output <output>` (unsigned v2 container).
- **Decrypt:** `.sdr`, `.sdrk`, passphrase and output; runs `sable decrypt` with the
  key and passphrase file.
- **Verify:** checks a v2 container signature with `sable verify`; optionally passes
  `--from <sigpub>` to require the expected signer.
- A read-only output pane shows the command with `<binary>` substituted and the CLI
  stdout/stderr. Passphrases are never placed on the command line or in the log.

## Run and self-test

```powershell
python scripts/sable_gui.py --binary target/repro-a/release/sable.exe
python scripts/sable_gui.py --self-test
```

The prototype needs Python 3 with Tkinter; the release binary is external. It is not
included in release ZIPs or an installer and has no code signing.

## Security limits

- The passphrase is written to a short-lived private file (`mkstemp`; mode 0600 on
  POSIX, current-user-only ACL via `icacls` on Windows) and unlinked in a `finally`
  block. Unlinking is not secure erasure; disk remnants, snapshots or backups are
  outside its control. It does not use a clipboard or command-line arguments for
  passphrases.
- The GUI shells out to the CLI, so it inherits the CLI's format, buffer, key and
  threat-model limits; it adds no memory locking, hardware-key, KMS/HSM, keychain or
  TPM integration.
- Encrypt is intentionally unsigned in this prototype. Sender assurance requires the
  CLI `--sign` path and trusted `.sigpub`; the GUI does not manage the local trust
  store.
- It does not prevent choosing an existing output path; the CLI's own overwrite rules
  apply (the GUI does not pass `--force`).
- The UI is a prototype: no localisation switch beyond Turkish labels, no progress
  bar or cancellation, no accessibility review and no automated UI tests. The
  self-test only checks Tkinter import and fixed command prefixes; an offscreen
  instantiation check was run once during development.

See also: [README](../README.md), [KEY_MANAGEMENT](KEY_MANAGEMENT.en.md),
[THREAT_MODEL](THREAT_MODEL.en.md), [v3 decision](V3_DECISION.en.md).
