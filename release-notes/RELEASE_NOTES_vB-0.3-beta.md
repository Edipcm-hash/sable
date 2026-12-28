# Sable vB-0.3 Beta (Darwin Watterson) — BETA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.3-beta.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `vB-0.3-beta`
**Cargo sürümü:** `0.3.0-beta.1`
**Durum:** **BETA — bağımsız denetim yok, üretimde kullanmayın.**

Beta hattının üçüncü sürümü. Tel biçimi, kimlik biçimi, kriptografik yapı ve CLI
davranışı değişmez. Bu sürüm **kısa ömürlü anahtar malzemesinin kilitli belleğe
alınmasını** ve Sable Lab'daki **önceden hesaplanan anahtar programıyla çözme API'sini**
getirir.

## 1. Bellek sertleştirmesi: LockedKey ile CEK/KEK kilitleme

- `src/mem.rs` içindeki kilitli bellek yapısı `LockedBytes<N>` olarak genelleştirildi:
  - `LockedBuffer`: 64 KiB kullanılabilir alan; parça düz metni ve kimlik sırrı
    serileştirmesi için kullanılmaya devam eder.
  - `LockedKey`: 4 KiB kullanılabilir alan (16 KiB hizalı ayırma); artık geçici
    **içerik anahtarı (CEK)** ve **anahtar sarma anahtarı (KEK)** burada tutulur.
- Bu tamponlar 16 KiB hizalıdır ve `mlock`/`VirtualLock` ile kilitlenmeye çalışılır;
  kilit reddedilirse bile `zeroize` geçerlidir. Drop önce kullanılabilir payload'ı
  sıfırlar, sonra kilidi bırakır; hizalama dolgusu kullanılmaz ve sır taşımaz.
- CEK/KEK artık yalnızca `Zeroizing` heap dizisi değil; şifreleme ve çözme sıcak
  yollarındaki bu kısa ömürlü anahtarlar için sayfa hizalı kilitli bellek kapsamı
  genişletildi.
- Yeni birim testi `LockedKey` kullanımını kapsar. Kapsam sınırı: uzun ömürlü
  `Identity`/`SigningIdentity` nesneleri, Argon2id çalışma belleği, `shared_x`/`shared_ml`
  ve `ikm` hâlâ `Zeroizing`/kütüphane sorumluluğundadır; Windows ACL/DPAPI/TPM/HSM
  entegrasyonu yoktur.

### Performans kontrolü

Aynı Windows x64 GNU makinesi, release profili, `examples/transform_bench.rs`, 4/32 MiB,
4 tekrar medyanı, 3 seri çalıştırma. 32 MiB encrypt ≈1.704–1.742 MiB/s, decrypt
≈1.068–1.149 MiB/s; vB-0.2'deki ≈1.71/1.08 MiB/s aralığıyla koşu gürültüsü içinde.
Kilitli anahtar ayırmalarının ölçülebilir bir gerileme yaratmadığı görüldü; bu bir
resmi benchmark veya platformlar arası garanti değildir.

## 2. Sable Lab vB-0.3

- `sl128::decrypt_block_with_schedule(cipher, &schedule)` API'si eklendi;
  `decrypt_block` artık bunu çağırır. Aynı anahtarla çok blok çözerken anahtar
  programı genişletmesi yeniden kullanılabilir.
- `sl128/examples/throughput.rs` artık one-shot (her çağrıda plan genişletme) ve
  önceden hesaplanan plan ölçümlerini birlikte raporlar.
- `sl128` crate sürümü **0.2.1**; SL-128 v0.2 tasarımı, KAT dosyaları ve 9 vektör
  değişmez. KAT testi planlı çözme yolunu da doğrular; test sayısı 14'te kalır.
- Lab sürümü aynı gün ve aynı `vB-0.3-beta` etiketiyle eşzamanlı yayınlanır:
  <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.3-beta>
- Lab bağımsız araştırma hattıdır; güvenlik iddiası yoktur ve Sable üretim kodu
  tarafından kullanılmaz.

## 3. Sürüm adı

- vB-0.3 Beta karakteri: **Darwin Watterson** (The Amazing World of Gumball).
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby) ve
  vB-0.3 (Darwin Watterson) adları korunur.
- Takma adlar hayran seçimidir; Cartoon Network/Warner Bros. Discovery ile ortaklık
  veya onay ima edilmez.

## 4. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri (Sable) | **Windows'ta 37, Unix'te 38** (12 birim + 1 deterministik KAT testi; Unix'e özel izin testi dahil) |
| ACVP vektörleri | **115 vaka** |
| Sable Lab testleri | **14/14** (bağımsız sable-lab CI'ında); Python referansı 9/9 |
| Clippy (`-D warnings`) / fmt | Sable ve Lab temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| `scripts/check_reproducible.py` | iki release derlemesi bayt-özdeş (kontrollü ortam) |
| GitHub CI (Sable) | test, audit, deny, reproducible |
| GitHub CI (sable-lab) | fmt, clippy, test, Python referansı, bağlantı kontrolü |
| Bağımsız doğrulama | [docs/research/independent-verification-vB-0.3.md](../docs/research/independent-verification-vB-0.3.md) |

## 5. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi ve kriptografik yapı vB-0.2 Beta ile aynıdır.
- Yeni normal veya dev bağımlılığı yoktur; `sbom.cdx.json` kökü `0.3.0-beta.1`
  (CycloneDX 1.5, 139 bileşen, 140 bağımlılık düğümü).
- `verify_signature`, JSON çıktıları, deterministik KAT'ler, fuzz hedefleri,
  `cargo deny`, SBOM drift ve `reproducible` CI işi korunur.

## 6. Bilinen sınırlar

- **BETA; bağımsız denetim yok.** Beta adı olgunluk hedefi değil, sürüm hattı adıdır.
- `LockedKey` yalnızca geçici CEK/KEK kapsamını genişletir; uzun ömürlü anahtarlar,
  Argon2id belleği, paylaşılan sır/IKM ara tamponları ve bağımlılıkların kopyaları
  bu kapsamda kilitli değildir. Hibernation, çekirdek dökümü ve ayrıcalıklı bellek
  erişimi kapsam dışıdır.
- Kilit başarısız olabilir (`mlock`/`VirtualLock` en iyi çaba); bu durumda güvenilen
  özellik `zeroize`'dur.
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
- Kapsamlı libFuzzer kampanyası yoktur; beş hedef ve smoke işi vardır.

## 7. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md) / [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [src/mem.rs](../src/mem.rs) / [src/container.rs](../src/container.rs)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.3-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.3-beta)
- [Bağımsız doğrulama raporu](../docs/research/independent-verification-vB-0.3.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
