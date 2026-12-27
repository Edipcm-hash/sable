# Scripts

> **English** | [Türkçe](README.tr.md)

Helper scripts for validation, packaging and operations. They are not an audit
and do not replace the Rust tests. Run them from the repository root with Python 3.

| Script | Purpose |
|---|---|
| `build.ps1` | Windows development helper: sets local `dlltool`/PATH/temp and runs Cargo |
| `test_me.py` | Black-box Test Me v11 smoke: 86 checks against a release binary |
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

Common commands:

```powershell
python scripts/test_me.py --binary target/release/sable.exe
python scripts/check_docs.py
python scripts/trust_store.py --self-test
python scripts/interop_age.py --help
python scripts/bench_age.py --help
python scripts/bench_memory.py --help
python scripts/bench_pqfe.py --help
python scripts/bench_v21.py --help
python scripts/check_reproducible.py --offline
python scripts/validate_sbom.py --sbom sbom.cdx.json
```

Notes:

- `interop_age.py` and `bench_age.py` need external Sable/age binaries and are not
  run in CI. They may write temporary plaintext/keys under a private directory they
  clean up; use `--temp-dir` / `--work-dir` and `--keep` deliberately.
- `trust_store.py` only handles fingerprints and labels, never private keys.
- Release artifacts, signing status and reproducibility limits are in
  [docs/RELEASE_PROCESS.en.md](../docs/RELEASE_PROCESS.en.md).
- `build.ps1` contains machine-specific paths from the development environment (for
  example the Android NDK LLVM tools); on another machine use plain `cargo` or set
  `SABLE_LLVM_BIN`.
