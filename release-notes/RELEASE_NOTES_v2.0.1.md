# Sable v2.0.1 Beta / Experimental (Terra — ASCII Armor düzeltmesi) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v2.0.1.en.md)

**Tarih:** 27 Aralık 2026  
**Etiket:** `v2.0.1`  
**Cargo sürümü:** `2.0.1` (paket `sable-cli`, binary `sable`)  
**Durum:** **Beta / Experimental — dışarıdan test edilmedi, bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Terra** (yama devamı). v2.0 ASCII armor özelliği için yama sürümü.

## 1. Değişenler

ASCII armor okuyucuları (`decrypt`, `verify`, `inspect`) geçici bir ikili konteynere
çözer. v2.0.0 süreç TEMP dizinini kullanıyordu; TEMP'in kullanılamadığı veya yazılamadığı
sistemlerde (kısıtlı bir Windows ortamında gözlendi), armor dosyası geçerli olsa bile
okuma "Access is denied" ile başarısız oluyordu. v2.0.1 geçici çözülmüş konteyneri önce
armor girdisinin dizininde oluşturur; yalnız bu başarısız olursa sistem TEMP'ine düşer.
Tel biçimi, CLI seçeneği veya JSON alanı değişmedi.

v2.0 sürümü aynı dört platform paketini ve aşağıdaki v2.0.1 yama setini yayınlamaya
devam eder.

## 2. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Rust testleri | 69 Windows / 71 Unix (değişmedi; 2 armor birim testi dahil) |
| Test Me v11 | 86 kontrol, PASS |
| ACVP / SMT / fuzz | 115 / 7 / 180 sn × 7 × 3 OS (değişmedi; v1.8-bağımlılık fuzz run `52090590125`) |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.0.1`, 131 bileşen / 132 düğüm |
| Tekrarlanabilir binary (kontrollü yerel) | `15a6646d447a180ff37518dd6e051c6882f0f904b9a28c5eec1bc4c72f09d256` — **1.636.864 B** |

Bağımsız güvenlik denetimi veya dış test yoktur. Beta / Experimental.

## 3. Varlıklar

- `sable-v2.0.1-windows-x86_64-gnu.zip` (birincil Windows GNU paketi)
- `sable-v2.0.1-linux-x86_64-gnu.zip`
- `sable-v2.0.1-macos-native.zip` (Apple Silicon)
- `sable-v2.0.1-windows-x86_64-msvc.zip`
- `SHA256SUMS`, `RELEASE_MANIFEST.json`, platform manifestleri ve `sbom.cdx.json`

Her ZIP binary, SBOM, sürüm manifesti, README, SECURITY, lisanslar ve bu sürüm
notlarını içerir. İmza paketi yoktur; kod imzalama veya SLSA provenance yoktur. macOS
Intel ve Linux ARM binary'leri henüz yayınlanmıyor.

## 4. Değişmeyenler / açık kalanlar

Sürüm etiketi **Beta / Experimental**; tel v1/v2, CLI, JSON ve v2.0'ın tüm sınırları
değişmedi. Bağımsız denetim/dış test, OpenPGP/RFC 9980, doğrudan SSH alıcı desteği,
crates.io yayını (registry token'ı yok; paket `sable-cli` olarak hazır), Homebrew
tap/winget gönderimi, v3 biçimi, KMS/HSM/donanım anahtarları, paralel parça akışı ve
üretim seviyesinde GUI hâlâ yok.

Bkz. [v2.0 sürüm notları](RELEASE_NOTES_v2.0.md), [STATUS](../docs/STATUS.md),
[SSH_KEYS](../docs/SSH_KEYS.md) ve [INSTALL](../docs/INSTALL.md).

## 5. Bağlantılar

- [README](../README.tr.md) · [Test özeti v2.0.1 (TR)](../docs/assets/test-summary-v2.0.1.tr.png)
- [Güvenlik politikası](../SECURITY.md) · [Uyumluluk](../docs/COMPATIBILITY.md)
- [Tüm sürüm notları](README.md)
