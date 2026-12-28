# Sable Wire Format — Versions 1 and 2

> [Türkçe](FORMAT.md) | **English**

> Status: v2.3.0 Beta / Experimental (Blue Beetle — Key Management & Interoperability Release) — wire v1/v2
> and identity v1/v2 are **unchanged since v2.0**; while Beta / Experimental is active the
> format may change with external feedback (see docs/COMPATIBILITY.en.md).
> All multi-byte integers are **little-endian** (unless explicitly stated otherwise).
> Sizes are in bytes. In this document, "MUST" means requirement and "SHOULD" means
> recommendation.

Formats: container (`.sdr`; v1 unsigned, v2 signed), secret identity file (`.sdrk`;
v1 encryption, v2 encryption+signature), encryption public key (`.sdrpub`) and sender
signing public key (`.sigpub`).

v2.0 Beta / Experimental (Terra — Distribution & ASCII Armor Release) changes nothing in
the container format: wire v1/v2, identity v1/v2 and every offset/size in this document
are byte-for-byte identical to v1.9. The **Format-Frozen** label is retired; future v2.x
releases may change the format while the Beta / Experimental label is active. No wire
change was made in v2.1–v2.3.0.

## 1. Public key text (`.sdrpub`)

Single-line ASCII text:

```text
sable-pub-v1:<hex>
```

- `<hex>`: lowercase hexadecimal representation of the 1216-byte combined public key
  (2432 hex characters).
- Combined public key = `x25519_pk (32 B) || ml_kem_768_ek (1184 B)`.
- The reader trims leading/trailing whitespace (including line endings); it does not accept
  whitespace in the body.
- The ML-KEM-768 encapsulation key is 1184 bytes and the X25519 public key is 32 bytes.
- The public key file is written once; by default `keygen` makes the extension of the
  `--out` file `.sdrpub` (e.g. `alice.sdrk` → `alice.sdrpub`).

### 1.1 Sender signing public key (`.sigpub`) — v0.2

```text
sable-sign-pub-v1:<hex>
```

- `<hex>`: lowercase hexadecimal representation of the 1984-byte combined signature
  verification key (3968 hex characters).
- Combined key = `ed25519_pk (32 B) || ml_dsa_65_pk (1952 B)`.
- Fingerprint = `SHA-256("sable/v1/signer-fingerprint" || ed25519_pk || ml_dsa_65_pk)`
  (32 B). The CLI `identity <file>` recognizes both public key types.
- By default, `keygen` derives the `.sigpub` path from the `.sdrpub` path
  (e.g. `alice.sdrpub` → `alice.sigpub`); this can be changed with `--signer-public-out`.
- This file does not by itself prove who owns the key; the fingerprint must be verified
  over a trusted channel.

Derived values:

```text
recipient_id = SHA-256("sable/v1/recipient-id" || x25519_pk || ml_kem_768_ek)[0..16]
fingerprint  = SHA-256("sable/v1/identity-fingerprint" || x25519_pk || ml_kem_768_ek)  (32 B)
```

`recipient_id` is 16 bytes and is used to match the recipient in `inspect` and in
wrappings; it is not sufficient on its own for a security decision. The full fingerprint
must be verified out of band.

## 2. Secret identity file (`.sdrk`)

Total length: **2498 bytes** in v1 (50 header + 2432 encrypted block + 16 GCM tag),
**2562 bytes** in v2 (50 header + 2496 encrypted block + 16 GCM tag).

### 2.1 Header (50 bytes)

| Offset | Size | Field | Value / note |
|---:|---:|---|---|
| 0 | 4 | magic | ASCII `SBLK` |
| 4 | 2 | version | 1 (encryption only) or 2 (encryption + signature) |
| 6 | 2 | KDF id | 1 = Argon2id |
| 8 | 2 | AEAD id | 1 = AES-256-GCM |
| 10 | 4 | `m_cost` | Argon2id memory cost, KiB |
| 14 | 4 | `t_cost` | Argon2id iteration count |
| 18 | 4 | `p_cost` | Argon2id parallelism degree |
| 22 | 16 | `salt` | random salt |
| 38 | 12 | `nonce` | AES-GCM nonce (random) |
| 50 | 2432 / 2496 | `ciphertext` | secret block 2432 B in v1, 2496 B in v2; + 16 B GCM tag |
| 2498 / 2562 | — | end | 2498 bytes in v1, 2562 bytes in v2 |

### 2.2 Key derivation and AEAD

```text
KDF input = ASCII "sable/v1/identity-file-aead-key" || password (UTF-8 bytes)
file_key  = Argon2id(version = 0x13, m_cost KiB, t_cost, p_cost,
                     password = KDF input, salt = salt, output = 32 B)
```

- `file_key` is the AES-256-GCM key.
- AAD = the 50 bytes of the header.
- AEAD nonce = `nonce` (12 B).
- v1 plaintext block = `identity_secret_v1 (2432 B)`:
  - `0..32`: X25519 secret key (32 B),
  - `32..2432`: ML-KEM-768 decapsulation key (2400 B, FIPS 203 encoding).
- v2 plaintext block = `identity_secret_v2 (2496 B)`:
  - `0..2432`: v1 body (X25519 secret + ML-KEM-768 DK),
  - `2432..2464`: Ed25519 secret seed (32 B),
  - `2464..2496`: ML-DSA-65 secret seed (32 B). The expanded ML-DSA secret key
    is derived from this seed with FIPS 204 `ML-DSA.KeyGen_internal(seed)`.
- Encrypted block = plaintext (2432 B in v1 / 2496 B in v2) || GCM tag (16 B).
- `keygen` generates new identities as v2. v1 identity files can be read; since they
  contain no signing key, they cannot be used with `--sign`.

### 2.3 Reader validations

- The total length must be exactly 2498 (v1) or 2562 (v2), according to the version.
- Magic must be `SBLK`, version 1 or 2, KDF 1, AEAD 1; anything else is an `Unsupported`
  error.
- Argon2id parameters must be within safe ranges: `m_cost` 8192..=262144 KiB,
  `t_cost` 1..=16, `p_cost` 1..=8 and `m_cost >= 8 * p_cost`. This prevents a malicious
  file from turning into a memory bomb.
- Any change in a structurally valid header or encrypted block (AEAD verification fails)
  yields an `Authentication` error, even if the password is correct. Structural
  violations such as magic, version, KDF/AEAD id, length or parameter range return
  `Format`/`Unsupported`.
- The password cannot be empty. The CLI requires at least 8 characters for key
  generation; the library enforces only the non-empty rule.

Default Argon2id parameters: `m_cost = 19456` KiB, `t_cost = 2`, `p_cost = 1`.
The CLI can change them with `--argon-mem-kib`, `--argon-t`, `--argon-p`.

## 3. Container (`.sdr`)

```text
+----------------------------------------------------------+
| Fixed header (39 bytes)                                  |
+----------------------------------------------------------+
| Recipient entry 1 (1196 bytes)                           |
| ...                                                      |
| Recipient entry N (1196 bytes)                           |
+----------------------------------------------------------+
| Chunk 0: u32 ct_len | u8 final flag | ct (ct_len bytes)  |
| Chunk 1 ...                                              |
+----------------------------------------------------------+
| [v2 only] Signature footer (5365 bytes)                  |
+----------------------------------------------------------+
```

v1 = **unsigned** container (no footer above). v2 = **signed** container; a fixed-length
signature footer comes immediately after the last chunk frame. In v2 the footer is
mandatory; in v1 a footer cannot be present.

### 3.1 Fixed header (39 bytes)

| Offset | Size | Field | Value / note |
|---:|---:|---|---|
| 0 | 4 | magic | ASCII `SBLE` |
| 4 | 2 | version | 1 (unsigned) or 2 (signed) |
| 6 | 2 | suite | 1 = X25519+ML-KEM-768 / HKDF-SHA-256 / AES-256-GCM |
| 8 | 4 | `chunk_size` | 65536 (v1 constant) |
| 12 | 8 | `nonce_prefix` | random |
| 20 | 1 | reserved | must be 0 |
| 21 | 2 | `recipient_count` | N, 1..=1024 |
| 23 | 16 | `file_id` | random |

Total = 39 bytes. The `recipient_count` field is at offset 21. The entire header is
`39 + 1196*N` bytes.

### 3.2 Recipient entry (1196 bytes)

| Offset within entry | Size | Field |
|---:|---:|---|
| 0 | 16 | `recipient_id` |
| 16 | 32 | `eph_x25519_pub` (ephemeral X25519 public key) |
| 48 | 1088 | `mlkem_ct` (ML-KEM-768 ciphertext) |
| 1136 | 12 | `wrap_nonce` (AES-GCM nonce) |
| 1148 | 48 | `wrapped_cek` (32 B encrypted CEK + 16 B GCM tag) |

Total = 1196 bytes.

### 3.3 Per-recipient CEK wrapping

The encryptor knows the recipient's public key as `x25519_pk || mlkem_ek`.

```text
eph_sk, eph_pk  = fresh X25519 key pair (for each recipient entry)
ss_x            = X25519(eph_sk, recipient_x25519_pk)     // 32 B; reject if non-contributory (all zeros)
(mlkem_ct, ss_ml) = ML-KEM-768.Encaps(recipient_mlkem_ek)  // ss_ml 32 B

IKM = ss_x || ss_ml || eph_pub(32) || mlkem_ct(1088)
      || recipient_x25519_pk(32) || recipient_mlkem_ek(1184)   // 2400 B total

info = "sable/v1/hkdf-hybrid-kem-to-kek" (v1)
       or "sable/v2/hkdf-hybrid-kem-to-kek" (v2)
KEK = HKDF-SHA-256(salt = file_id,
                   IKM = IKM,
                   info = info)[0..32]

wrap_nonce = random 12 B
wrap_aad   = fixed_header (39 B) || recipient_id (16 B) || eph_pub (32 B)
             || mlkem_ct (1088 B) || wrap_nonce (12 B)

wrapped_cek = AES-256-GCM(key = KEK, nonce = wrap_nonce,
                          plaintext = CEK (32 B), aad = wrap_aad)
              // 32 B ciphertext + 16 B tag = 48 B
```

`CEK` is 32 random bytes per file. Each recipient entry uses its own fresh ephemeral X25519
key and its own ML-KEM encapsulation. On the decryption side, the same formulas are
recomputed with the recipient's secret keys:

```text
ss_x  = X25519(recipient_x25519_sk, eph_pub)
ss_ml = ML-KEM-768.Decaps(recipient_mlkem_dk, mlkem_ct)
KEK   = as above
CEK   = AES-256-GCM.Open(KEK, wrap_nonce, wrapped_cek, aad = wrap_aad)
```

ML-KEM-768 decapsulation, following the implicit rejection behavior in FIPS 203, does not
return an "error"; a wrong ciphertext produces a fake shared secret and the wrapping AEAD
fails. Therefore a generic `Authentication` error is returned externally.

### 3.4 Chunks

Each chunk frame:

| Field | Size | Note |
|---|---:|---|
| `ct_len` | 4 | ciphertext + tag length; 16..=65552 |
| `final` | 1 | 0 = continue, 1 = final chunk |
| `ciphertext` | `ct_len` | AES-256-GCM output (including the 16 B tag) |

`i` = chunk counter starting from 0 (u32).

```text
nonce = nonce_prefix (8 B) || i (4 B, big-endian)
aad   = full_header (39 + 1196*N bytes)
        || ASCII "sable/v1/chunk" (v1) or "sable/v2/chunk" (v2)
        || i (4 B, big-endian)
        || final_flag (1 B: 0x00 or 0x01)

ciphertext = AES-256-GCM(key = CEK, nonce = nonce,
                         plaintext = chunk (<= 65536 B), aad = aad)
```

Rules:

- `ct_len >= 16` and `ct_len <= 65552` must hold; the plaintext length is `ct_len - 16`.
- Chunks with `final = 0` must have a plaintext length of **exactly 65536**.
- A `final = 1` chunk may have a plaintext length of 0..=65536. An empty file is a single
  final chunk (0-byte plaintext, `ct_len = 16`).
- In v1 there must be no further bytes in the stream after the `final = 1` chunk. In v2
  the signature footer must come immediately, and no further bytes may come after the
  footer.
- Counter overflow (2³² chunks) returns an error; in practice the file size limit is very
  large.
- Since the header is in each chunk's AAD, if the recipient list, `file_id`, parameters or
  wrappings are changed, chunk verification fails.
- Chunk order is bound by the counter in the nonce and AAD; chunks cannot be reordered,
  repeated or skipped.

The decryptor continues reading chunks until `final = 1` arrives. EOF before that point is
a format error; in v1, data after the final chunk is again a format error. In v2 the footer
is read after the final chunk and both signatures are verified; data after the footer is a
format error. If chunk authentication fails, an `Authentication` error is returned and that
chunk is not written to `output`. Since earlier chunks may already have been written, the
CLI uses a temporary file.

### 3.5 Reader bounds and error distinction

| Condition | Error |
|---|---|
| First 39 bytes cannot be read / magic differs | `Format` |
| Version other than 1/2, suite ≠ 1, chunk_size ≠ 65536 | `Unsupported` |
| Reserved byte ≠ 0, recipient count 0 or > 1024 | `Format` |
| Recipient entries missing | `Format` |
| Recipient does not match or wrapping AEAD fails | `Authentication` |
| Chunk frame truncated, length/flag/order rule violation, trailing data | `Format` |
| Chunk GCM tag fails | `Authentication` |
| Recipient identity collision (same identity twice) | `Key` error in the encryptor |
| v2 footer magic/version/suite invalid or footer truncated | `Format` / `Unsupported` |
| Public key or signature encoding in the v2 footer invalid | `Signature` |
| v2 Ed25519 or ML-DSA-65 signature failed to verify (both required) | `Signature` |

Error messages do not distinguish which recipient or which field failed. `inspect` reads
only the header; it informs the user that it performs no cryptographic verification.

### 3.6 v2 sender signature footer (5365 bytes)

It comes immediately after the final chunk frame. All fields are little-endian:

| Offset within footer | Size | Field |
|---:|---:|---|
| 0 | 4 | magic: ASCII `SBSL` |
| 4 | 2 | footer version = 1 |
| 6 | 2 | signature suite = 1 (Ed25519 + ML-DSA-65) |
| 8 | 32 | `ed25519_pk` |
| 40 | 1952 | `ml_dsa_65_pk` (FIPS 204 encoding) |
| 1992 | 64 | `ed25519_sig` |
| 2056 | 3309 | `ml_dsa_65_sig` |
| 5365 | — | end |

Signed digest:

```text
container_prefix = header (39 + 1196*N B) || all chunk frames (including the final chunk)
footer_prefix    = bytes 0..1992 of the footer (magic..ml_dsa_65_pk)
digest           = SHA-512( ASCII "sable/v2/signature" || container_prefix || footer_prefix )
```

- `digest` is 64 bytes. Ed25519 and ML-DSA-65 (pure, empty context) both sign the same
  64-byte digest; both signatures are mandatory and are verified independently. If either
  is invalid, the entire container is rejected (`Error::Signature`).
- The signature binds the entire encrypted container (header, recipient entries, all chunk
  frames) and the signature public keys. The footer's Ed25519/ML-DSA signature fields are
  outside footer_prefix; if they are modified, signature verification still fails.
- The footer is not included in AEAD AAD; its authenticity comes from signature
  verification. Therefore, in the `decrypt` flow, signature verification can occur after
  plaintext chunks have started being written; even on failure, partial plaintext may have
  been written to `output`. The CLI keeps output in a temporary file and publishes it only
  if the whole operation succeeds.
- The public key in the footer is self-contained; it is sufficient to verify that "a file
  was signed by a key." To establish who owns the key, the `.sigpub` fingerprint must be
  verified out of band or the expected key pinned with `--from <alice.sigpub>`.
- Signing: `encrypt_signed` (library) / `sable encrypt --sign <identity>` (CLI).
  In v0.2 there is a single signing public key/key pair per container.

### 3.1 ASCII armor

`sable encrypt --armor` wraps the same binary container in a UTF-8 text envelope:

```text
-----BEGIN SABLE MESSAGE-----
<Base64 of the container, 64 columns per line>
-----END SABLE MESSAGE-----
```

- The payload is the ordinary binary container described in this document; armor changes
  no header, footer, AAD or authentication rule.
- Base64 uses the standard alphabet with `=` padding; lines are 64 characters, the final
  line may be shorter. The begin/end markers are exact. Blank lines around the block and
  between Base64 lines are ignored; any other non-Base64 data is rejected.
- `decrypt`, `verify` and `inspect` detect the begin marker automatically and decode to a
  temporary binary file; `--armor` on `encrypt` is the only output switch.
- Armor is an encoding, not encryption or a signature. Its authenticity comes solely from
  the underlying container's AEAD and optional sender signature.

### 3.2 SSH Ed25519 recipient suite (suite 2, classical-only)

Suite id `2` (`SUITE_X25519_SSH_ED25519_AES256GCM`) is the explicit **classical-only**
recipient path selected by `sable encrypt -R <ssh-ed25519.pub>`. It contains **no
ML-KEM**; do not treat it as post-quantum recipient encryption. Versions 1 (unsigned)
and 2 (signed) are both allowed; the v2 sender signature is still Ed25519 + ML-DSA-65.

- Header and recipient entry sizes are unchanged. The header `suite` field MUST be `2`.
  In each entry, `mlkem_ct` (1088 bytes) MUST be all zero; the recipient marker has
  `x25519` = the converted Ed25519 public key and `mlkem_ek` = 1184 zero bytes.
  `recipient_id = SHA-256("sable/v1/recipient-id" || x25519 || 1184 zero bytes)`, the
  same function as suite 1.
- `ephemeral_pub` is a fresh X25519 public key; `shared_x = X25519(ephemeral_secret,
  recipient_x25519)` (reject non-contributory). There is no ML-KEM shared secret.
- `IKM = shared_x || ephemeral_pub || recipient_x25519` (32 + 32 + 32 bytes).
  `KEK = HKDF-SHA-256(salt=file_id, IKM, info="sable/v1/hkdf-x25519-ssh-to-kek")` for
  container version 1 and `"sable/v2/hkdf-x25519-ssh-to-kek"` for version 2.
  The CEK wrap (AES-256-GCM, nonce `wrap_nonce`, AAD `wrap_aad`) and chunked payload are
  exactly as suite 1; the zero `mlkem_ct` bytes are included in the wrap AAD.
- The private side converts the Ed25519 seed with `ed25519-dalek`'s X25519 scalar
  contract; `ssh-key` parses OpenSSH Ed25519 public/private keys. RSA/ECDSA keys and
  SSH certificates are rejected. Sable and SSH recipients cannot be mixed in one
  container.
- **Security:** recipient confidentiality is classical X25519 only. It does not
  survive a quantum break of X25519 and has no forward secrecy. See
  [SSH_KEYS](SSH_KEYS.en.md).

## 4. Versioning and extensibility

- The `version` and `suite` fields are separate. Version 1 (unsigned) and version 2
  (signed) accept suite 1 (hybrid X25519 + ML-KEM-768) or suite 2 (classical X25519-SSH).
  Unknown values are not silently interpreted; they are rejected.
- A new primitive or parameter set requires a new suite id. Keeping old files readable is
  a goal, but is not guaranteed while the Beta / Experimental label is active.
- `file_id` and `nonce_prefix` in the header are random; files are encrypted with
  independent keys.
- The `"sable/v1/..."` and `"sable/v2/..."` domain names in AADs are for domain
  separation; v1 and v2 use different HKDF info and chunk AAD domain names.

## 5. Test vector status

Committed deterministic container KATs exist (`tests/known_answer.rs`, 3 golden
digests). NIST ACVP internal-projection vectors cover 115 ML-KEM-768/ML-DSA-65 cases
(`tests/acvp.rs`, `tests/vectors/`). Since v1.2, independent primitive vectors are
also tested (`tests/primitive_vectors.rs`): RFC 5869 HKDF-SHA-256, RFC 7748 X25519,
RFC 8032 Ed25519, RFC 9106 Argon2id and NIST AES-256-GCM. Since v1.2 the fuzz suite
also includes a `valid_structural` target (length-changing structural mutations) with
a committed seed corpus (`fuzz/corpus_seed/`); the container format itself is
unchanged. Official ACVP validation / FIPS certification remains out of scope.
