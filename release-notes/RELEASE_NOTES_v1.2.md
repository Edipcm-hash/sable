# Sable v1.2 Stable Untested (Buttercup — Güvenlik Güncellemesi) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v1.2.en.md)

**Tarih:** 22 Aralık 2026
**Etiket:** `v1.2.0`
**Cargo sürümü:** `1.2.0`
**Durum:** **Stable Untested — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**

v1.0'daki biçim/API/JSON dondurmasını koruyan güvenlik sertleştirme sürümü. Tel biçimi
v1/v2, kimlik v1/v2 ve konteyner biçimi değişmedi. CLI'a `decrypt --json` /
`--require-signature`, sabit zamanlı karşılaştırmalar, passphrase-file sertleştirmesi
ve uyarılar eklendi; bağımsız primitif vektörleri ve bağımlılık politikası
sertleştirmesi yapıldı.

**Takma ad:** **Buttercup** (The Powerpuff Girls) — **Güvenlik Güncellemesi**. Takma ad
hayran seçimidir; Cartoon Network/Warner Bros. Discovery ile ortaklık veya onay ima
etmez. Önceki sürüm adları ve etiketleri korunur.

## 0. Genel bakış

- **CLI sertleştirmesi:** Unix'te passphrase-file izin denetimi ve UTF-8 BOM kırpma,
  imzasız `encrypt` uyarısı, `decrypt --json` + `--require-signature`, sabit zamanlı
  parola teyidi ve `--from` karşılaştırmaları, rastgele `--force` yedek adları,
  decrypt `BufWriter` kopyasının kaldırılması, OWASP eşiğinin altındaki Argon2
  parametreleri için uyarılar.
- **Bağımsız primitif vektörleri:** RFC 5869 HKDF-SHA-256, RFC 7748 X25519, RFC 8032
  Ed25519, RFC 9106 Argon2id ve NIST AES-256-GCM vektörleri; ayrıca truncation
  matrisi ve guard testleri.
- **Bağımlılık politikası sertleştirmesi:** `deny.toml` yanked/unmaintained/unsound/
  multiple-versions politikaları, SBOM bileşen SHA-256 hash'leri, CI `--locked`,
  `fuzz/deny.toml`, release profilinde `overflow-checks = true`.
- **Dokümantasyon düzeltmeleri:** FORMAT durum/test vektörü bölümü, README bellek
  hijyeni kapsamı, altı prob ifadesi, eski sayılar ve betimler.

## 1. Güvenlik düzeltmeleri (B-001..B-063 bulguları)

Aşağıdaki bulgular v1.2'de ele alındı:

- **B-001** — `--passphrase-file` Unix izin denetimi eklendi: grup/diğer tarafından
  okunabilen dosyalar reddedilir. Windows ACL kısmı yapılmadı ve değişmeyen sınır
  olarak kalır.
- **B-002** — Bağımsız primitif vektörleri: `tests/primitive_vectors.rs` (RFC 5869
  HKDF-SHA-256, RFC 7748 X25519, RFC 8032 Ed25519, RFC 9106 Argon2id, NIST
  AES-256-GCM).
- **B-004 / B-014** — ml-kem 0.3.8'e yükseltildi (stable `kem` 0.3.0; pre-release
  bağımlılık kaldırıldı). Advisory'ler kilitli sürümü etkilemiyordu; bağımsız denetim
  hâlâ yok.
- **B-005 (kısmi)** — Anahtar dosyası izinleri: Unix 0600 zaten uygulanıyordu;
  Windows ACL sertleştirmesi değişmeyen sınır olarak kalır.
- **B-006** — `decrypt --json` ve `decrypt --require-signature` eklendi.
- **B-008** — FORMAT durum bloğu ve §5 test vektörü bölümü düzeltildi.
- **B-009** — README "no *guaranteed* memory locking" düzeltmesi.
- **B-010** — THREAT_MODEL'e A7 aktörü (çok kiracılı sunucu / bulut sağlayıcısı)
  eklendi.
- **B-012** — Truncation matrisi testi eklendi (`tests/truncation_matrix.rs`).
- **B-013** — Argon2 parametre sınırları ve `MAX_RECIPIENTS` guard testleri eklendi
  (`tests/guards.rs`).
- **B-016 / B-017 / B-059 / B-063** — `deny.toml` sertleştirildi: `yanked = "deny"`,
  `unmaintained`/`unsound` açık, `multiple-versions = "deny"` (meşru ikilemeler skip
  listesinde), macOS hedefi eklendi; CI build/test adımları `--locked` kullanıyor.
- **B-018** — SBOM bileşen SHA-256 hash'leri (`scripts/generate_sbom.py`,
  `scripts/validate_sbom.py`).
- **B-019 (kısmi)** — `inspect --json` sözleşmesi donuk kaldı (değişmedi); otomasyon
  için bunun yerine yeni `decrypt --json` alan kümesi eklendi.
- **B-020** — `encrypt` `--sign`'sız çalıştığında stderr uyarısı.
- **B-021** — `keygen`, OWASP eşiğinin altındaki Argon2id parametrelerinde uyarıyor.
- **B-025** — `decrypt` artık düz metni ara `BufWriter` üzerinden kopyalamıyor.
- **B-028** — Release profilinde `overflow-checks = true`.
- **B-030** — `--force` yedek dosya adı artık rastgele (`OsRng`).
- **B-034** — Parola teyit karşılaştırması sabit zamanlı (`subtle`).
- **B-037** — SIDE_CHANNEL x25519 Left/Right tablosu düzeltildi.
- **B-042 / B-043** — `decrypt --from` karşılaştırması sabit zamanlı; uyuşmazlık
  hatası artık parmak izi basmıyor.
- **B-045** — `--passphrase-file` girdisinden UTF-8 BOM kırpılıyor.
- **B-046 / B-047** — `encrypt --force` ve geçici dosya temizliği CLI testleri.
- **B-050** — README "derleme zamanı kontrollü" kapsamı netleştirildi (yalnızca
  AES-256 ve SHA-256/SHA-512 çekirdekleri; HMAC/HKDF/GHASH/Polyval crate `zeroize`
  özellikleriyle).
- **B-051..B-058** — Dokümantasyon eşitlemeleri: altı prob, eski sürüm ifadeleri,
  43→55 kontrol, `--force` betimi, `--passphrase-file` kapsamı, anahtar ikamesi
  tehdidi, geçici silme notu.
- **B-060** — `fuzz/deny.toml` ve `fuzz.yml` içinde cargo-deny adımı.

## 2. CLI sertleştirmesi

- `--passphrase-file <DOSYA>` `keygen`, `decrypt` ve `encrypt --sign` komutlarında
  kabul edilir (şifreleme tarafında yalnızca `--sign` ile kullanılır). Sondaki satır
  sonları ve UTF-8 BOM kırpılır. Unix'te dosya izinleri denetlenir ve grup/diğer
  erişimi reddedilir; Windows ACL denetimi yoktur.
- `--sign`'sız `encrypt`, otomasyonun kimlik doğrulamasız bir konteynerle
  şaşırmaması için stderr'e "imzasız konteyner" uyarısı yazar.
- `decrypt --json` başarıda yalnızca stdout'a JSON nesnesi yazar: `format_version`
  (1 veya 2), `signature_verified` (v1'de her zaman `false`), `signer_fingerprint_hex`
  (64 hex karakterli string veya v1'de `null`) ve `signer_pinned` (yalnızca `--from`
  ile `true`). Başarısızlıkta çıkış kodu sıfır dışıdır, açıklama stderr'e yazılır ve
  stdout boş kalır. Bkz. [docs/JSON_CONTRACT.md](../docs/JSON_CONTRACT.md).
- `decrypt --require-signature` imzasız v1 konteynerleri çözümden önce reddeder.
- Parola teyit karşılaştırması (`keygen`/decrypt) ve `--from` parmak izi
  karşılaştırması artık sabit zamanlıdır (`subtle`); `--from` uyuşmazlık hatası artık
  parmak izi basmıyor.
- `--force` mevcut çıktıyı rastgele bir yedek ada taşır (`OsRng`, PID tabanlı değil)
  ve yeni çıktının yayımlanması başarısız olursa geri yükler.
- `decrypt` düz metni ara `BufWriter` kopyası olmadan doğrudan geçici çıktı dosyasına
  yazar.
- `keygen` seçilen Argon2id parametreleri OWASP asgarisinin altındaysa uyarır.

## 3. Testler

- Yeni `tests/primitive_vectors.rs`: RFC 5869 HKDF-SHA-256, RFC 7748 X25519, RFC 8032
  Ed25519, RFC 9106 Argon2id ve NIST AES-256-GCM vektörleri.
- Yeni `tests/truncation_matrix.rs` (truncation matrisi) ve `tests/guards.rs` (Argon2
  parametre sınırları ve `MAX_RECIPIENTS` guard'ları).
- `tests/cli.rs` ve `tests/json_contract.rs` genişletildi.
- Test sayıları: **Windows'ta 57, Unix'te 59 Rust testi**.

## 4. Tedarik zinciri

- `deny.toml`: `yanked = "deny"`; `unmaintained` ve `unsound` açık;
  `multiple-versions = "deny"` (meşru ikilemeler skip listesinde); macOS hedefi
  eklendi.
- SBOM bileşenlerine SHA-256 hash'leri eklendi
  ([scripts/generate_sbom.py](../scripts/generate_sbom.py),
  [scripts/validate_sbom.py](../scripts/validate_sbom.py)).
- CI build/test adımları `--locked` kullanıyor; fuzz workspace'ini kapsayan yeni
  `fuzz/deny.toml` ve `fuzz.yml` içinde cargo-deny adımı.
- `ml-kem` 0.3.8'e yükseltildi (stable `kem` 0.3.0; pre-release bağımlılık kaldırıldı).
- Release profili: `overflow-checks = true`.

## 5. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Sable Rust testleri | **Windows'ta 57 / Unix'te 59** |
| Test Me v3 | **55 kontrol** (değişmedi) |
| ACVP | **115 vaka** (değişmedi) |
| Tekrarlanabilir binary | **72ee1f4119e23c73b4cef4c61740b6b49c254eb6d80e00bc91d96b720d9cc533** — **1.416.704 bayt** |
| CI | `--locked` build/test; audit, deny, reproducible, formal; cargo-deny'li çoklu-OS fuzz |

## 6. Bilinen sınırlar (değişmedi)

- **Windows ACL sertleştirmesi yok:** passphrase-file ve anahtar dosyası ACL
  denetimleri Windows'ta hâlâ yok; yalnızca Unix izin denetimleri var.
- **İleriye dönük gizlilik yok:** bugün kaydedilen konteynerler alıcının uzun vadeli
  anahtarı sonradan ele geçirilirse çözülebilir.
- **Replay/tazelik yok:** aynı imzalı konteyner tekrar oynatılabilir; nonce/zaman
  damgası protokolü yoktur.
- **Metadata açık:** dosya boyutu, alıcı sayısı ve alıcı kimlikleri gizlenmez.
- **PQ crate'leri denetlenmemiş:** `ml-kem`, `ml-dsa` (ve diğer RustCrypto
  bağımlılıkları) için bağımsız denetim yoktur.
- **Ed25519 doğrulaması değişken zamanlı (açık veri):** doğrulama probu açık imza
  geçerliliğini karşılaştırır, gizli anahtar farkı değildir; maskeleme/DPA
  dayanıklılığı uygulanmamıştır.
- v1.1'in kalan sınırları (dış denetim yok, kod imzası/SLSA yok, en iyi çaba bellek
  kilitleme, tam ACVP/FIPS sertifikasyonu yok) değişmedi.

## 7. Ertelenenler / yol haritası (v1.2'ye dahil değil)

- **B-003** — adlandırma değişikliği: kullanıcı v1.2'de "Stable Untested" adını
  korumayı istedi; öneri raporda duruyor.
- **B-007** — kütüphane düzeyinde imza-öncesi-yayın API'si.
- **B-011** — fuzz seed corpus'u ve yapısal mutasyon; v1.2'ye dahil değil.
- **B-015** — release artefakt imzalama.
- **B-019 (inspect kısmı)** — `inspect --json` sözleşmesi donuk ve değişmedi.
- **B-027** — hedged ML-DSA (API uygunluğu teyit edilemedi).
- **B-036** — zamanlama problarının CI'a alınması.
- **B-049** — Windows reproducible CI işi.
- **B-062** — osv-scanner.
- **Windows ACL sertleştirmesi** — B-001/B-005'in Windows kısmı.

## 8. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.md](README.md) / [release-notes/README.en.md](README.en.md)
- [CHANGELOG.md](../CHANGELOG.md) / [CHANGELOG.en.md](../CHANGELOG.en.md)
- [docs/FORMAT.md](../docs/FORMAT.md) / [English](../docs/FORMAT.en.md)
- [docs/JSON_CONTRACT.md](../docs/JSON_CONTRACT.md) / [English](../docs/JSON_CONTRACT.en.md)
- [docs/COMPATIBILITY.md](../docs/COMPATIBILITY.md) / [English](../docs/COMPATIBILITY.en.md)
- [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md) / [English](../docs/THREAT_MODEL.en.md)
- [docs/SIDE_CHANNEL.md](../docs/SIDE_CHANNEL.md) / [English](../docs/SIDE_CHANNEL.en.md)
- [SECURITY.md](../SECURITY.md) / [English](../SECURITY.en.md)

**Bu yazılım olduğu gibi sunulur; MIT OR Apache-2.0 koşullarıyla sağlanır.**
