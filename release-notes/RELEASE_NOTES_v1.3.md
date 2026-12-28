# Sable v1.3 Format-Frozen, Unaudited (Raven) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v1.3.en.md)

**Tarih:** 27 Aralık 2026
**Etiket:** `v1.3.0`
**Cargo sürümü:** `1.3.0`
**Durum:** **Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**

24 haftalık [bağımsız test dışı yol haritasının](https://github.com/Edipcm-hash/sable/blob/main/docs/ROADMAP_NEXT.md)
ilk sürümü. Odak: **Delivery** — yeni kullanıcının aracı kurup güvenli, imzalı ve doğrulanmış
bir dosya üretmesini kolaylaştırmak. Tel biçimi, v1/v2 konteynerleri, kimlik biçimi ve CLI
JSON sözleşmesi değişmedi; bağımsız denetim kapsam dışı kaldı ve sürüm etiketi değişmedi.

## 0. Sürüm adı

- Takma ad: **Raven** (Teen Titans).
- Hayran seçimidir; DC Comics/Warner Bros. Discovery ile ortaklık veya onay ima etmez.
- Önceki adlar korunur: v1.1 **Blossom**, v1.2 **Buttercup**.

## 1. Yeni: `sable doctor`

Kurulum ve ortam sorunlarını hızlıca görmek için:

```powershell
sable doctor
sable doctor --json
sable doctor --passphrase-file pass.txt --json
```

Kontroller: sürüm/durum, platform, geçici dizin yazılabilirliği ve verilmişse parola
dosyasının izin/DACL kontrolü (içerik hiçbir zaman yazdırılmaz). Başarısız kontrol varsa
komut sıfır dışı çıkış kodu verir; `--json` çıktısı makine okunurdur.

## 2. Yeni: `sable quickstart`

```powershell
sable quickstart
```

Geçici bir klasörde şu turu çalıştırır: kimlik üret → örnek dosyayı alıcıya şifrele ve
imzala → imzayı `--from` ile doğrula → `--require-signature` ile çöz → içeriği karşılaştır.
Klasör işlem sonunda silinir. Bu **demo verisi** içindir; gerçek kullanım için `sable keygen`
kullanın.

## 3. Test Me v4 ve testler

- `scripts/test_me.py` **v4**: **70 kontrol**. Yeni kontroller: `doctor` (JSON, insan,
  parola dosyası, sürüm/durum), `quickstart` akışı ve yardımda komut görünürlüğü.
- Yeni `tests/delivery.rs`: doctor JSON/sağlık, eksik/yanlış izinli parola dosyası ve
  quickstart tam imzalı akış testleri.
- Toplam: **65 test Windows / 67 Unix** (önceki 62/64 + 3 yeni delivery testi; bir Unix'e
  özel izin testi dahil).
- Sürüm dizgisi artık Cargo paket sürümünden türetiliyor (`sable --version` biçimi aynı).

## 4. Yol haritası durumu

Bu sürümde tamamlananlar:

- `sable doctor`, `sable quickstart`, Test Me v4, delivery testleri, iç bağlantı denetimi
- [ROADMAP_NEXT.md](../docs/ROADMAP_NEXT.md) yayını; glokal bağlantı taraması 0 eksik

Henüz yapılmayan / sonraki sürümlerde:

- Windows MSVC/imzalı kurulum, winget/scoop/brew, Linux/macOS paketleri
- Yerel keyring/trust, revocation/rotasyon (W3)
- age 1.4 / RFC 9980 köprüleri (W4)
- Benchmark, paralel parça akışı (W6); KMS/HSM, GUI (W7); **v3 karar araştırması** (W9)

24 haftalık plan ve kabul ölçütleri: [ROADMAP_NEXT.md](../docs/ROADMAP_NEXT.md) /
[English](../docs/ROADMAP_NEXT.en.md).

## 5. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Sable Rust testleri | **65 Windows / 67 Unix** (3 yeni delivery testi) |
| Test Me v4 | **70 kontrol** PASS |
| ACVP | **115 vaka** (değişmedi) |
| SBOM | CycloneDX 1.5, kök `sable@1.3.0`, **140 bileşen / 141 düğüm**, şema doğrulaması |
| Tekrarlanabilir binary (bu ortam) | `fa4ba87bdd623b9d0067b4f7e7ee7cd31450fdca131e424b512c2438397c6ee7` — **1.497.600 B** |
| Formal | 7 SMT yükümlülüğü (model düzeyi, değişmedi) |
| Fuzz | 7 hedef; çoklu-OS workflow; 60 s smoke (yeni değişiklik yok) |
| Bağımsız denetim/dış test | **Yapılmadı (kapsam dışı)** |

İç doğrulama raporları bağımsız denetim değildir; "denetlenmiş", "üretime hazır" veya
FIPS uyumlu denmez.

## 6. Bilinen sınırlar

- Bağımsız denetim, dış test, sertifikasyon, kod imzası/SLSA provenance yok.
- Yalnız Windows x86_64 GNU artefaktı yayınlanır; diğer platformlar kendi derlemesini gerektirir.
- `quickstart` demo amaçlıdır; gerçek anahtar yönetimi, trust store, KMS/HSM, donanım
  anahtarı, GUI, age/OpenPGP köprüsü henüz yoktur.
- OS/allocator/derleyici/bağımlılık kopyaları, uzun ömürlü anahtarlar ve aarch64
  GHASH/Polyval zeroize için mutlak garanti yoktur; maskeleme/DPA dayanıklılığı yoktur.
- v1.3 bir güvenlik onayı değil, bağımsız değerlendirme için başlangıç noktasıdır.

## 7. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [ROADMAP_NEXT.md](../docs/ROADMAP_NEXT.md) / [English](../docs/ROADMAP_NEXT.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [English](../CHANGELOG.md#english)
- [docs/TEST_ME.md](../docs/TEST_ME.md) / [English](../docs/TEST_ME.en.md)
- [release-notes/README.md](README.md) / [English](README.en.md)
- [v1.2 sürüm notları](RELEASE_NOTES_v1.2.md) / [English](RELEASE_NOTES_v1.2.en.md)

**Bu yazılım olduğu gibi sunulur; MIT OR Apache-2.0 koşullarıyla sağlanır.**
