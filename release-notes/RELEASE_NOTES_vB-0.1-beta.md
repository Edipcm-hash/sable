# Sable vB-0.1 Beta (Mordecai) — BETA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.1-beta.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `vB-0.1-beta`
**Cargo sürümü:** `0.1.0-beta.1`
**Durum:** **BETA — bağımsız denetim yok, üretimde kullanmayın.**

Alpha serisinin ardından beta hattının ilk sürümü. Tel biçimi, kimlik biçimi ve
kriptografik yapı değişmez; bu sürüm performans yolu, bağımsız Sable Lab deposu ve
beta sürüm geleneğini getirir.

## 1. Beta sürüm hattı ve adlandırma

- Görünen sürüm: `vB-0.1 Beta`; git etiketi: `vB-0.1-beta`; Cargo: `0.1.0-beta.1`.
- Sıradaki hat: `vB-0.2 Beta` … `vB-0.9 Beta` (aynı görünür ad/etiket/Cargo eşlemesi).
- vB-0.1 Beta karakteri: **Mordecai** (Regular Show).
- Eski alpha sürümleri ve adları (v0.1 Finn the Human … v0.9 Bubbles) korunur.
- Takma adlar hayran seçimidir; Cartoon Network/Warner Bros. Discovery ile ortaklık
  veya onay ima edilmez.

## 2. Performans: yerinde AEAD ve tampon yeniden kullanımı

- `encrypt_with_rng`: her parça için yeni bir ciphertext `Vec` ayırmak yerine
  `encrypt_in_place_detached` ile parça başına yeniden kullanılan tamponu kullanır.
- `decrypt_with_info`: ciphertext'i yeniden kullanılan bir tampona okur,
  `decrypt_in_place_detached` ile yerinde çözer, düz metni kilitli çıktı tamponuna
  kopyaladıktan sonra geçici düz metni `zeroize` eder.
- `verify_signature`: ciphertext tamponunu parça başına yeniden kullanır.
- Yeni `examples/transform_bench.rs`: bellek içi encrypt/decrypt throughput ölçümü
  (`cargo run --release --example transform_bench -- 4 32`). Dosya sistemini ve CLI
  yükünü içermez; resmi bir benchmark değildir.

### Ölçüm

Aynı Windows x64 GNU makinesi, release profili, 4 tekrarın medyanı; ilk sıcaklık
atışından sonra. Değerler MiB/s ve yaklaşıktır; tek seferlik gürültülü smoke.

| Boyut | v0.9 alpha encrypt | vB-0.1 encrypt | v0.9 alpha decrypt | vB-0.1 decrypt |
|---|---:|---:|---:|---:|
| 32 MiB | ~1.630 | ~1.720 | ~797 | ~1.084 |
| 4 MiB | ~1.336 | ~1.760 | ~436 | ~794–1.285 (yüksek varyans) |

Yorum: 32 MiB'ta encrypt yaklaşık `%6`, decrypt yaklaşık `%36` hızlandı; 4 MiB
ölçümleri daha gürültülü. Bu sayılar farklı makinelerde/derleyicilerde değişebilir.
Doğruluk, mevcut roundtrip/imza/ACVP testleriyle korunur; yeni davranış eklenmedi.

## 3. Sable Lab ayrı bir depo oldu

- Yeni bağımsız depo: <https://github.com/Edipcm-hash/sable-lab>
- `lab/` alt ağacı, git geçmişi korunarak ayrı depoya taşındı; bu ana depodan tamamen
  kaldırıldı.
- Lab deposu kendi README'si, CI'ı (fmt, clippy, test, Python referansı, bağlantı
  kontrolü) ve sürüm notlarına sahiptir.
- SL-128 ve diğer araştırma belgeleri halen deneyseldir; güvenlik iddiası taşımaz.
  Sable kütüphanesi/CLI'ı Lab koduna bağımlı değildir; ana depo CI'ı Lab testlerini
  çalıştırmaz.
- Lab bu sürümle eşzamanlı olarak **`sable-lab vB-0.1-beta` (Mordecai)** etiketiyle
  yayınlanır: <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.1-beta>
- Sable Lab `sl128` crate sürümü (0.2.0) ve SL-128 v0.2 tasarımı değişmedi; bu bir
  depo/CI/sürüm sınırıdır.
- Ana depodaki tüm Lab belge bağlantıları yeni repoya yönlendirildi.

## 4. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri (Sable) | **Windows'ta 35, Unix'te 36** (11 birim; değişmedi) |
| ACVP vektörleri | **115 vaka** |
| Sable Lab testleri | **14/14** (bağımsız sable-lab CI'ında) |
| Clippy (`-D warnings`) / fmt | Sable ve Lab temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| `scripts/check_reproducible.py` | iki release derlemesi bayt-özdeş (kontrollü ortam) |
| GitHub CI (Sable) | test, audit, deny, reproducible (Lab adımları çıkarıldı) |
| GitHub CI (sable-lab) | fmt, clippy, test, Python referansı, bağlantı kontrolü |
| Bağımsız doğrulama | [docs/research/independent-verification-vB-0.1.md](../docs/research/independent-verification-vB-0.1.md) |

## 5. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi ve kriptografik yapı v0.9.0-alpha.1 ile aynıdır.
- Yeni sürüm etiketi/Cargo sürümü dışında kullanıcı komutları ve çıktı sözleşmeleri
  değişmedi; CLI uyarı metni artık `BETA` der.
- Yeni normal veya dev bağımlılığı yoktur; `sbom.cdx.json` kökü `0.1.0-beta.1`
  (CycloneDX 1.5, 139 bileşen, 140 bağımlılık düğümü).
- Sable Lab artık bu deposun bir parçası değildir; ayrı `sable-lab` deposundedir.

## 6. Bilinen sınırlar

- **BETA; bağımsız denetim yok.** Beta adı olgunluk hedefi değil, sürüm hattı adıdır.
- Performans sayıları tek makinede, gürültülü ve yaklaşık ölçümdür; resmi benchmark
  veya farklı platformlar arası garanti değildir.
- `sable verify` yalnızca imza transcript'ini doğrular; AEAD geçerliliği, içerik
  çözülebilirliği, anahtar sahipliği veya tazelik sağlamaz.
- `inspect --json` ve insan okunur `inspect` imzayı doğrulamaz; `signature_verified`
  her zaman `false`'tur.
- Tekrarlanabilirlik yalnızca kontrollü aynı ortamda doğrulandı; imzalı sürüm veya
  ortamlar arası garanti yoktur.
- Kapsamlı yan kanal ölçümü, maskeleme incelemesi ve bağımsız değerlendirme yoktur.
- Bellek kilitleme yalnızca kısa ömürlü tamponlarla sınırlıdır ve en iyi çaba
  düzeyindedir; Windows ACL/DPAPI/TPM/HSM ve uzun ömürlü anahtar kilitleme yoktur.
- Kapsamlı libFuzzer kampanyası yoktur; beş hedef ve smoke işi vardır.
- Karakter adları yalnızca sürüm takma adlarıdır; teknik veya güvenlik iddiası taşımaz.

## 7. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md) / [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [examples/transform_bench.rs](../examples/transform_bench.rs)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab](https://github.com/Edipcm-hash/sable-lab) / [Lab vB-0.1-beta sürüm notları](https://github.com/Edipcm-hash/sable-lab/blob/main/RELEASE_NOTES_vB-0.1-beta.md)
- [lab bağımsız doğrulama raporu](../docs/research/independent-verification-vB-0.1.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
