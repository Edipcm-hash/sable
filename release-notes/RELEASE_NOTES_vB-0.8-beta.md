# Sable vB-0.8 Beta (Edd) — BETA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.8-beta.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `vB-0.8-beta`
**Cargo sürümü:** `0.8.0-beta.1`
**Durum:** **BETA — bağımsız denetim yok, üretimde kullanmayın.**

Beta hattının sekizinci sürümü. Tel biçimi, kimlik biçimi, kriptografik yapı ve CLI
davranışı değişmez. v1.0 yol haritasının **API/biçim dondurma adayı** adımı: JSON
sözleşmesi, uyumluluk matrisi, yeni sözleşme testi ve Test Me v2.

## 1. API/biçim dondurma adayı

- Yeni [`docs/JSON_CONTRACT.md`](../docs/JSON_CONTRACT.md) /
  [`English`](../docs/JSON_CONTRACT.en.md):
  - `inspect --json`, `verify --json`, `identity --json` için tam alan kümeleri,
    tipleri, hex uzunlukları ve anlamları.
  - Hata davranışı: sıfır dışı çıkış, stderr açıklaması, stdout'ta başarı JSON'u yok.
  - `inspect` imza doğrulamaz (`signature_verified` her zaman `false`); `verify`
    yalnız imza transcript'ini doğrular.
- Yeni [`docs/COMPATIBILITY.md`](../docs/COMPATIBILITY.md) /
  [`English`](../docs/COMPATIBILITY.en.md): konteyner v1/v2, kimlik v1/v2, `.sdrpub`/
  `.sigpub` metinleri, CLI JSON sözleşmesi ve sürümleme için dondurma adayı matrisi.
- Yeni [`tests/json_contract.rs`](../tests/json_contract.rs): alan adı kümesini, JSON
  tiplerini, hex uzunluklarını ve bozuk konteynerde `verify --json` hata çıktısının
  boş stdout / dolu stderr sözleşmesini doğrular. Test sayısı **Windows'ta 38,
  Unix'te 39** oldu (12 birim + 1 KAT + 1 JSON sözleşme + diğerleri).
- [`scripts/test_me.py`](../scripts/test_me.py) **Test Me v2**: 43 kontrol aynı
  kaldı; JSON tam alan kümeleri, tipleri, hex uzunlukları ve başarısız komutlarda
  stdout boş/stderr dolu sözleşmesi eklendi.

## 2. Sable Lab vB-0.8

- `sl128/tests/sl128.rs`: `key_schedule_is_deterministic_and_has_round_keys` testi;
  iki `expand_key` çağrısının aynı sonucu verdiğini ve `round_keys` uzunluğunun 32
  olduğunu doğrular.
- Lab test sayısı **19** (7 kütüphane + 12 entegrasyon); Python referansı 9/9.
  `sl128` crate sürümü 0.2.2 ve SL-128 v0.2 tasarımı değişmez.
- Lab sürümü aynı gün ve aynı `vB-0.8-beta` etiketiyle eşzamanlı yayınlanır:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.8-beta>

## 3. Sürüm adı

- vB-0.8 Beta karakteri: **Edd** ("Double D", Ed, Edd n Eddy).
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby),
  vB-0.3 (Darwin Watterson), vB-0.4 (Benson), vB-0.5 (Courage), vB-0.6 (Bloo),
  vB-0.7 (Ed) ve vB-0.8 (Edd) adları korunur.
- Takma adlar hayran seçimidir; Cartoon Network/Warner Bros. Discovery ile ortaklık
  veya onay ima edilmez.

## 4. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri (Sable Rust) | **Windows'ta 38, Unix'te 39** (12 birim + 5 ACVP + 4 CLI + 2 sağlamlık + 9 uçtan uca + 3 imzalı konteyner + 1 deterministik KAT + 1 JSON sözleşme + 1 doküman; Unix'e özel izin testi dahil) |
| Test Me v2 smoke | **43 kontrol** (`scripts/test_me.py`; JSON tam alan kümesi/tip/hex ve hata çıktısı) |
| ACVP vektörleri | **115 vaka** |
| Sable Lab testleri | **19/19** (7 kütüphane + 12 entegrasyon); Python referansı 9/9 |
| JSON/uyumluluk | `JSON_CONTRACT` + `COMPATIBILITY` dondurma adayı; yeni sözleşme testi geçti |
| SBOM | CycloneDX 1.5; 139 bileşen / 140 düğüm; yapısal + şema doğrulaması; kök `0.8.0-beta.1` |
| Paketleme | `sable-vB-0.8-beta-windows-x86_64-gnu.zip`, `RELEASE_MANIFEST.json`, `SHA256SUMS`, SBOM (yayınla birlikte) |
| Fuzz hedefleri | Altı hedef: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations` |
| Clippy (`-D warnings`) / fmt | Sable ve Lab temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| `scripts/check_reproducible.py` | iki release derlemesi bayt-özdeş (kontrollü ortam) |
| GitHub CI (Sable) | test, audit, deny, reproducible, windows-test; SBOM şema/paketleme smoke'u |
| GitHub CI (sable-lab) | fmt, clippy, test, Python referansı, bağlantı kontrolü |
| Bağımsız doğrulama | [docs/research/independent-verification-vB-0.8.md](../docs/research/independent-verification-vB-0.8.md) |

## 5. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi ve kriptografik yapı vB-0.7 Beta ile aynıdır.
- Yeni normal veya dev bağımlılığı yoktur; `sbom.cdx.json` kökü `0.8.0-beta.1`
  (CycloneDX 1.5, 139 bileşen, 140 bağımlılık düğümü).
- Test sayıları: Sable Rust 37/38 → **38/39** (yeni JSON sözleşme testi); Test Me
  43 → **43** (v2'de kontroller güçlendirildi); Lab 18 → **19**.
- `verify_signature`, JSON çıktıları, deterministik KAT'ler, fuzz hedefleri,
  `cargo deny`, SBOM doğrulama/paketleme ve `reproducible` CI işi korunur.
- vB-0.8 yayınına Windows x86_64 GNU arşivi, SBOM, manifest ve `SHA256SUMS`
  eklenecek; kod imzası/SLSA yoktur.

## 6. Bilinen sınırlar

- **BETA; bağımsız denetim yok.** Beta adı olgunluk hedefi değil, sürüm hattı adıdır.
- JSON sözleşmesi dondurma adayıdır; v1.0 öncesi API'lerde geriye uyumluluk
  garantisi yoktur ve bu belge güvenlik/üretim iddiası değildir.
- Yan kanal probları keşifseldir; tek makine/derleyici, sınırlı örnek, kanıt değil.
  Bağımsız ölçüm/uzman incelemesi yoktur.
- Bellek kilitleme yalnızca kısa ömürlü tamponlarla sınırlıdır ve en iyi çaba
  düzeyindedir; uzun ömürlü anahtarlar, Argon2id belleği ve ara shared/IKM tamponları
  kilitli değildir.
- Yayınlanan artefakt yalnız Windows x86_64 GNU binary'sini içerir; başka platformlar
  için ayrı derleme gerekir. Kod imzası, imzalı checksum ve SLSA provenance yoktur.
- Tekrarlanabilirlik yalnızca kontrollü aynı ortamda doğrulandı; ortamlar arası
  garanti değildir.
- Yeni fuzz hedefi kapsamı derinleştirir; kapsamlı/uzun fuzz kampanyası yoktur.
- Test Me betiği dar bir black-box duman testidir; güvenlik denetimi değildir.
- v1.0 Stable Untested yalnızca yol haritasıdır; "Untested" dışarıdan bağımsız test
  yapılmadığını açıkça belirtir.
- KAT'ler deterministik regresyon vektörleridir; güvenlik kanıtı veya resmi ACVP
  sertifikasyonu değildir.

## 7. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.md](README.md) / [release-notes/README.en.md](README.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/JSON_CONTRACT.md](../docs/JSON_CONTRACT.md) / [English](../docs/JSON_CONTRACT.en.md)
- [docs/COMPATIBILITY.md](../docs/COMPATIBILITY.md) / [English](../docs/COMPATIBILITY.en.md)
- [docs/TEST_ME.md](../docs/TEST_ME.md) / [docs/TEST_ME.en.md](../docs/TEST_ME.en.md)
- [docs/RELEASE_PROCESS.md](../docs/RELEASE_PROCESS.md) / [English](../docs/RELEASE_PROCESS.en.md)
- [docs/SIDE_CHANNEL.md](../docs/SIDE_CHANNEL.md) / [English](../docs/SIDE_CHANNEL.en.md)
- [docs/ROADMAP_v1.0_STABLE_UNTESTED.md](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md) /
  [English](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md)
- [tests/json_contract.rs](../tests/json_contract.rs)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.8-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.8-beta)
- [Bağımsız doğrulama raporu](../docs/research/independent-verification-vB-0.8.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
