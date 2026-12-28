# Sable vB-0.4 Beta (Benson) — BETA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.4-beta.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `vB-0.4-beta`
**Cargo sürümü:** `0.4.0-beta.1`
**Durum:** **BETA — bağımsız denetim yok, üretimde kullanmayın.**

Beta hattının dördüncü sürümü. Tel biçimi, kimlik biçimi, kriptografik yapı ve CLI
davranışı değişmez. Bu sürüm **Test Me** dış değerlendirme girişimini, **v1.0 Stable
Untested** yol haritasını ve sürüm notlarının tek klasörde toplanmasını getirir.

## 1. Sürüm notları artık tek klasörde

- Tüm sürüm notları [`release-notes/`](README.md) klasörüne taşındı; depo kökü sadeleşti.
- İki dilli indeks: [`release-notes/README.md`](README.md) /
  [`release-notes/README.en.md`](README.en.md).
- Eski 24 sürüm notu + bu sürümün iki notu; tüm dosya içi göreli bağlantılar yeni
  klasör derinliğine göre güncellendi. Kök README ve CHANGELOG bağlantıları da yeni
  yolu gösteriyor.
- Sable Lab deposunda da aynı düzen uygulandı.

## 2. Test Me: dış değerlendiriciler için giriş

- Yeni [`docs/TEST_ME.md`](../docs/TEST_ME.md) / [`docs/TEST_ME.en.md`](../docs/TEST_ME.en.md):
  Sable'ı kendi ortamında denemek, kırmaya çalışmak ve raporlamak isteyenler için
  L0–L7 düzeylerinde bir değerlendirme yol haritası, işlevsel kontrol listesi,
  dayanıklılık fikirleri, iyi rapor biçimi ve bilinen sınırlar.
- Yeni [`scripts/test_me.py`](../scripts/test_me.py): yalnız standard kütüphaneyle
  çalışan black-box smoke betiği. Geçici klasörde sentetik veriyle **43 kontrol**:
  iki kimlik, 70.000 baytlık imzalı v2 şifreleme/çözme (64 KiB parça sınırı), JSON
  doğrulama/inceleme, yanlış alıcı/parola/sabitlenen gönderen reddi, gövde/imza
  bozulması, imzasız v1 yolu, çıktı üzerine yazma koruması ve kimlik metadatası.
- Kullanım: `cargo build --release --locked --offline` sonra
  `python scripts/test_me.py --binary target/release/sable.exe` (Unix'te `sable`).
- Bu bir **işlevsel duman testidir**; bağımsız güvenlik denetimi, fuzz kampanyası veya
  yan kanal kanıtı değildir. Gerçek sırlarla değil, sentetik/yedeklenmiş verilerle ve
  izole ortamda çalıştırılmalıdır.

## 3. v1.0 Stable Untested yol haritası

- Yeni [`docs/ROADMAP_v1.0_STABLE_UNTESTED.md`](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md) /
  [English](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md).
- **vB-0.9 Beta sonrası** için hedeflenen yol haritası: vB-0.5 dayanıklılık/fuzz,
  vB-0.6 tedarik zinciri/sürüm, vB-0.7 yan kanal/bellek, vB-0.8 API/biçim dondurma
  adayı, vB-0.9 sürüm adayı.
- **Stable**, biçim/API/sürüm disiplininin dondurulması hedefidir; **Untested**,
  bağımsız dış değerlendirme/denetim yapılmamış olmasıdır. Dışarıdan test edilmeden
  "audited", "safe" veya "production-ready" iddiası yapılmayacak; başlık `Untested`
  ve "üretimde kullanmayın" uyarısı korunacak.
- Yol haritası giriş kapısı, sürüm günü kontrol listesi, risk/durma koşulları ve
  v1.0 sonrası değerlendirme adımlarını içerir.

## 4. Sable Lab vB-0.4

- `sl128/tests/sl128.rs`: planlı çözme API'si için rastgele blok regresyon testi
  (`scheduled_api_matches_one_shot_across_random_blocks`) eklendi. 256 rastgele blokta
  `encrypt_block_with_schedule`/`decrypt_block_with_schedule` sonuçları tek-atışlık
  API ile karşılaştırılır.
- Lab test sayısı **15** (7 kütüphane + 8 entegrasyon); KAT 9/9 ve Python referansı
  9/9. Lab sürüm notları da `release-notes/` klasörüne taşındı; indeks eklendi.
- `sl128` crate sürümü 0.2.1 ve SL-128 v0.2 tasarımı değişmez.
- Lab sürümü aynı gün ve aynı `vB-0.4-beta` etiketiyle eşzamanlı yayınlanır:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.4-beta>

## 5. Sürüm adı

- vB-0.4 Beta karakteri: **Benson** (Regular Show).
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby),
  vB-0.3 (Darwin Watterson) ve vB-0.4 (Benson) adları korunur.
- Takma adlar hayran seçimidir; Cartoon Network/Warner Bros. Discovery ile ortaklık
  veya onay ima edilmez.

## 6. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri (Sable Rust) | **Windows'ta 37, Unix'te 38** (12 birim + 1 deterministik KAT testi; Unix'e özel izin testi dahil); bu sürümde değişmedi |
| Test Me smoke | **43 kontrol** (`scripts/test_me.py`) |
| ACVP vektörleri | **115 vaka** |
| Sable Lab testleri | **15/15** (7 kütüphane + 8 entegrasyon); Python referansı 9/9 |
| Clippy (`-D warnings`) / fmt | Sable ve Lab temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| `scripts/check_reproducible.py` | iki release derlemesi bayt-özdeş (kontrollü ortam) |
| GitHub CI (Sable) | test, audit, deny, reproducible |
| GitHub CI (sable-lab) | fmt, clippy, test, Python referansı, bağlantı kontrolü |
| Bağımsız doğrulama | [docs/research/independent-verification-vB-0.4.md](../docs/research/independent-verification-vB-0.4.md) |

## 7. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi ve kriptografik yapı vB-0.3 Beta ile aynıdır.
- Yeni normal veya dev bağımlılığı yoktur; `sbom.cdx.json` kökü `0.4.0-beta.1`
  (CycloneDX 1.5, 139 bileşen, 140 bağımlılık düğümü).
- Rust test sayısı değişmedi; Test Me betiği yalnız standart Python kütüphanesidir.
- `verify_signature`, JSON çıktıları, deterministik KAT'ler, fuzz hedefleri,
  `cargo deny`, SBOM drift ve `reproducible` CI işi korunur.

## 8. Bilinen sınırlar

- **BETA; bağımsız denetim yok.** Beta adı olgunluk hedefi değil, sürüm hattı adıdır.
- Test Me betiği dar bir black-box duman testidir; güvenlik denetimi değildir. Onu
  gerçek sırlarla veya üretim anahtarlarıyla çalıştırmayın.
- v1.0 Stable Untested henüz bir sürüm değildir; yalnızca yol haritasıdır. "Untested"
  etiketi, bağımsız dış test yapılmadığını açıkça belirtir.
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
  paylaşılan sır/IKM tamponları kilitli değildir. Kilit en iyi çaba düzeyidir.

## 9. Kaynaklar

- [README.tr.md](../README.tr.md) / [README.md](../README.md)
- [release-notes/README.md](README.md) / [release-notes/README.en.md](README.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/TEST_ME.md](../docs/TEST_ME.md) / [docs/TEST_ME.en.md](../docs/TEST_ME.en.md)
- [docs/ROADMAP_v1.0_STABLE_UNTESTED.md](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md) /
  [English](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md)
- [scripts/test_me.py](../scripts/test_me.py)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md) / [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.4-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.4-beta)
- [Bağımsız doğrulama raporu](../docs/research/independent-verification-vB-0.4.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
