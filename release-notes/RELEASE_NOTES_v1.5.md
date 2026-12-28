# Sable v1.5 Format-Frozen, Unaudited (Cyborg) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v1.5.en.md)

**Tarih:** 27 Aralık 2026
**Etiket:** `v1.5.0`
**Cargo sürümü:** `1.5.0`
**Durum:** **Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**

Bağımsız test dışı yol haritasının üçüncü sürümü: **Interop & Decision Groundwork**.
Bu sürümde yeni bir kripto özelliği veya tel biçimi değişikliği yoktur; birlikte
çalışabilirlik kararı ve ölçüm temeli belgelenir. v1.4'teki `doctor`, `quickstart`,
güven deposu ve `--trusted` akışları korunur.

## 0. Sürüm adı

- Takma ad: **Cyborg** (Teen Titans).
- Hayran seçimidir; DC Comics/Warner Bros. Discovery ile ortaklık veya onay ima etmez.
- Önceki adlar: v1.4 **Starfire**, v1.3 **Raven**, v1.2 **Buttercup**, v1.1 **Blossom**.

## 1. Yeni belge: birlikte çalışabilirlik kararı

[docs/INTEROP.md](../docs/INTEROP.md) / [English](../docs/INTEROP.en.md):

- **RFC 9980 eşlemesi:** Sable'ın KEM (X25519 + ML-KEM-768), imza (Ed25519 + ML-DSA-65)
  ve AES-256-GCM seçimleri RFC 9980'in zorunlu profiliyle aynı bileşenleri kullanır;
  ancak Sable özel zarfı OpenPGP istemcileriyle **uyumlu değildir**.
- **age 1.4 eşlemesi:** Ortak nokta hibrit PQ KEM; farklar AEAD (AES-GCM/ChaCha20-Poly1305),
  KDF (Argon2id/scrypt), gömülü imza (age'de yok) ve biçim/spesifikasyondur.
- **Karar:** v1.5'te age veya OpenPGP/RFC 9980 ile doğrudan dosya uyumluluğu **yoktur**;
  tam köprü yeni biçim/uygulama yüzeyi gerektirdiği için **ertelendi**. "age uyumlu" veya
  "OpenPGP uyumlu" denmez; resmi test vektörleri olmadan bu iddia yapılamaz.
- **SAFE:** benzer tasarımlı IETF taslağı; olgun uygulaması yok, bu dönemde uygulanmaz.

## 2. Yeni belge: gösterge niteliğinde benchmark

[docs/BENCHMARK.md](../docs/BENCHMARK.md) / [English](../docs/BENCHMARK.en.md):

- `examples/transform_bench.rs` bu geliştirme makinesinde 4 MiB: **876,9 MiB/s**
  şifreleme / **873,2 MiB/s** çözme; 32 MiB: **895,0 / 886,4 MiB/s**.
- Bu **uçtan uca değildir** (KEM, imza, Argon2id, dosya G/Ç, CLI yoktur) ve **rakip
  karşılaştırması değildir** (age/jfcrypt/fcrypt/pqfe/pqcrypt ölçülmedi).
- Yol haritasındaki "1 GiB'de age'in %80'i" hedefi bu ölçümle doğrulanmış değildir;
  karşılaştırmalı ölçüm ayrı iş olarak açık kalır.

## 3. Durum ve kapsam

Bu sürümde **yeni CLI komutu yoktur**; `trust`, `doctor`, `quickstart` ve `--trusted`
v1.4'ten devam eder. Test Me **v6** (86 kontrol) yalnızca sürüm beklentisini günceller.
KMS/HSM, donanım anahtarı, GUI prototipi ve tam benchmark karşılaştırması bu dönemde
**yapılmadı**; bunlar v1.6 karar sürümünün girdileri/ertelenen işleridir.

- **Tamamlanan:** INTEROP karar notu, BENCHMARK temel ölçümü, v1.5 sürümü.
- **Ertelenen:** age/OpenPGP köprüsü, KMS/HSM, GUI, paralel akış, 10 GiB testleri,
  metadata gizliliği/key commitment (v3 araştırması).

## 4. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Sable Rust testleri | **67 Windows / 69 Unix** (değişmedi) |
| Test Me v6 | **86 kontrol** PASS |
| ACVP | **115 vaka** (değişmedi) |
| SBOM | CycloneDX 1.5, kök `sable@1.5.0`, **140 bileşen / 141 düğüm** |
| Tekrarlanabilir binary (bu ortam) | `0cb459808d36900bd4ee7b1531b71e0bbf1f13cfa29de50d705c38c7900171e0` — **1.550.336 B** |
| Formal | 7 SMT yükümlülüğü (model düzeyi, değişmedi) |
| Fuzz | 7 hedef; çoklu-OS workflow; yeni değişiklik yok |
| Bağımsız denetim/dış test | **Yapılmadı (kapsam dışı)** |

## 5. Bilinen sınırlar

- Bağımsız denetim, dış test, sertifikasyon, kod imzası/SLSA provenance yok.
- Yalnız Windows x86_64 GNU artefaktı yayınlanır.
- age/OpenPGP uyumluluğu yoktur; güven deposu yalnız parmak izi listesidir.
- Benchmark tek koşu, bellek içi ve rakipsizdir; performans iddiası değildir.
- KMS/HSM, GUI, donanım anahtarı, paralel akış ve metadata gizliliği yoktur.
- OS/allocator/derleyici/bağımlılık kopyaları ve aarch64 GHASH/Polyval zeroize için mutlak
  garanti yoktur; maskeleme/DPA dayanıklılığı yoktur.

## 6. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [docs/INTEROP.md](../docs/INTEROP.md) / [English](../docs/INTEROP.en.md)
- [docs/BENCHMARK.md](../docs/BENCHMARK.md) / [English](../docs/BENCHMARK.en.md)
- [ROADMAP_NEXT.md](../docs/ROADMAP_NEXT.md) / [English](../docs/ROADMAP_NEXT.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [English](../CHANGELOG.md#english)
- [v1.4 sürüm notları](RELEASE_NOTES_v1.4.md) / [English](RELEASE_NOTES_v1.4.en.md)

**Bu yazılım olduğu gibi sunulur; MIT OR Apache-2.0 koşullarıyla sağlanır.**
