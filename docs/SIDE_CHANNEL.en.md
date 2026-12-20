# Side-channel probes — vB-0.7 Beta

> [Türkçe](SIDE_CHANNEL.md) | **English**

This note explains the **exploratory DudeCT probes** in `examples/timing_probe.rs` for
the cryptographic building blocks Sable uses. It is not a security audit, a
constant-time proof or a side-channel evaluation.

## 1. Probes

| Probe | Left class | Right class | Input pool |
|---|---|---|---:|
| `x25519_scalar_bit3` | random scalar with bit 3 set | random scalar with bit 3 clear | 50,000 |
| `mlkem_decapsulation_valid_vs_invalid` | valid ML-KEM-768 ciphertext | ciphertext with first bit flipped | 20,000 |
| `aes256gcm_tag_valid_vs_invalid` (vB-0.7) | valid AES-256-GCM tag | tag with first bit flipped | 20,000 |
| `ed25519_verify_valid_vs_invalid` (vB-0.7) | valid Ed25519 signature | signature with first bit flipped | 20,000 |

Run:

```powershell
cargo run --release --offline --example timing_probe -- --filter x25519
cargo run --release --offline --example timing_probe -- --filter mlkem
cargo run --release --offline --example timing_probe -- --filter aes256gcm
cargo run --release --offline --example timing_probe -- --filter ed25519
```

## 2. vB-0.7 local observation (not proof)

On the same Windows x64 GNU machine, release profile, the two new probes were run three
times (`n` samples, `t` max t-value, `tau` effect size):

| Probe | max t (3 runs) | tau (approx.) | n |
|---|---|---|---:|
| AES-256-GCM tag | +1.48 · +11.77 · +12.83 | 0.010 · 0.083 · 0.091 | ~0.020M |
| Ed25519 verify | +72.45 · −74.90 · −62.18 | ≈0.68–0.90 | ~0.007–0.008M |

These numbers apply only to this machine and build. Interpretation:

- The **Ed25519 probe** compares a valid/invalid signature; the signature and message
  are **public data**, not secret keys. The observed difference may come from the
  validity-result error path or invalid-signature decoding; it is not by itself a
  secret-key leak. It would still need review if verification latency is in the threat
  model.
- The **AES-GCM probe** also compares a valid/invalid **public** tag; results varied
  between runs (small on the first run, higher t on the next two). This shows that a
  single measurement is not a constant-time proof; the verification path and result
  branch merit review, but this is not a secret-bearing input difference.
- A larger |t| is **not by itself** a security vulnerability or leak proof. A small t
  does not prove safety either. DudeCT looks for a statistical difference in the
  measured environment; power/EM channels, cache, speculative execution and OS effects
  are outside its scope.
- These probes **must not be used for constant-time claims**. There is no independent
  measurement, other hardware/software or expert review.

## 3. Memory scope

No new memory claim was added in vB-0.7: short-lived chunk plaintext/identity
serialization uses `LockedBuffer`, transient CEK/KEK uses `LockedKey`; locking is
best-effort. Long-lived `Identity`/signing keys, Argon2id working memory,
`shared_x`/`shared_ml`/`ikm` intermediates and dependency copies are not locked.
Constant-time behavior and memory zeroization are separate concepts; this note proves
neither.

## 4. Limits and next steps

- Results are limited to one machine, one compiler, release profile and short probe
  durations; noise and CPU frequency affect run-to-run variation.
- These probes do not run in CI; they are optional under `examples/`. Test Me level L4
  describes how to report them.
- A stronger evaluation needs fixed hardware with longer/multiple measurements, the
  distribution of t-values, constant-time code review, masking-requirement analysis
  and independent expert assessment. None of these has been done.
