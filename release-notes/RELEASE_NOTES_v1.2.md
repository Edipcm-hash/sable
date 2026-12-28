# Sable v1.2 Format-Frozen, Unaudited (Buttercup — Güvenlik Güncellemesi) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v1.2.en.md)

**Tarih:** 22 Aralık 2026
**Etiket:** `v1.2.0`
**Cargo sürümü:** `1.2.0`
**Durum:** **Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Buttercup** (The Powerpuff Girls) — **Güvenlik Güncellemesi**. Hayran
seçimi ad; Cartoon Network veya Warner Bros. Discovery ile ortaklık/onay ima etmez.

v1.0'daki biçim/API/JSON dondurmasını koruyan güvenlik sertleştirme sürümü. Tel biçimi
v1/v2, kimlik v1/v2 ve konteyner biçimi değişmedi. CLI'a `decrypt --json` /
`--require-signature`, sabit zamanlı karşılaştırmalar, passphrase-file sertleştirmesi
(artık Windows DACL denetimi dahil) ve uyarılar eklendi; kütüphaneye `decrypt_checked`
API'si ve hedged ML-DSA imzalama geldi; bağımsız primitif vektörleri, commit'li seed
corpus'lu yeni bir fuzz hedefi, yeni CI işleri, SSH ile imzalanan release artefaktları
ve bağımlılık politikası sertleştirmesi yapıldı.

**Adlandırma (B-003):** sürüm kimliği "Stable Untested"dan
**"Format-Frozen, Unaudited"** olarak değişti; `sable --version` artık
`sable 1.2.0 (Format-Frozen, Unaudited)` basıyor. Tarihsel "Stable Untested"
referansları (v1.0/v1.1 ve eski sürüm notları) korunur.

## 0. Genel bakış

- **CLI sertleştirmesi:** Unix'te passphrase-file izin denetimi ve UTF-8 BOM kırpma,
  imzasız `encrypt` uyarısı, `decrypt --json` + `--require-signature`, sabit zamanlı
  parola teyidi ve `--from` karşılaştırmaları, rastgele `--force` yedek adları,
  decrypt `BufWriter` kopyasının kaldırılması, OWASP eşiğinin altındaki Argon2
  parametreleri için uyarılar.
- **Adlandırma (B-003):** güncel kimlik "Format-Frozen, Unaudited"; `--version`
  "(Format-Frozen, Unaudited)" ekini taşıyor.
- **Kütüphane (B-007 / B-027):** yeni `decrypt_checked` API'si (düz metin yazılmadan
  önce imza doğrulanır; seekable girdi ister) — decrypt CLI bunu kullanıyor; hedged
  (rastgeleleştirilmiş) ML-DSA imzalama, FIPS 204 varsayılanı.
- **Windows ACL (B-001 / B-005 Windows kısmı):** `--passphrase-file` DACL denetimi
  (Everyone/Authenticated Users/Users/Guests erişimi reddedilir) ve `.sdrk`/geçici
  dosyaların owner+SYSTEM'e kısıtlanması (en iyi çaba) — `windows-acl 0.3.0` ile.
- **inspect --json (B-019 inspect kısmı):** `signature_verified` artık `false` yerine
  `null` (kontrol edilmedi) raporluyor; alan kümesi değişmedi.
- **Fuzz (B-011):** yeni `valid_structural` hedefi ve commit'li seed corpus
  (`fuzz/corpus_seed/`); fuzz CI artık yedi hedef çalıştırıyor.
- **CI (B-036 / B-049 / B-062):** `timing-probes`, `reproducible-windows` ve
  `osv-scan` işleri eklendi.
- **Release imzalama (B-015):** release artefaktları SSH anahtarıyla imzalanıyor;
  açık anahtar `release-keys/sable-release.pub`.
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
  okunabilen dosyalar reddedilir. Windows kısmı da bu sürümde ele alındı: dosyanın
  DACL'i denetlenir ve Everyone/Authenticated Users/Users/Guests erişimi reddedilir.
- **B-002** — Bağımsız primitif vektörleri: `tests/primitive_vectors.rs` (RFC 5869
  HKDF-SHA-256, RFC 7748 X25519, RFC 8032 Ed25519, RFC 9106 Argon2id, NIST
  AES-256-GCM).
- **B-003** — Adlandırma: güncel sürüm kimliği **"Format-Frozen, Unaudited"**;
  `sable --version` artık `sable 1.2.0 (Format-Frozen, Unaudited)` basıyor. Tarihsel
  "Stable Untested" referansları (v1.0/v1.1, eski sürüm notları) korunur.
- **B-004 / B-014** — ml-kem 0.3.8'e yükseltildi (stable `kem` 0.3.0; pre-release
  bağımlılık kaldırıldı). Advisory'ler kilitli sürümü etkilemiyordu; bağımsız denetim
  hâlâ yok.
- **B-005** — Anahtar dosyası izinleri: Unix 0600 zaten uygulanıyordu; Windows'ta
  `.sdrk` yazımı ve encrypt/decrypt geçici dosyaları artık owner+SYSTEM'e kısıtlanır
  (en iyi çaba; hatalarda uyarı).
- **B-006** — `decrypt --json` ve `decrypt --require-signature` eklendi.
- **B-007** — Kütüphane düzeyinde imza-öncesi-yayın API'si: `decrypt_checked` v2
  imzasını düz metin yazılmadan önce doğrular ve seekable girdi ister; decrypt CLI
  artık bunu kullanıyor.
- **B-008** — FORMAT durum bloğu ve §5 test vektörü bölümü düzeltildi.
- **B-009** — README "no *guaranteed* memory locking" düzeltmesi.
- **B-010** — THREAT_MODEL'e A7 aktörü (çok kiracılı sunucu / bulut sağlayıcısı)
  eklendi.
- **B-011** — Fuzz seed corpus'u ve yapısal mutasyon: yeni `valid_structural` hedefi
  (uzunluk değiştiren yapısal mutasyonlar) ve commit'li seed corpus
  (`fuzz/corpus_seed/`); fuzz CI artık corpus'tan beslenen yedi hedef çalıştırıyor.
- **B-012** — Truncation matrisi testi eklendi (`tests/truncation_matrix.rs`).
- **B-013** — Argon2 parametre sınırları ve `MAX_RECIPIENTS` guard testleri eklendi
  (`tests/guards.rs`).
- **B-015** — Release artefakt imzalama: artefaktlar SSH anahtarıyla imzalanır; açık
  anahtar `release-keys/sable-release.pub` olarak depoda, `SHA256SUMS.sig` ve
  `<zip>.sig` her sürümle birlikte yüklenir.
- **B-016 / B-017 / B-059 / B-063** — `deny.toml` sertleştirildi: `yanked = "deny"`,
  `unmaintained`/`unsound` açık, `multiple-versions = "deny"` (meşru ikilemeler skip
  listesinde), macOS hedefi eklendi; CI build/test adımları `--locked` kullanıyor.
- **B-018** — SBOM bileşen SHA-256 hash'leri (`scripts/generate_sbom.py`,
  `scripts/validate_sbom.py`).
- **B-019** — `inspect --json` alan kümesi değişmedi, ancak `signature_verified`
  artık `false` yerine `null` (kontrol edilmedi) raporluyor; boolean `true` yalnızca
  `verify --json` / `decrypt --json` başarı çıktısında görünür. Otomasyon için yeni
  `decrypt --json` alan kümesi eklendi.
- **B-020** — `encrypt` `--sign`'sız çalıştığında stderr uyarısı.
- **B-021** — `keygen`, OWASP eşiğinin altındaki Argon2id parametrelerinde uyarıyor.
- **B-025** — `decrypt` artık düz metni ara `BufWriter` üzerinden kopyalamıyor.
- **B-027** — Hedged ML-DSA: imzalama artık hedged (rastgeleleştirilmiş) — FIPS 204
  varsayılanı.
- **B-028** — Release profilinde `overflow-checks = true`.
- **B-030** — `--force` yedek dosya adı artık rastgele (`OsRng`).
- **B-034** — Parola teyit karşılaştırması sabit zamanlı (`subtle`).
- **B-036** — Zamanlama probları CI'da: göstergesel `timing-probes` işi altı dudect
  probunu ubuntu'da her biri 300 sn, continue-on-error ile çalıştırıyor (gürültülü
  ortam; kanıt değil).
- **B-037** — SIDE_CHANNEL x25519 Left/Right tablosu düzeltildi.
- **B-042 / B-043** — `decrypt --from` karşılaştırması sabit zamanlı; uyuşmazlık
  hatası artık parmak izi basmıyor.
- **B-045** — `--passphrase-file` girdisinden UTF-8 BOM kırpılıyor.
- **B-046 / B-047** — `encrypt --force` ve geçici dosya temizliği CLI testleri.
- **B-049** — Windows reproducible CI işi: `reproducible-windows`, windows-latest,
  GNU hedefi ve msys2 binutils dlltool ile.
- **B-050** — README "derleme zamanı kontrollü" kapsamı netleştirildi (yalnızca
  AES-256 ve SHA-256/SHA-512 çekirdekleri; HMAC/HKDF/GHASH/Polyval crate `zeroize`
  özellikleriyle).
- **B-051..B-058** — Dokümantasyon eşitlemeleri: altı prob, eski sürüm ifadeleri,
  43→55 kontrol, `--force` betimi, `--passphrase-file` kapsamı, anahtar ikamesi
  tehdidi, geçici silme notu.
- **B-060** — `fuzz/deny.toml` ve `fuzz.yml` içinde cargo-deny adımı.
- **B-062** — osv-scanner: google/osv-scanner-action kullanan ve depo kökünü tarayan
  `osv-scan` CI işi.

## 2. CLI sertleştirmesi

- `--passphrase-file <DOSYA>` `keygen`, `decrypt` ve `encrypt --sign` komutlarında
  kabul edilir (şifreleme tarafında yalnızca `--sign` ile kullanılır). Sondaki satır
  sonları ve UTF-8 BOM kırpılır. Unix'te dosya izinleri denetlenir ve grup/diğer
  erişimi reddedilir; Windows'ta dosyanın DACL'i denetlenir ve
  Everyone/Authenticated Users/Users/Guests erişimi reddedilir. `.sdrk` yazımı ve
  encrypt/decrypt geçici dosyaları Windows'ta owner+SYSTEM'e kısıtlanır (en iyi çaba;
  hatalarda uyarı).
- `--sign`'sız `encrypt`, otomasyonun kimlik doğrulamasız bir konteynerle
  şaşırmaması için stderr'e "imzasız konteyner" uyarısı yazar.
- `decrypt --json` başarıda yalnızca stdout'a JSON nesnesi yazar: `format_version`
  (1 veya 2), `signature_verified` (v1'de her zaman `false`), `signer_fingerprint_hex`
  (64 hex karakterli string veya v1'de `null`) ve `signer_pinned` (yalnızca `--from`
  ile `true`). Başarısızlıkta çıkış kodu sıfır dışıdır, açıklama stderr'e yazılır ve
  stdout boş kalır. Bkz. [docs/JSON_CONTRACT.md](../docs/JSON_CONTRACT.md).
- `inspect --json` artık `signature_verified`'ı `false` yerine `null` (kontrol
  edilmedi) raporluyor; alan kümesi değişmedi. Doğrulanmış sonuç için `verify --json`
  veya `decrypt --json` kullanın.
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
- Test sayıları: **Windows'ta 62, Unix'te 64 Rust testi**.
- Yeni fuzz hedefi `valid_structural` (uzunluk değiştiren yapısal mutasyonlar) ve
  commit'li seed corpus (`fuzz/corpus_seed/`); çoklu-OS fuzz workflow'u artık yedi
  hedef çalıştırıyor ve corpus'tan besleniyor.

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
- Windows DACL denetimi/kısıtlaması için `windows-acl 0.3.0` eklendi. Yalnızca
  Windows'ta çalışır, yüzeyi küçüktür ve 2021'den beri güncellenmemiştir; kullanımı
  passphrase dosyası denetimi ve owner+SYSTEM kısıtlamasıyla sınırlıdır.

## 5. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Sable Rust testleri | **Windows'ta 62 / Unix'te 64** |
| Test Me v3 | **55 kontrol** (değişmedi) |
| ACVP | **115 vaka** (değişmedi) |
| Tekrarlanabilir binary | **61925ce25fc0db33c563ab3aece31d4bdba89484d748b1d9a71880d4346e702a** — **1.465.856 bayt** |
| Release artefaktları imzalı | SSH anahtarı; açık anahtar `release-keys/sable-release.pub`; `SHA256SUMS.sig` + `<zip>.sig` yüklendi |
| CI | `--locked` build/test; audit, deny, reproducible, formal; cargo-deny'li çoklu-OS fuzz; timing-probes, reproducible-windows, osv-scan |

## 6. Bilinen sınırlar

- **Windows ACL sertleştirmesi en iyi çaba ve kısmidir:** `--passphrase-file` DACL
  denetimi (Everyone/Authenticated Users/Users/Guests reddedilir) ve `.sdrk`
  yazımı ile encrypt/decrypt geçici dosyaları için owner+SYSTEM kısıtlaması vardır;
  ancak hatalar yalnızca uyarı üretir. Tam HSM/TPM desteği ve anahtar-gizleme
  düzeyinde sertleştirme hâlâ yoktur.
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
- v1.1'in kalan sınırları (dış denetim yok, kod imzası/SLSA yok — SSH ile imzalanan
  artefaktlar bütünlük kanıtıdır, kod imzası değildir — en iyi çaba bellek kilitleme,
  tam ACVP/FIPS sertifikasyonu yok) değişmedi.

## 7. Ertelenenler / yol haritası

v1.1 denetim eylem planından ertelenen madde kalmadı: B-003 (adlandırma),
B-007 (`decrypt_checked`), B-011 (fuzz seed corpus'u / yapısal mutasyon), B-015
(release artefakt imzalama), B-019 inspect kısmı (`signature_verified` → `null`),
B-027 (hedged ML-DSA), B-036 (CI'da zamanlama probları), B-049 (Windows reproducible
CI), B-062 (osv-scan) ve B-001/B-005'in Windows ACL kısmı — hepsi v1.2'de ele alındı.

## 8. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.md](README.md) / [release-notes/README.en.md](README.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/FORMAT.md](../docs/FORMAT.md) / [English](../docs/FORMAT.en.md)
- [docs/JSON_CONTRACT.md](../docs/JSON_CONTRACT.md) / [English](../docs/JSON_CONTRACT.en.md)
- [docs/COMPATIBILITY.md](../docs/COMPATIBILITY.md) / [English](../docs/COMPATIBILITY.en.md)
- [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md) / [English](../docs/THREAT_MODEL.en.md)
- [docs/SIDE_CHANNEL.md](../docs/SIDE_CHANNEL.md) / [English](../docs/SIDE_CHANNEL.en.md)
- [SECURITY.md](../SECURITY.md) / [English](../SECURITY.en.md)

**Bu yazılım olduğu gibi sunulur; MIT OR Apache-2.0 koşullarıyla sağlanır.**
