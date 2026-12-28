# Sable vB-0.5 Beta (Courage) — BETA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.5-beta.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `vB-0.5-beta`
**Cargo sürümü:** `0.5.0-beta.1`
**Durum:** **BETA — bağımsız denetim yok, üretimde kullanmayın.**

Beta hattının beşinci sürümü. Tel biçimi, kimlik biçimi, kriptografik yapı ve CLI
davranışı değişmez. v1.0 yol haritasının **dayanıklılık ve fuzz derinliği** adımına
başlangıç: geçerli bir imzalı konteyneri hedefleyen yeni fuzz hedefi ve deterministik
regresyon ağının imza yoluna genişletilmesi.

## 1. Fuzz derinliği: `valid_mutations` hedefi

- Yeni [`fuzz/fuzz_targets/valid_mutations.rs`](../fuzz/fuzz_targets/valid_mutations.rs):
  - Çalışma süreci içinde bir kez geçerli bir imzalı v2 konteyner ve alıcı kimliği
    üretir.
  - Fuzz girdisini bu geçerli baytlar üzerine **XOR mutasyonu** olarak uygular.
  - Aynı girdi üzerinde `inspect`, `verify_signature` ve `decrypt_with_info` yollarını
    çalıştırır.
  - Böylece tamamen rastgele girdinin nadiren geçebildiği başlık/KEM/AEAD doğrulama
    sonrası ayrıştırma yollarına erişim hedeflenir.
- Fuzz smoke workflow'u artık **altı** hedefi çalıştırır: `inspect`, `decrypt`,
  `public_keys`, `identity`, `verify`, `valid_mutations`.
- Fuzz README'leri (TR/EN) yeni hedefi ve yerel çalıştırma komutunu belgeler.
  Hedeflerin derlendiği Windows GNU üzerinde `cargo check --manifest-path fuzz/Cargo.toml
  --offline --locked --bins` ile doğrulandı; libFuzzer'ın kendisi Windows GNU'da
  bağlanamadığından gerçek kapsam güdümlü koşu için Linux/macOS veya CI smoke gerekir.
- Kapsamlı/uzun fuzz kampanyası hâlâ yoktur; bu hedef kapsamı derinleştirmeye yardımcı
  olan bir başlangıçtır.

## 2. Deterministik dayanıklılık ağı

- [`tests/robustness.rs`](../tests/robustness.rs): mutasyonlu ve rastgele girdi
  döngülerinde `inspect` ve `decrypt_with_info` yanında artık `verify_signature` de
  çağrılır. Aynı girdi kümesi imza ayrıştırma/doğrulama yolunu da tarar.
- Test sayısı değişmedi: Windows'ta **37**, Unix'te **38** (12 birim + 1 deterministik
  KAT testi; Unix'e özel izin testi dahil). Test Me smoke **43 kontrol**.

## 3. Sable Lab vB-0.5

- Yeni `sl128::decrypt_block_reduced_with_schedule(cipher, &schedule, rounds)` API'si;
  `decrypt_block_reduced` bunu kullanır. İndirgenmiş turlarda planlı çözme için
  `expand_key` sonucu yeniden kullanılabilir.
- 64 rastgele blok × 10 tur değerinde (0,1,2,3,4,7,8,16,31,32) planlı ve tek-atışlık
  çözmenin eşdeğerliğini doğrulayan regresyon testi eklendi.
- Lab test sayısı **16** (7 kütüphane + 9 entegrasyon); `sl128` crate sürümü **0.2.2**.
  SL-128 v0.2 tasarımı ve KAT vektörleri değişmez.
- Lab sürümü aynı gün ve aynı `vB-0.5-beta` etiketiyle eşzamanlı yayınlanır:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.5-beta>

## 4. Sürüm adı

- vB-0.5 Beta karakteri: **Courage** (Courage the Cowardly Dog).
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby),
  vB-0.3 (Darwin Watterson), vB-0.4 (Benson) ve vB-0.5 (Courage) adları korunur.
- Takma adlar hayran seçimidir; Cartoon Network/Warner Bros. Discovery ile ortaklık
  veya onay ima edilmez.

## 5. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri (Sable Rust) | **Windows'ta 37, Unix'te 38** (12 birim + 1 deterministik KAT testi; Unix'e özel izin testi dahil) |
| Test Me smoke | **43 kontrol** (`scripts/test_me.py`) |
| ACVP vektörleri | **115 vaka** |
| Sable Lab testleri | **16/16** (7 kütüphane + 9 entegrasyon); Python referansı 9/9 |
| Fuzz hedefleri | Altı hedef: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations`; Windows GNU `cargo check --bins` başarılı |
| Clippy (`-D warnings`) / fmt | Sable ve Lab temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| `scripts/check_reproducible.py` | iki release derlemesi bayt-özdeş (kontrollü ortam) |
| GitHub CI (Sable) | test, audit, deny, reproducible |
| GitHub CI (sable-lab) | fmt, clippy, test, Python referansı, bağlantı kontrolü |
| Bağımsız doğrulama | [docs/research/independent-verification-vB-0.5.md](../docs/research/independent-verification-vB-0.5.md) |

## 6. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi ve kriptografik yapı vB-0.4 Beta ile aynıdır.
- Yeni normal veya dev bağımlılığı yoktur; `sbom.cdx.json` kökü `0.5.0-beta.1`
  (CycloneDX 1.5, 139 bileşen, 140 bağımlılık düğümü).
- Test sayıları (Sable Rust 37/38, Test Me 43) değişmedi; Lab 15 → **16**.
- `verify_signature`, JSON çıktıları, deterministik KAT'ler, fuzz hedefleri,
  `cargo deny`, SBOM drift ve `reproducible` CI işi korunur.

## 7. Bilinen sınırlar

- **BETA; bağımsız denetim yok.** Beta adı olgunluk hedefi değil, sürüm hattı adıdır.
- Yeni fuzz hedefi kapsamı derinleştirmeye yardımcı olur; kapsamlı veya uzun süreli
  bir fuzz kampanyası yapıldığı iddia edilmez. Fuzz smoke ve kapsam güdümlü fuzzing
  hâlâ sınırlıdır.
- Test Me betiği dar bir black-box duman testidir; güvenlik denetimi değildir.
- v1.0 Stable Untested yalnızca yol haritasıdır; "Untested" dışarıdan bağımsız test
  yapılmadığını açıkça belirtir.
- KAT'ler deterministik regresyon vektörleridir; güvenlik kanıtı veya resmi ACVP
  sertifikasyonu değildir.
- `sable verify` yalnızca imza transcript'ini doğrular; AEAD geçerliliği, içerik
  çözülebilirliği, anahtar sahipliği veya tazelik sağlamaz.
- Performans sayıları tek makinede, gürültülü ve yaklaşık ölçümdür; resmi benchmark
  veya platformlar arası garanti değildir.
- Tekrarlanabilirlik yalnızca kontrollü aynı ortamda doğrulandı; imzalı sürüm veya
  ortamlar arası garanti yoktur.
- Kapsamlı yan kanal ölçümü, maskeleme incelemesi ve bağımsız değerlendirme yoktur;
  DudeCT probları keşifseldir.
- `LockedKey` yalnızca geçici CEK/KEK kapsar; uzun ömürlü anahtarlar, Argon2id belleği,
  paylaşılan sır/IKM tamponları kilitli değildir. Kilit en iyi çaba düzeyindedir.

## 8. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.md](README.md) / [release-notes/README.en.md](README.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/TEST_ME.md](../docs/TEST_ME.md) / [docs/TEST_ME.en.md](../docs/TEST_ME.en.md)
- [docs/ROADMAP_v1.0_STABLE_UNTESTED.md](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md) /
  [English](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md)
- [fuzz/README.tr.md](../fuzz/README.tr.md) / [fuzz/README.md](../fuzz/README.md)
- [fuzz/fuzz_targets/valid_mutations.rs](../fuzz/fuzz_targets/valid_mutations.rs)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.5-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.5-beta)
- [Bağımsız doğrulama raporu](../docs/research/independent-verification-vB-0.5.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
