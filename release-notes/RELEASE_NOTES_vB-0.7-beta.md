# Sable vB-0.7 Beta (Ed) — BETA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.7-beta.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `vB-0.7-beta`
**Cargo sürümü:** `0.7.0-beta.1`
**Durum:** **BETA — bağımsız denetim yok, üretimde kullanmayın.**

Beta hattının yedinci sürümü. Tel biçimi, kimlik biçimi, kriptografik yapı ve CLI
davranışı değişmez. v1.0 yol haritasının **yan kanal ve bellek** adımı: iki yeni
keşifsel DudeCT probu ve ölçüm belirsizliklerini belgeleyen yeni bir not.

## 1. Yan kanal probları — yeni kapsam

- [`examples/timing_probe.rs`](../examples/timing_probe.rs) artık dört prob içerir:
  - `x25519_scalar_bit3` (mevcut)
  - `mlkem_decapsulation_valid_vs_invalid` (mevcut)
  - **`aes256gcm_tag_valid_vs_invalid` (yeni):** sabit AES-256-GCM şifreli metni
    üzerinde geçerli etiket ile ilk biti değiştirilmiş etiketi karşılaştırır.
  - **`ed25519_verify_valid_vs_invalid` (yeni):** sabit Ed25519 anahtarı ve mesajı
    üzerinde geçerli imza ile ilk biti değiştirilmiş imzayı karşılaştırır.
- Yeni [`docs/SIDE_CHANNEL.md`](../docs/SIDE_CHANNEL.md) /
  [`English`](../docs/SIDE_CHANNEL.en.md): probların ne yaptığı, çalıştırma komutları,
  vB-0.7 yerel gözlemleri ve kesin sınırlar.
- Yerel gözlem (aynı Windows x64 GNU makinesi, release, **üçer çalıştırma**, kanıt
  değil):

| Prob | max t | tau (yaklaşık) | n |
|---|---|---|---:|
| AES-256-GCM etiketi | +1,48 · +11,77 · +12,83 | 0,010 · 0,083 · 0,091 | ~0,020M |
| Ed25519 doğrulama | +72,45 · −74,90 · −62,18 | ≈0,68–0,90 | ~0,007–0,008M |

- **Yorum:** Ed25519 probu açık imza/mesaj üzerinde çalışır; geçerli/geçersiz imza
  farkı gizli anahtar farkı değildir ve doğrulama sonucu dalından kaynaklanabilir.
  AES-GCM probu da açık etiketleri karşılaştırır; t değerleri çalıştırmalar arasında
  değişti. Daha yüksek |t| tek başına güvenlik açığı kanıtı değildir; düşük t de
  güvenliğin kanıtı değildir. Bu problar sabit zamanlılık iddiası için kullanılamaz.
- Bu problar CI'da koşmaz; güç/EM, önbellek, spekülatif yürütme ve işletim sistemi
  etkileri kapsam dışıdır. Uzun/çoklu ölçüm, bağımsız donanım ve uzman incelemesi
  yapılmadı.

## 2. Bellek kapsamı — inceleme

- vB-0.7'de yeni bir kilitli bellek iddiası eklenmedi.
- Kısa ömürlü parça düz metni ve kimlik sırrı serileştirmesi `LockedBuffer` (64 KiB),
  geçici CEK/KEK `LockedKey` (4 KiB kullanılabilir alan) ile kilitli tutulur; kilit en
  iyi çaba düzeyindedir ve kilit başarısız olsa da bırakırken `zeroize` uygulanır.
- Kilitli olmayan bilinen alanlar: uzun ömürlü `Identity`/imza anahtarları, Argon2id
  çalışma belleği, `shared_x`/`shared_ml`/`ikm` ara tamponları ve bağımlılık kopyaları.
  Hibernation, çekirdek dökümü ve ayrıcalıklı bellek erişimi kapsam dışıdır.
- Sabit zamanlılık ve bellek sıfırlama ayrı kavramlardır; bu sürüm ikisini de
  kanıtlamaz.

## 3. Sable Lab vB-0.7

- `sl128/tests/sl128.rs`: `byte_codecs_roundtrip_and_use_little_endian_words` testi
  eklendi; 16 baytlık blok ve 32 baytlık anahtar kodeklerinin küçük-endian kelime
  düzenini ve gidiş-dönüşünü doğrular.
- Lab test sayısı **18** (7 kütüphane + 11 entegrasyon); Python referansı 9/9.
  `sl128` crate sürümü 0.2.2 ve SL-128 v0.2 tasarımı değişmez.
- Lab sürümü aynı gün ve aynı `vB-0.7-beta` etiketiyle eşzamanlı yayınlanır:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.7-beta>

## 4. Sürüm adı

- vB-0.7 Beta karakteri: **Ed** (Ed, Edd n Eddy).
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby),
  vB-0.3 (Darwin Watterson), vB-0.4 (Benson), vB-0.5 (Courage), vB-0.6 (Bloo) ve
  vB-0.7 (Ed) adları korunur.
- Takma adlar hayran seçimidir; Cartoon Network/Warner Bros. Discovery ile ortaklık
  veya onay ima edilmez.

## 5. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri (Sable Rust) | **Windows'ta 37, Unix'te 38** (12 birim + 1 deterministik KAT testi; Unix'e özel izin testi dahil); değişmedi |
| Test Me smoke | **43 kontrol** (`scripts/test_me.py`) |
| ACVP vektörleri | **115 vaka** |
| Sable Lab testleri | **18/18** (7 kütüphane + 11 entegrasyon); Python referansı 9/9 |
| Yan kanal | Dört keşifsel DudeCT probu; yeni iki prob üçer kez yerel çalıştırıldı; kanıt değil |
| SBOM | CycloneDX 1.5; 139 bileşen / 140 düğüm; yapısal + şema doğrulaması; kök `0.7.0-beta.1` |
| Paketleme | `sable-vB-0.7-beta-windows-x86_64-gnu.zip`, `RELEASE_MANIFEST.json`, `SHA256SUMS`, SBOM (yayınla birlikte) |
| Fuzz hedefleri | Altı hedef: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations` |
| Clippy (`-D warnings`) / fmt | Sable ve Lab temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| `scripts/check_reproducible.py` | iki release derlemesi bayt-özdeş (kontrollü ortam) |
| GitHub CI (Sable) | test, audit, deny, reproducible, windows-test; SBOM şema/paketleme smoke'u |
| GitHub CI (sable-lab) | fmt, clippy, test, Python referansı, bağlantı kontrolü |
| Bağımsız doğrulama | [docs/research/independent-verification-vB-0.7.md](../docs/research/independent-verification-vB-0.7.md) |

## 6. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi ve kriptografik yapı vB-0.6 Beta ile aynıdır.
- Yeni normal veya dev bağımlılığı yoktur; `sbom.cdx.json` kökü `0.7.0-beta.1`
  (CycloneDX 1.5, 139 bileşen, 140 bağımlılık düğümü).
- Test sayıları: Sable Rust 37/38 ve Test Me 43 değişmedi; Lab 17 → **18**.
- `verify_signature`, JSON çıktıları, deterministik KAT'ler, fuzz hedefleri,
  `cargo deny`, SBOM doğrulama/paketleme ve `reproducible` CI işi korunur.
- vB-0.7 yayınına Windows x86_64 GNU arşivi, SBOM, manifest ve `SHA256SUMS`
  eklenir; kod imzası/SLSA yoktur.

## 7. Bilinen sınırlar

- **BETA; bağımsız denetim yok.** Beta adı olgunluk hedefi değil, sürüm hattı adıdır.
- Yan kanal probları keşifseldir; tek makine/derleyici, kısa süre, sınırlı örnek.
  Sonuçlar sabit zamanlılık kanıtı, güvenlik açığı kanıtı veya tam değerlendirme
  değildir. Bağımsız ölçüm/uzman incelemesi yoktur.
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
- Performans sayıları tek makinede, gürültülü ve yaklaşık ölçümdür; resmi benchmark
  veya platformlar arası garanti değildir.

## 8. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.md](README.md) / [release-notes/README.en.md](README.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/SIDE_CHANNEL.md](../docs/SIDE_CHANNEL.md) / [English](../docs/SIDE_CHANNEL.en.md)
- [docs/RELEASE_PROCESS.md](../docs/RELEASE_PROCESS.md) / [English](../docs/RELEASE_PROCESS.en.md)
- [docs/TEST_ME.md](../docs/TEST_ME.md) / [docs/TEST_ME.en.md](../docs/TEST_ME.en.md)
- [docs/ROADMAP_v1.0_STABLE_UNTESTED.md](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md) /
  [English](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md)
- [examples/timing_probe.rs](../examples/timing_probe.rs)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.7-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.7-beta)
- [Bağımsız doğrulama raporu](../docs/research/independent-verification-vB-0.7.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
