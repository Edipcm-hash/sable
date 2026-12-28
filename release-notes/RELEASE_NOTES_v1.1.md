# Sable v1.1 Stable Untested (Blossom) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v1.1.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `v1.1.0`
**Cargo sürümü:** `1.1.0`
**Durum:** **Stable Untested — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**

v1.0'daki biçim/API/JSON dondurmasını koruyan bakım sürümü. Lisans seçildi; bellek
kilitleme/silme kapsamı genişletildi; SMT tabanlı çerçeveleme kontrolleri, çoklu-OS
fuzz workflow'u, yeni yan kanal probları ve Test Me v3 eklendi. Tel biçimi v1/v2,
kimlik v1/v2 ve CLI JSON sözleşmesi değişmedi.

## 0. Sürüm adı

- Bu sürümün takma adı: **Blossom** (The Powerpuff Girls).
- Takma ad hayran seçimidir; Cartoon Network/Warner Bros. Discovery ile ortaklık veya
  onay ima etmez. Eski sürüm adları ve etiketleri korunur.

## 1. Lisans

- Sable artık **MIT OR Apache-2.0** çift lisanslıdır; Copyright (c) 2026 Sable contributors.
- [LICENSE-MIT](../LICENSE-MIT) ve [LICENSE-APACHE](../LICENSE-APACHE) eklendi;
  `Cargo.toml` `license = "MIT OR Apache-2.0"` (yayın için `publish = false` kalır).
- Bu sürümün lisansı v1.0'ın "lisans seçilmedi" durumunun açık riskini kapatır; hukuki
  danışmanlık değildir.

## 2. Bellek kilidi ve silinme kapsamı

- `LockedKey` artık CEK/KEK yanında **`shared_x`, `shared_ml` ve HKDF IKM** için de
  kullanılıyor; bu hibrit paylaşılan sırlar sıradan heap `Vec`'lerinde tutulmuyor.
- Argon2id çalışma blokları çağıranın sahipliğindeki `Vec<Block>` ile yönetilip başarı/
  hata yollarında sıfırlanıyor.
- `aes`/`aes-gcm`, `argon2`, `ghash`/`polyval`, `sha2` 0.11.3 ve `hmac` 0.13 `zeroize`
  özellikleriyle kullanılıyor; `hkdf` 0.13'te ayrı bir `zeroize` özelliği yoktur, HMAC
  durumu hmac→digest→sha2/block-buffer drop zinciriyle sıfırlanır. AES, SHA-256/SHA-512
  ve durum çekirdekleri için derleme zamanı `ZeroizeOnDrop` assert'leri var. GHASH/Polyval
  x86/x86_64 arka uçlarında drop'ta sıfırlanır.
- **Dürüst sınır:** upstream aarch64 PMULL GHASH/Polyval arka ucu zeroize'ı henüz
  uygulamıyor; bu platform için garanti yok. Uzun ömürlü `Identity`/imza anahtarları,
  Argon2id blokları, OS/allocator/derleme/bağımlılık kopyaları ve Sable dışı kopyalar
  için mutlak silinme garantisi verilemez. Bu ifadeler belgeye açıkça yazıldı.

## 3. SMT / biçimsel çerçeveleme kontrolleri

- Yeni [scripts/check_formal.py](../scripts/check_formal.py) Z3 (`z3-solver==5.5.0.0`) ile
  yedi kanıt yükümlülüğünü doğrular: BE32 sayaç enjeksiyonu, nonce enjeksiyonu, sayaç
  sarmalama koruması, `chunk_length + 16 ≤ u32::MAX`, v1/v2 AAD alan adlarının farkı,
  `domain||counter||final` enjeksiyonu ve HKDF info etiket ayrımı.
- Belgeler: [formal/README.md](../formal/README.md) / [Türkçe](../formal/README.tr.md).
  CI'ya `formal` işi eklendi.
- **Sınır:** model düzeyinde aritmetik/bayt düzeni kanıtıdır; Rust uygulamasının,
  kriptografik primitiflerin veya tüm protokolün kanıtı değildir. KAT/roundtrip testleri
  model-kod bağını korur.

## 4. Çoklu ortam / uzun fuzz

- `fuzz.yml` artık **Ubuntu + macOS + Windows** matrisi çalıştırır; altı hedefin her biri
  için varsayılan 180 s (haftalık zamanlanmış), manuel olarak daha uzun süre
  ayarlanabilir. `cargo-fuzz 0.13.2` pinli; corpus ve crash artefaktları yüklenir.
- İlk çoklu-OS 60 s/hedef doğrulama koşusu üç runner'da da geçti (Actions run
  50811206486; Windows'taki ilk ASan DLL hatası MSVC runtime dizini PATH'e eklenerek
  düzeltildi). Uzun süreli kapsam kanıtı değildir; kapsamlı coverage/kanıt iddiası yoktur.

## 5. Yan kanal ölçümleri — maskeleme yoluyla değil

- İki yeni keşifsel DudeCT probu: `aes256gcm_key_bit` ve `hkdf_sha256_ikm_bit` (toplam 6).
  Yerel üçer çalıştırmada |max t| < 1,5; bu kanıt değil.
- [docs/SIDE_CHANNEL.md](../docs/SIDE_CHANNEL.md) / [English](../docs/SIDE_CHANNEL.en.md)
  güncellendi; gözlemler, bellek kapsamı ve sınırlar açıklandı.
- **Maskeleme eklenmedi:** AES-GCM/GHASH/HKDF/HMAC/X25519/ML-KEM/ML-DSA için yan kanal
  maskesi veya DPA dayanıklılığı yoktur. "Kapsamlı yan kanal/maskeleme" iddiası yapılmaz.

## 6. Test Me v3

- `scripts/test_me.py` **55 kontrol** yapan v3'e güncellendi: yardım/sürüm durumu, pinsiz
  `verify --json`, v1 `inspect --json`, eksik girdi hata biçimi ve `--force` altında
  mevcut dizin çıktısının korunması eklendi. Eski JSON tam-alan/tip/hex ve hata çıktısı
  kontrolleri korunur.

## 7. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Sable Rust testleri | **Windows'ta 38, Unix'te 39** (değişmedi; testler güçlendirildi) |
| Test Me v3 | **55 kontrol** PASS |
| ACVP | **115 vaka** |
| Sable Lab | **19/19**, Python 9/9 |
| SBOM | CycloneDX 1.5, kök `sable@1.1.0`, **138 bileşen / 139 düğüm**, yapısal + şema doğrulaması |
| Tekrarlanabilir binary | `002f54043620c194334da1340b07450f67ebf8f4abe62ae426e5ca63185a2d0b` — **1.371.648 B** |
| Formal | 7 SMT yükümlülüğü Z3 5.5.0 ile UNSAT (model düzeyi) |
| Fuzz | 3 OS × 6 hedef workflow; 60 s/hedef ilk koşu 50811206486 üç OS'ta da geçti; uzun kampanya planlı |
| Yan kanal | 6 keşifsel DudeCT probu; yeni ikisi üçer yerel çalıştırma; maskeleme yok |
| CI | test, windows-test, audit, deny, reproducible, formal; çoklu-OS fuzz ayrı workflow |
| Bağımsız doğrulama | [docs/research/independent-verification-v1.1.md](../docs/research/independent-verification-v1.1.md) |

## 8. Bilinen sınırlar

- **Dış test/denetim yok:** "Stable Untested" güvenlik onayı veya üretim uygunluğu değildir;
  bağımsız dış değerlendirme, sertifikasyon yoktur.
- **Kod imzası/SLSA yok:** yalnız Windows x86_64 GNU artefaktı yayınlanır; başka
  platformlarda derleme/test gerekir.
- **Formal SMT sınırı:** model düzeyi; Rust kodu/kripto primitifleri/tüm protokol kanıtı
  değildir.
- **Fuzz sınırı:** çoklu-OS workflow ve zamanlanmış koşu vardır; uzun/kanıtlanmış kapsam
yoktur. Windows runner bu 60 s smoke'u ASan PATH düzeltmesinden sonra geçti; uzun
kampanya henüz kanıtlanmadı.
- **Yan kanal/maskeleme yok:** yalnız keşifsel ölçümler; DPA/maskeleme/kapsamlı yan kanal
  değerlendirmesi yapılmadı.
- **Bellek:** en iyi çaba kilit; OS/allocator/derleyici/bağımlılık kopyaları ve uzun
  ömürlü anahtarlar için mutlak silinme garantisi yok; aarch64 GHASH/Polyval zeroize
  upstream eksikliği nedeniyle garanti dışı.
- **Kapsam:** Windows ACL/DPAPI/TPM/HSM, KMS/anahtar rotasyonu, tam ACVP/FIPS
  sertifikasyonu yoktur.
- v1.1 bir güvenlik onayı değil, bağımsız değerlendirme için başlangıç noktasıdır.

## 9. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.md](README.md) / [release-notes/README.en.md](README.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [LICENSE-MIT](../LICENSE-MIT) / [LICENSE-APACHE](../LICENSE-APACHE)
- [formal/README.md](../formal/README.md) / [Türkçe](../formal/README.tr.md)
- [docs/SIDE_CHANNEL.md](../docs/SIDE_CHANNEL.md) / [English](../docs/SIDE_CHANNEL.en.md)
- [docs/TEST_ME.md](../docs/TEST_ME.md) / [English](../docs/TEST_ME.en.md)
- [docs/COMPATIBILITY.md](../docs/COMPATIBILITY.md) / [English](../docs/COMPATIBILITY.en.md)
- [docs/JSON_CONTRACT.md](../docs/JSON_CONTRACT.md) / [English](../docs/JSON_CONTRACT.en.md)
- [docs/RELEASE_PROCESS.md](../docs/RELEASE_PROCESS.md) / [English](../docs/RELEASE_PROCESS.en.md)
- [docs/research/independent-verification-v1.1.md](../docs/research/independent-verification-v1.1.md)
- [Sable Lab v1.1.0](https://github.com/Edipcm-hash/sable-lab/releases/tag/v1.1.0)

**Bu yazılım olduğu gibi sunulur; MIT OR Apache-2.0 koşullarıyla sağlanır.**
