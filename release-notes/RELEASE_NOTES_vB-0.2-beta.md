# Sable vB-0.2 Beta (Rigby) — BETA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.2-beta.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `vB-0.2-beta`
**Cargo sürümü:** `0.2.0-beta.1`
**Durum:** **BETA — bağımsız denetim yok, üretimde kullanmayın.**

Beta hattının ikinci sürümü. Tel biçimi, kimlik biçimi, kriptografik yapı ve CLI
davranışı değişmez. Bu sürüm **deterministik konteyner/AEAD bilinen-cevap testlerini**
ve Sable Lab'daki yeni **SL-128 throughput** örneğini getirir.

## 1. Deterministik konteyner bilinen-cevap (KAT) testleri

- Yeni [`tests/known_answer.rs`](../tests/known_answer.rs): test içinde tanımlı sabit
  SplitMix64 akışıyla kimlik, dosya anahtarı, nonce ve KEM rastgeleliği bayt-bayt
  tekrarlanabilir yapılır; yeni bağımlılık eklenmez.
- Üç altın SHA-256 özeti doğrulanır:

| Vaka | Konteyner boyutu | SHA-256 |
|---|---|---|
| unsigned, küçük (41 bayt) | 1.297 B | `1a2354eb35b1bf0ed586a4906ebfcd8d76da8e993fb7cb4f6b73d8cb4c9b3159` |
| unsigned, 64 KiB+1 sınırı | 66.814 B | `55a86069390223fa1382e76450eeb32981882e87fe0b97e1c118c6b2c2ce64b6` |
| signed, küçük (41 bayt) | 6.662 B | `efbe30716b4ec224906d716a96836210c8ab91baa128b7fbdb918e3933be80b9` |

- Her vaka ayrıca `inspect` başlık sürümü/alıcı kimliği, `decrypt` roundtrip'i ve
  imzalı vagada `verify_signature` sonucuyla doğrulanır.
- Bu KAT'ler Sable'ın konteyner/çerçeve/AEAD yolunun regresyon vektörleridir;
  ML-KEM/ML-DSA ACVP testlerinin (`tests/acvp.rs`, 115 vaka) yerini almaz.

## 2. Sable Lab vB-0.2

- Bağımsız `sable-lab` deposunda yeni `sl128/examples/throughput.rs`: 128 bitlik
  blok şifreleme/çözme hızı smoke örneği (anahtar programı genişletmesi dahil).
- Lab README'leri ve `RELEASE_NOTES_vB-0.2-beta` notları yeni örnek ve sürümle
  güncellendi.
- Lab sürümü aynı gün ve aynı `vB-0.2-beta` etiketiyle eşzamanlı yayınlanır:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.2-beta>
- SL-128 v0.2 tasarımı, KAT dosyaları ve `sl128` crate sürümü (0.2.0) değişmedi;
  Lab hâlâ deneysel araştırma hattıdır, güvenlik iddiası yoktur ve Sable'dan
  bağımsızdır.

## 3. Sürüm adı

- vB-0.2 Beta karakteri: **Rigby** (Regular Show).
- Tüm beta/alpha adları korunur: v0.1 (Finn the Human) … v0.9 (Bubbles),
  vB-0.1 (Mordecai), vB-0.2 (Rigby).
- Takma adlar hayran seçimidir; Cartoon Network/Warner Bros. Discovery ile ortaklık
  veya onay ima edilmez.

## 4. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri (Sable) | **Windows'ta 36, Unix'te 37** (11 birim + 1 deterministik KAT testi; Unix'e özel izin testi dahil) |
| ACVP vektörleri | **115 vaka** |
| Sable Lab testleri | **14/14** (bağımsız sable-lab CI'ında); Python referansı 9/9 |
| Clippy (`-D warnings`) / fmt | Sable ve Lab temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| `scripts/check_reproducible.py` | iki release derlemesi bayt-özdeş (kontrollü ortam) |
| GitHub CI (Sable) | test, audit, deny, reproducible |
| GitHub CI (sable-lab) | fmt, clippy, test, Python referansı, bağlantı kontrolü |
| Bağımsız doğrulama | [docs/research/independent-verification-vB-0.2.md](../docs/research/independent-verification-vB-0.2.md) |

## 5. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi ve kriptografik yapı vB-0.1 Beta ile aynıdır.
- Yeni normal veya dev bağımlılığı yoktur; `sbom.cdx.json` kökü `0.2.0-beta.1`
  (CycloneDX 1.5, 139 bileşen, 140 bağımlılık düğümü).
- `verify_signature`, JSON çıktıları, fuzz hedefleri, `cargo deny`, SBOM drift ve
  `reproducible` CI işi korunur.

## 6. Bilinen sınırlar

- **BETA; bağımsız denetim yok.** Beta adı olgunluk hedefi değil, sürüm hattı adıdır.
- KAT'ler deterministik regresyon vektörleridir; güvenlik kanıtı veya resmi ACVP
  sertifikasyonu değildir.
- Kapsamlı KAT'ler tüm platformlarda aynı sonucu verir; yine de kapsamlı fuzzing
  kampanyası ve bağımsız denetim yoktur.
- `sable verify` yalnızca imza transcript'ini doğrular; AEAD geçerliliği, içerik
  çözülebilirliği, anahtar sahipliği veya tazelik sağlamaz.
- Performans sayıları tek makinede, gürültülü ve yaklaşık ölçümdür; resmi benchmark
  veya platformlar arası garanti değildir.
- Tekrarlanabilirlik yalnızca kontrollü aynı ortamda doğrulandı; imzalı sürüm veya
  ortamlar arası garanti yoktur.
- Kapsamlı yan kanal ölçümü, maskeleme incelemesi ve bağımsız değerlendirme yoktur.
- Bellek kilitleme yalnızca kısa ömürlü tamponlarla sınırlıdır ve en iyi çaba
  düzeyindedir; Windows ACL/DPAPI/TPM/HSM ve uzun ömürlü anahtar kilitleme yoktur.

## 7. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md) / [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [tests/known_answer.rs](../tests/known_answer.rs)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.2-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.2-beta)
- [Bağımsız doğrulama raporu](../docs/research/independent-verification-vB-0.2.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
