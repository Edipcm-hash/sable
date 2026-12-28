# Sable v0.4.0-alpha.1 (Gumball Watterson) — ALPHA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v0.4.0-alpha.1.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `v0.4.0-alpha.1`
**Durum:** **ALPHA — bağımsız denetim yok, üretimde kullanmayın.**

v0.4, kriptografik biçimi, kimlik biçimini veya CLI'yi değiştirmez. Bu sürüm
**iki dilli belge seti**, **CycloneDX SBOM üretimi** ve **Unix dosya izni regresyonu**
üzerine odaklanır.

## 1. İki dilli belgeler

Tüm belge seti İngilizce ve Türkçe karşılıklarla sunulur. Her sayfanın başında
diğer dile geçen bir bağlantı vardır.

Kapsam:

- README (İngilizce `README.md`, Türkçe `README.tr.md`)
- güvenlik politikası, değişiklik günlüğü ve tüm sürüm notları
- mimari, tel biçimi, tehdit modeli, yol haritası
- Sable Lab README, analiz notları, tasarım ve araştırma planı
- yedi araştırma notu ve dört bağımsız doğrulama raporu
- fuzz ve ACVP vektör README'leri

Türkçe belgeler ana kayıt olarak korunur; İngilizce karşılıklar `*.en.md` dosyalarıdır
(`RELEASE_NOTES_v0.4.0-alpha.1.md` → `RELEASE_NOTES_v0.4.0-alpha.1.en.md`).
README, fuzz README ve vektör README'si İngilizce ana dosya + `.tr.md` Türkçe karşılık
kullanır. İngilizce belgelerdeki yerel belge bağlantıları İngilizce karşılıklara
yönlendirilir.

README'lerde iki dilli bir v2 konteyner şeması da bulunur:
`docs/assets/sable-container-v2.en.svg` ve `docs/assets/sable-container-v2.tr.svg`.

Çeviriler bilgi amaçlıdır; teknik değerler, komutlar, sabitler, hash'ler, KAT/ACVP
sayıları ve güvenlik uyarıları kaynakla aynı tutulmuştur. Bir tutarsızlık görülürse
güncel sürüm kaynağı bağlayıcıdır.

## 2. CycloneDX SBOM

- `scripts/generate_sbom.py` Cargo metadata'sından **CycloneDX 1.5** JSON SBOM üretir:
  kök bileşen, tüm Cargo bağımlılıkları, lisans ifadeleri, PURL'ler ve bağımlılık grafiği.
- `sbom.cdx.json` v0.4.0-alpha.1 için üretilen depo içi anlık görüntüdür.
- `.github/workflows/ci.yml` SBOM'u yeniden üretir ve `sable-cyclonedx-sbom` adıyla
  artifact olarak yükler.
- Yeniden üretmek için:

  ```powershell
  python scripts/generate_sbom.py --output sbom.cdx.json
  ```

Bu SBOM'un varlığı bir tedarik zinciri garantisi değildir; `cargo deny` politika
dosyası, imzalı sürüm ve tekrarlanabilir derleme hâlâ yoktur.

## 3. Unix dosya izni regresyonu

`write_identity_file` Unix'te `.sdrk` dosyasını zaten `0600` izniyle oluşturuyordu.
v0.4'te bunu koruyan bir test eklendi (`tests/roundtrip.rs`,
`#[cfg(unix)] identity_file_permissions_are_private_on_unix`). Windows ACL
sertleştirmesi bu sürümde de yoktur.

## 4. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri | **Windows'ta 31, Unix'te 32** (bir Unix'e özel izin testi) |
| ACVP vektörleri | **115 vaka** (ML-KEM-768 60, ML-DSA-65 55) |
| Sable Lab testleri | **14/14** |
| Clippy (`-D warnings`) / fmt | üretim + lab temiz |
| GitHub CI | test, lab, release build, audit ve SBOM artifact adımları |
| Bağımsız doğrulama | [independent-verification-v0.4.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.4.md) |

Bağımsız doğrulama raporu yayından önce eklenmiştir. Testlerin, ACVP vektörlerinin
veya SBOM'un varlığı güvenlik kanıtı değildir.

## 5. Uyumluluk

- Tel biçimi, kriptografik yapı, anahtar biçimi ve CLI v0.3.0-alpha.1 ile aynıdır.
- v0.1/v0.2/v0.3 ile üretilen konteyner ve kimlik dosyaları okunabilir.
- Yeni dosya türleri SBOM (`sbom.cdx.json`), SBOM betiği ve çeviri dosyalarıdır;
  uygulama davranışını değiştirmez.

## 6. Bilinen sınırlar

- **ALPHA; bağımsız denetim yok.**
- Yan kanal/zamanlama ölçümü, `mlock`/`VirtualLock`, Windows ACL/DPAPI/TPM/HSM
  entegrasyonu yoktur.
- `cargo deny`, imzalı sürüm, tekrarlanabilir derleme ve kapsamlı fuzz kampanyası yoktur.
- ACVP doğrulaması kısmi vektör testleridir; FIPS 140-3 veya tam FIPS 203/204 uyumu
  iddiası değildir.
- Gönderen imzası isteğe bağlıdır; `--from` veya bant dışı doğrulanmış `.sigpub`
  olmadan imza anahtarının sahibi kanıtlanmaz. v1 imzasız konteynerler kabul edilir.
- SL-128 laboratuvar hattı üretim dışıdır ve v0.4'te değiştirilmedi.

## 7. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [scripts/generate_sbom.py](../scripts/generate_sbom.py)
- [lab/docs/research/independent-verification-v0.4.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.4.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
