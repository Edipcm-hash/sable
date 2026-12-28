# Sable v0.5.0-alpha.1 (Garnet) — ALPHA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v0.5.0-alpha.1.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `v0.5.0-alpha.1`
**Durum:** **ALPHA — bağımsız denetim yok, üretimde kullanmayın.**

v0.5, tel biçimini, kimlik biçimini veya CLI'yi değiştirmez. Bu sürüm **bellek
sertleştirmesi**, **tedarik zinciri politikası** ve **yan kanal ölçümü için keşifsel
bir başlangıç** getirir.

## 1. Kısa ömürlü kilitli tamponlar

- `src/mem.rs`: sayfa hizalı 64 KiB `LockedBuffer`. `mlock` (Unix) / `VirtualLock`
  (Windows) çağrıları `region 4.0.2` crate'inin güvenli API'siyle yapılır;
  `#![forbid(unsafe_code)]` korunur.
- Kullanım alanları:
  - kimlik dosyası oluşturma ve açmada sırrın serileştirilmiş hâli,
  - parça şifreleme/çözmedeki kısa ömürlü düz metin tamponu.
- Tampon bırakılmadan önce `zeroize` edilir, sonra kilit açılır.
- Kilit **en iyi çaba düzeyindedir**: işletim sistemi reddederse (ör. düşük
  `RLIMIT_MEMLOCK`) tampon kullanılmaya devam eder ve kapanışta yine sıfırlanır. Bu
  durumda sayfaların RAM'de kalması garanti edilmez.
- 3 yeni birim testi vardır.

Kapsam dışı: uzun ömürlü anahtar nesneleri, Argon2id belleği, parola tamponları,
çekirdek dump'ları, hibernation, soğuk bellek saldırıları ve bağımlı kütüphanelerin
kendi kopyaları.

CEK/KEK, paylaşılan sırlar, geçici anahtarlar, parola tamponları ve Argon2id belleği
`zeroize` edilir ama kilitlenmez. Şifreleme/çözmede kütüphanenin döndürdüğü ilk geçici
düz metin `Vec` kopyası da kilitli değildir; kilitli tampona kopyalandıktan sonra
sıfırlanır. 16 KiB hizalama 4 KiB/16 KiB sayfalı hedeflere yöneliktir; 64 KiB sayfalı
bir platformda `region::lock` komşu sayfalara yuvarlanabilir.

## 2. Tedarik zinciri politikası

- `deny.toml`: `cargo deny check` için advisory, lisans, ban ve kaynak politikası.
  - RustSec advisory'leri reddedilir.
  - Lisans izin listesi: MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception,
    BSD-2-Clause, BSD-3-Clause, Unicode-3.0. Kök paket `publish = false`
    olduğundan lisans kontrolünde özel paket olarak yok sayılır.
  - Joker sürüm gereksinimleri reddedilir; yinelenen sürümler uyarıdır.
  - Yalnızca crates.io kayıt defterine izin verilir; bilinmeyen git kaynağı reddedilir.
- CI'da ayrı `deny` işi: `EmbarkStudios/cargo-deny-action@v2.1.5`, `command: check`,
  `rust-version: "1.87"` (projenin MSRV'si ile uyumlu).
- `dudect-bencher 0.7.0` dev bağımlılığı eklendi; `sbom.cdx.json` yeniden üretildi
  (Cargo metadata'sından 139 bileşen, 140 bağımlılık düğümü).
- `cargo deny check` yerel olarak `cargo-deny 0.22.3` ile geçti; yalnızca yinelenen
  sürüm uyarıları vardır (ör. `rand` 0.8 ve 0.10, `sha2` 0.10 ve 0.11).

## 3. Yan kanal ölçümüne keşifsel başlangıç

`examples/timing_probe.rs`, `dudect-bencher 0.7.0` ile iki timing probu içerir:

- `x25519_scalar_bit3`: rastgele X25519 skalerlerinde bit 3'ün 0 (Left) veya 1
  (Right) olması; sabit taban noktası. Skaler X25519'da kenetlenir; yine de farklı
  bit desenleri arasında zamanlama farkı aranır.
- `mlkem_decapsulation_valid_vs_invalid`: geçerli ML-KEM-768 şifreli metni (Left) ile
  bir biti değiştirilmiş, örtük reddetme yoluna giren metin (Right).

Çalıştırma:

```powershell
cargo run --release --example timing_probe -- --filter x25519
cargo run --release --example timing_probe -- --filter mlkem
```

**Tek yerel çalıştırma (Windows x64 GNU, release, 20 Aralık 2026):**

| Prob | Örnek (yaklaşık) | max \|t\| | max tau |
|---|---:|---:|---:|
| `x25519_scalar_bit3` | 49.000 | 2,09 | -0,00949 |
| `mlkem_decapsulation_valid_vs_invalid` | 20.000 | 1,55 | 0,01101 |

DudeCT'de geleneksel eşik `|t| > 5`'tir; bu tek çalıştırmadaki değerler eşiğin
altındadır. **Bu bir sabit zamanlılık kanıtı değildir.** Tek örneklem, tek makine ve
yalnızca iki seçilmiş girdi dağılımı vardır; diğer dağılımlar, CPU'lar, derleyiciler
ve işletim sistemleri farklı sonuç verebilir. Bu prob bir yan kanal denetimi,
maskeleme incelemesi veya bağımsız değerlendirme değildir.

## 4. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri | **Windows'ta 34, Unix'te 35** (10 birim, 5 ACVP, 4 CLI, 2 sağlamlık, 9 uçtan uca + Unix'e özel 1 izin testi, 3 imzalı, 1 doküman) |
| ACVP vektörleri | **115 vaka** (ML-KEM-768 60, ML-DSA-65 55) |
| Sable Lab testleri | **14/14** |
| Clippy (`-D warnings`) / fmt | üretim + lab + timing probe temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| GitHub CI | test, ayrı deny, audit ve SBOM artifact adımları |
| Bağımsız doğrulama | [independent-verification-v0.5.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.5.md) |

Bağımsız doğrulama raporu yayından önce eklenmiştir. Testlerin, ACVP
vektörlerinin, `cargo deny` sonucunun veya DudeCT çalıştırmasının geçmesi güvenlik
kanıtı değildir.

## 5. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi, kriptografik yapı ve CLI v0.4.0-alpha.1 ile aynıdır.
- Yeni normal bağımlılık: `region 4.0.2` (MIT; macOS'ta `mach2 0.7.0`).
- Yeni dev bağımlılığı: `dudect-bencher 0.7.0` (MIT OR Apache-2.0).
- SBOM güncellendi: CycloneDX 1.5, kök `sable@0.5.0-alpha.1`; eski SBOM'daki
  bileşen sayısı yeni dev bağımlılıkları nedeniyle artar.
- CI'a ayrı `deny` işi eklendi; test işi ve SBOM drift kontrolü korunur.

## 6. Bilinen sınırlar

- **ALPHA; bağımsız denetim yok.**
- Bellek kilitleme yalnızca yukarıdaki kısa ömürlü tamponlarla sınırlıdır ve en iyi
  çaba düzeyindedir; Windows ACL/DPAPI/TPM/HSM yoktur.
- Kapsamlı yan kanal ölçümü, maskeleme incelemesi ve bağımsız değerlendirme yoktur;
  timing probu keşifseldir.
- İmzalı sürüm ve tekrarlanabilir derleme yoktur. `cargo deny` yinelenen sürümleri
  yalnızca uyarır; bunlar güvenlik açığı eklentisi değildir.
- Kapsamlı libFuzzer kampanyası yoktur; hedefler ve CI fuzz smoke işi mevcuttur.
- Gönderen imzası isteğe bağlıdır; `--from` veya bant dışı doğrulanmış `.sigpub`
  olmadan imza anahtarının sahibi kanıtlanmaz.
- SL-128 laboratuvar hattı üretim dışıdır ve v0.5'te değiştirilmedi.

## 7. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md) / [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [examples/timing_probe.rs](../examples/timing_probe.rs)
- [deny.toml](../deny.toml)
- [sbom.cdx.json](../sbom.cdx.json)
- [lab/docs/research/independent-verification-v0.5.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.5.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
