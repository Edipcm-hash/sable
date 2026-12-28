# Side-channel probes and memory scope — v2.0 Beta / Experimental (Terra — Distribution & ASCII Armor Release)

> [Türkçe](SIDE_CHANNEL.md) | **English**

**Scope note:** this note records v2.0 measurements. No new side-channel
measurement was made for the v2.1–v2.3 features (SSH recipients, parallel streaming,
age/OpenPGP bridges, TPM-sealed passphrase).

This note explains the **exploratory DudeCT probes** in `examples/timing_probe.rs` and
the memory-hygiene scope of Sable v2.0. It is not a security audit, a constant-time
proof, a complete side-channel evaluation or a masking claim.

## 1. Probes

| Probe | Left class | Right class | Input pool |
|---|---|---|---:|
| `x25519_scalar_bit3` | random scalar with bit 3 clear | random scalar with bit 3 set | 50,000 |
| `mlkem_decapsulation_valid_vs_invalid` | valid ML-KEM-768 ciphertext | ciphertext with first bit flipped | 20,000 |
| `aes256gcm_tag_valid_vs_invalid` | valid AES-256-GCM tag | tag with first bit flipped | 20,000 |
| `ed25519_verify_valid_vs_invalid` | valid Ed25519 signature | signature with first bit flipped | 20,000 |
| `aes256gcm_key_bit` (v1.1) | fixed AES-256 key with first bit clear | same key with first bit set | 20,000 |
| `hkdf_sha256_ikm_bit` (v1.1) | fixed HKDF IKM with first bit clear | same IKM with first bit set | 20,000 |

Six probes exist in total. **v1.2 note:** the password-confirmation comparison
(`keygen`/decrypt) and the `decrypt --from` fingerprint comparison are now
constant-time (`subtle`), and ML-DSA-65 signing is now hedged (randomized), the
FIPS 204 default. This reduces timing-difference vectors but is not a full
side-channel evaluation.

Run:

```powershell
cargo run --release --offline --example timing_probe -- --filter x25519
cargo run --release --offline --example timing_probe -- --filter mlkem
cargo run --release --offline --example timing_probe -- --filter aes256gcm
cargo run --release --offline --example timing_probe -- --filter ed25519
cargo run --release --offline --example timing_probe -- --filter aes256gcm_key
cargo run --release --offline --example timing_probe -- --filter hkdf
```

## 2. Local observations (not proof)

Same Windows x64 GNU machine, release profile. The first four probes were observed in
earlier releases; the two new v1.1 probes were each run three times (`n` effective
samples, `t` max t-value, `tau` effect size):

| Probe | max t (3 runs) | tau (approx.) | n |
|---|---|---|---:|
| AES-256-GCM tag (vB-0.7) | +1.48 · +11.77 · +12.83 | 0.010 · 0.083 · 0.091 | ~0.020M |
| Ed25519 verify (vB-0.7) | +72.45 · −74.90 · −62.18 | ≈0.68–0.90 | ~0.007–0.008M |
| AES-256-GCM key bit (v1.1) | −0.78 · +0.28 · −0.29 | ≈0.002–0.006 | ~0.020M |
| HKDF-SHA-256 IKM bit (v1.1) | +1.18 · +0.07 · +1.45 | ≈0.0005–0.010 | ~0.020M |

Interpretation:

- The **Ed25519** and **AES-GCM tag** probes compare public signature/tag validity, not
  secret-key differences; their larger or run-varying t-values are not by themselves a
  secret leak. They still merit review if verification latency is in the threat model.
- The new **AES key-bit** and **HKDF IKM-bit** probes compare secret-dependent keys with
  all other inputs fixed. In these three local runs their |t| stayed below 1.5; this is
  **not** a constant-time proof. DudeCT depends on machine, scheduler, frequency and
  sample count.
- No probe has a statistical power guarantee; a small t is not safety proof and a large
  t is not vulnerability proof.

## 3. Memory scope in v1.3

- **Locked best-effort memory:** transient chunk plaintext and identity-secret
  serialization use `LockedBuffer`; CEK/KEK, `shared_x`, `shared_ml` and the HKDF IKM
  buffer use `LockedKey`. Locking is best-effort (`VirtualLock`/`mlock`) and zeroization
  still applies if the OS refuses it.
- **Explicitly zeroized:** Argon2id working blocks are caller-owned `Vec<Block>` and
  cleared on success/error. AES round keys, SHA-256/SHA-512 cores, HMAC/HKDF state and
  GHASH/Polyval state are wired to `zeroize` features of their crates. The x86/x86_64
  GHASH/Polyval backends zeroize on drop; the upstream aarch64 PMULL backend does not
  yet implement this, so no portable aarch64 guarantee is made.
- **Not locked / not guaranteed:** long-lived `Identity`/signing keys, Argon2id blocks,
  OS copies (swap, hibernation, dumps, page copies), allocator/compiler copies, and
  copies made outside Sable. "Dependency copies" cannot be absolutely guaranteed by a
  safe-Rust library.
- **v1.2:** the decrypt CLI writes plaintext directly to the temporary output file
  without an intermediate `BufWriter` copy.
- **Masking:** v1.3 does **not** implement side-channel masking of AES-GCM, GHASH,
  HKDF/HMAC, X25519, ML-KEM or ML-DSA. No masking or DPA resistance claim is made.

## 4. Limits and next steps

- Results are limited to one machine, one compiler, release profile and short probe
  durations; noise and CPU frequency affect run-to-run variation.
- The probes now also run in an indicative `timing-probes` CI job (six dudect probes,
  ubuntu, 300 s each, continue-on-error). That job runs in a noisy shared environment;
  its numbers are indicative only and are not evidence of constant-time behavior.
  Locally the probes remain optional under `examples/`. Test Me level L4 describes
  how to report them.
- A stronger evaluation needs fixed hardware with longer/multiple measurements, the
  distribution of t-values, constant-time code review, masking-requirement analysis,
  masked implementations and independent expert assessment. Those are not present in
  v1.2.
