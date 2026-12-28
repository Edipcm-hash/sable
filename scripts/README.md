# Scripts

> **English** | [Türkçe](README.tr.md)

Helper scripts for validation, packaging and operations. They are not an audit
and do not replace the Rust tests. Run them from the repository root with Python 3.

| Script | Purpose |
|---|---|
| `build.ps1` | Windows development helper: sets local `dlltool`/PATH/temp and runs Cargo |
| `test_me.py` | Black-box Test Me v11 smoke: 86 checks against a release binary |
| `check_age_testkit.py` | C2SP/CCTV age testkit runner; downloads the pinned testkit tarball |
| `check_openpgp_interop.py` | GnuPG 2.4.9 OpenPGP encrypt/decrypt, signing (detached/clearsigned/inline/signed+encrypted) and verify interop checks |
| `check_tpm.py` | Local TPM 2.0 seal/unseal and passphrase-rotation check |
| `check_docs.py` | Local Markdown links, version/Test Me counts, support tables and README hash claim |
| `trust_store.py` | Validate, export or import the local signer trust store; `--self-test` |
| `interop_age.py` | Assisted single-file Sable ↔ age 1.4 conversion; not native compatibility |
| `bench_age.py` | Reproducible Sable vs age 1.4 CLI benchmark |
| `bench_memory.py` | Bounded-memory (Job Object / RLIMIT_AS) and POSIX cold-cache CLI check |
| `bench_pqfe.py` | Reproducible passphrase-container pqfe 1.7.x CLI benchmark |
| `bench_v21.py` | v2.1 hybrid vs SSH classical, unsigned vs signed CLI probe (needs `ssh-keygen`) |
| `sable_gui.py` | Tkinter prototype for keygen/encrypt/decrypt/verify; not audited |
| `check_formal.py` | Z3 model-level framing/domain checks; needs `z3-solver` |
| `generate_sbom.py` | Generate `sbom.cdx.json` from Cargo metadata |
| `validate_sbom.py` | Structural and optional CycloneDX JSON-Schema validation |
| `check_reproducible.py` | Compare two controlled release builds; optional bundle check |
| `package_release.py` | Build the release ZIP, manifest and `SHA256SUMS` |
| `make_demo.py` | Regenerate the README demo GIF from the illustrative terminal flow |

Common commands:

```powershell
python scripts/test_me.py --binary target/release/sable.exe
python scripts/check_age_testkit.py --binary target/release/sable.exe
python scripts/check_openpgp_interop.py --sable target/release/sable.exe --gpg gpg
python scripts/check_tpm.py --sable target/release/sable.exe
python scripts/check_docs.py
python scripts/trust_store.py --self-test
python scripts/interop_age.py --help
python scripts/bench_age.py --help
python scripts/bench_memory.py --help
python scripts/bench_pqfe.py --help
python scripts/bench_v21.py --help
python scripts/check_reproducible.py --offline
python scripts/validate_sbom.py --sbom sbom.cdx.json
python scripts/make_demo.py
```

Notes:

- `interop_age.py` and `bench_age.py` need external Sable/age binaries and are not
  run in CI. They may write temporary plaintext/keys under a private directory they
  clean up; use `--temp-dir` / `--work-dir` and `--keep` deliberately.
- `trust_store.py` only handles fingerprints and labels, never private keys.
- `check_age_testkit.py` and `check_openpgp_interop.py` run in main CI;
  `check_tpm.py` needs a local TPM 2.0 and is not part of hosted CI.
- Release artifacts, signing status and reproducibility limits are in
  [docs/RELEASE_PROCESS.en.md](../docs/RELEASE_PROCESS.en.md).
- `build.ps1` contains machine-specific paths from the development environment (for
  example the Android NDK LLVM tools); on another machine use plain `cargo` or set
  `SABLE_LLVM_BIN`.
