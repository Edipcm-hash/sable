# Sable v1.0 Stable Untested (Robin) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v1.0.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `v1.0.0`
**Cargo sürümü:** `1.0.0`
**Durum:** **Stable Untested — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad (geriye dönük):** **Robin** (Teen Titans). Ad tutarlılığı için 27 Aralık 2026'da
eklendi; özgün v1.0.0 etiketi ve artefaktları değişmedi. Hayran seçimidir; DC Comics veya
Warner Bros. Discovery ile ortaklık/onay ima etmez.

vB-0.9 Beta sonrası ilk kararlı sürüm adayı. "Stable", tel/kimlik biçimleri ile CLI JSON
sözleşmesinin ve sürüm disiplininin dondurulması hedefini; "Untested" ise dışarıdan
bağımsız güvenlik denetimi veya kapsamlı dış değerlendirme olmadığını ifade eder.
**Bu bir güvenlik onayı veya üretime hazırlık iddiası değildir.**

## 1. Dondurma ve uyumluluk

- Tel biçimi v1/v2, kimlik biçimi v1/v2, CLI komutları ve
  `inspect/verify/identity --json` alan kümeleri **v1.0'da donduruldu**. 1.0.x
  düzeltmeleri bu biçimleri korur; değişiklik yeni bir major sürüm gerektirir.
- Yeni komut, biçim, primitif veya JSON alanı eklenmedi. v1.0 değişiklikleri düzeltme,
  sağlamlaştırma, performans ve belgedir.
- Ayrıntılı sözleşmeler: [COMPATIBILITY.md](../docs/COMPATIBILITY.md) /
  [English](../docs/COMPATIBILITY.en.md) ve [JSON_CONTRACT.md](../docs/JSON_CONTRACT.md) /
  [English](../docs/JSON_CONTRACT.en.md).

## 2. Performans ve bellek optimizasyonu

- Decrypt artık tüm parçalar için tek bir `LockedBuffer` kullanıyor; şifreli metin
  doğrudan bu kilitli tampona okunuyor, AES-256-GCM etiketi ayrı yığında tutuluyor ve
  parça kimlik doğrulaması/çözme **yerinde** yapılıyor. Düz metin sıradan heap
  `Vec`'ine kopyalanmıyor.
- Encrypt plaintext'i kilitli tamponda yerinde şifreliyor; ayrı ciphertext `Vec`'i ve
  kopyası kaldırıldı. 5 baytlık parça çerçevesi tek yazımla çıkıyor.
- Parça AAD'si tek bir `Vec` içinde yeniden kullanılıyor; `verify_signature` alım
  tamponu bir kez ayrılıyor. Nonce/AAD/transcript/KDF/KEM parametreleri değişmedi.
- **Kontrollü A/B sonucu** (Windows 11, Intel Core Ultra 7 265F, rustc 1.100.0,
  x86_64-pc-windows-gnu, in-memory API, 7 dönüşümlü proses çifti, 1–32 MiB):
  - Encrypt: **+3,5% – +10,1%**
  - Decrypt: **+33,3% – +135,3%** (baseline decrypt parça başına kilitli tampon
    ayırma/kilitleme dalgalanmasından etkileniyordu; optimize decrypt ~1,8 GiB/s)
- Ham veri, yöntem ve sınırlar:
  [v1.0-performance-notes.md](../docs/research/v1.0-performance-notes.md) /
  [English](../docs/research/v1.0-performance-notes.en.md). Tek makine/in-memory;
  imzalı konteyner, Argon2id ve CLI I/O kapsam dışı.

## 3. Güvenlik/sağlamlaştırma düzeltmeleri

- **`--force` güvenliği:** mevcut çıktı yolu normal dosya değilse (dizin, bağlantı vb.)
  artık baştan ve commit aşamasında reddedilir; eski çıktı yedeklenip yerine dosya
  konmaz. Dizin içeriği korunur; regresyon testleri encrypt+decrypt içindir.
- **Bellek hijyeni:** Argon2id çalışma blokları artık çağıranın sahip olduğu
  `Vec<Block>` ile yönetiliyor ve başarı/hata yollarında sıfırlanıyor. `aes` crate'inin
  `zeroize` özelliği AES tur anahtarlarını temizliyor; bu derleme zamanı
  `ZeroizeOnDrop` assert'iyle korunuyor. GHASH/Polyval, HKDF/HMAC iç durumu ve
  bağımlılık kopyaları için garanti verilmez; belgeler buna göre düzeltildi.
- **Anahtar yazıcıları:** `write_identity_file`, `write_public_key_file`,
  `write_signer_public_file` artık mevcut dosyanın üzerine yazmıyor
  (`persist_noclobber`); keygen'in check-then-write yarışı kapatıldı.
- **Paketleme:** binary tek okumadan arşive/manifeste/checksum'a giriyor; arşiv bellekte
  oluşturuluyor ve checksum'lar yazılan baytlardan hesaplanıyor. `SHA256SUMS` Windows'ta
  da **LF** satır sonuyla yazılıyor. Tag/version denetimi `v1.0.0` gibi final etiketlerini
  destekliyor; v1.0 manifest uyarısı `Stable Untested` olur.
- **SBOM doğrulama:** yanlış JSON tipleri artık traceback yerine kontrollü hata verir;
  bileşen listesi boş olamaz, tüm bileşenler kökten ulaşılabilir olmalıdır.
- **Tekrarlanabilirlik:** `check_reproducible.py --bundle-dir` LF checksum'ları,
  manifest binary hash/boyutunu ve arşiv içindeki binary/SBOM/manifestin bayt-eşitliğini
  doğrular.
- İnceleme bulgularının ayrıntısı ve kalan riskler bu notun 6. bölümündedir.

## 4. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Üretim testleri (Sable Rust) | **Windows'ta 38, Unix'te 39** (12 birim + 5 ACVP + 4 CLI + 2 sağlamlık + 9 uçtan uca + 3 imzalı konteyner + 1 deterministik KAT + 1 JSON sözleşme + 1 doküman; Unix'e özel izin testi dahil) |
| Test Me v2 smoke | **43 kontrol** PASS |
| ACVP vektörleri | **115 vaka** |
| Sable Lab | **19/19** test (7 kütüphane + 12 entegrasyon), Python 9/9 |
| SBOM | CycloneDX 1.5, kök `sable@1.0.0`, 139 bileşen / 140 düğüm, yapısal + şema doğrulaması |
| Tekrarlanabilir binary | `a14bdafe0e8c91027d1d92439b012153971ab05b73c665408b04bf32dbb80485` — 1.379.840 B; iki build bayt-özdeş (kontrollü ortam) |
| Paketleme | `sable-v1.0.0-windows-x86_64-gnu.zip`, `RELEASE_MANIFEST.json`, `SHA256SUMS`, `sbom.cdx.json` (yayınla birlikte) |
| Clippy (`-D warnings`) / fmt / Linux check / `cargo deny` | temiz |
| GitHub CI (Sable) | test, audit, deny, reproducible, windows-test; SBOM şema/paketleme smoke'u |
| GitHub CI (sable-lab) | fmt, clippy, test, Python referansı, bağlantı kontrolü |
| Bağımsız doğrulama | [docs/research/independent-verification-v1.0.md](../docs/research/independent-verification-v1.0.md) |
| Giriş kapısı kanıtları | [V1_RELEASE_CHECKLIST.md](../docs/V1_RELEASE_CHECKLIST.md) / [English](../docs/V1_RELEASE_CHECKLIST.en.md) |

## 5. Sable Lab v1.0

- Lab sürümü **v1.0.0** etiketiyle aynı gün eşzamanlı yayınlanır; yeni özellik yoktur.
- `sl128` sürümü 0.2.2 ve SL-128 v0.2 tasarımı değişmez; Lab test sayısı **19**,
  Python referansı 9/9.
- SL-128 deneysel araştırma şifresidir; güvenlik iddiası veya üretim kullanımı yoktur.

## 6. Bilinen sınırlar ve açık riskler

- **Lisans seçilmedi (`publish = false`, no `LICENSE`):** tüm haklar saklıdır. Ticari/
  kamuya açık kullanım için lisans kararı ayrıca verilmelidir; bu sürüm kullanım hakkı
  vermez.
- **Dış test/denetim yok:** bağımsız dış değerlendirme, denetim, dış ölçüm veya
  sertifikasyon yoktur. "Stable Untested" güvenlik onayı değildir.
- **Kod imzası/SLSA yok:** yalnız Windows x86_64 GNU artefaktı yayınlanır; diğer
  platformlar için ayrı derleme gerekir.
- **Yan kanal/bellek:** DudeCT probları keşifseldir; kapsamlı ölçüm, maskeleme ve uzman
  incelemesi yoktur. Kısa ömürlü tampon kilitleri en iyi çaba düzeyindedir; uzun ömürlü
  anahtarlar, Argon2id belleği ve shared/IKM tamponları kilitli değildir.
- **Kalan bellek sınırı:** GHASH/Polyval, HKDF/HMAC iç durumu ve bağımlılık kopyaları
  için silinme garantisi yoktur. Ayrıntı: [SECURITY.md](../SECURITY.md) /
  [SECURITY.en.md](../SECURITY.en.md).
- **Kapsam:** uzun/çoklu ortam fuzz kampanyası, SMT/formel doğrulama, resmi tam
  ACVP/FIPS sertifikasyonu, Windows ACL/DPAPI/TPM/HSM yoktur.
- **Bilinen açık teknik borç:** `cargo deny` 12 duplicate uyarısı verir; performans
  ölçümleri tek makine/in-memory API içindir; Lab `sl128` deneysel araştırmadır.
- **v1.0.0 bir başlangıçtır:** bağımsız değerlendirme için başlangıç noktasıdır;
  güvenlik, uygunluk veya üretime hazırlık garantisi değildir.

## 7. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.md](README.md) / [release-notes/README.en.md](README.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/V1_RELEASE_CHECKLIST.md](../docs/V1_RELEASE_CHECKLIST.md) / [English](../docs/V1_RELEASE_CHECKLIST.en.md)
- [docs/COMPATIBILITY.md](../docs/COMPATIBILITY.md) / [English](../docs/COMPATIBILITY.en.md)
- [docs/JSON_CONTRACT.md](../docs/JSON_CONTRACT.md) / [English](../docs/JSON_CONTRACT.en.md)
- [docs/RELEASE_PROCESS.md](../docs/RELEASE_PROCESS.md) / [English](../docs/RELEASE_PROCESS.en.md)
- [docs/research/v1.0-performance-notes.md](../docs/research/v1.0-performance-notes.md) / [English](../docs/research/v1.0-performance-notes.en.md)
- [docs/TEST_ME.md](../docs/TEST_ME.md) / [docs/TEST_ME.en.md](../docs/TEST_ME.en.md)
- [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md) / [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab v1.0.0](https://github.com/Edipcm-hash/sable-lab/releases/tag/v1.0.0)
- [Bağımsız doğrulama raporu](../docs/research/independent-verification-v1.0.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez; lisans seçilmemiştir.**
