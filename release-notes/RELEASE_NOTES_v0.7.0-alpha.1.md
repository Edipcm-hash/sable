# Sable v0.7.0-alpha.1 (Steven Universe) — ALPHA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v0.7.0-alpha.1.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `v0.7.0-alpha.1`
**Durum:** **ALPHA — bağımsız denetim yok, üretimde kullanmayın.**

v0.7, tel biçimini, kriptografik yapıyı veya mevcut CLI komutlarının çıktısını
değiştirmez. Bu sürüm **`inspect --json`** ve tüm sürümler için **Cartoon Network
karakteri takma adlarını** getirir.

## 1. `inspect --json`

`sable inspect <dosya> --json`, parola gerektirmeyen başlık özetini kararlı JSON
alanlarıyla yazar. İnsan okunur çıktı değişmedi; yeni çalışma zamanı bağımlılığı yoktur.

```json
{
  "version": 2,
  "suite": 1,
  "chunk_size": 65536,
  "file_id_hex": "…",
  "recipients": [{"recipient_id_hex": "…"}],
  "signature_present": true,
  "signature_verified": false
}
```

| Alan | Anlam |
|---|---|
| `version` | Biçim sürümü (1 imzasız, 2 imzalı) |
| `suite` | Suite kimliği (1: X25519 + ML-KEM-768 / HKDF-SHA-256 / AES-256-GCM) |
| `chunk_size` | Parça başına düz metin üst sınırı (bayt) |
| `file_id_hex` | 16 baytlık dosya kimliğinin küçük hex gösterimi |
| `recipients` | Alıcı nesneleri; her biri `recipient_id_hex` içerir |
| `signature_present` | v2 imza footer'ı var mı (başlık sürümüne göre) |
| `signature_verified` | Her zaman `false` — `inspect` imzayı doğrulamaz |

`inspect` yalnızca başlığı ayrıştırır: kimlik doğrulaması, AEAD açma, imza doğrulama
veya alıcı anahtar sahipliği kontrolü yapmaz. `signature_present: true` bir dosyanın
geçerli imzalı olduğu anlamına gelmez. İnsan okunur çıktıdaki not da bunu belirtir.
JSON alanları mevcut `HeaderInfo` değerlerinden üretilir; tüm metin alanları hex
kimliklerdir.

## 2. Sürüm takma adları

Tüm sürümlere parantez içinde gerçek ve popüler bir Cartoon Network karakteri adı
verildi:

| Sürüm | Karakter |
|---|---|
| v0.1.0-alpha.1 | Finn the Human |
| v0.2.0-alpha.1 | Samurai Jack |
| v0.3.0-alpha.1 | Dexter |
| v0.4.0-alpha.1 | Gumball Watterson |
| v0.5.0-alpha.1 | Garnet |
| v0.6.0-alpha.1 | Ben Tennyson |
| v0.7.0-alpha.1 | Steven Universe |

- GitHub sürüm başlıkları ve gövdeleri, sürüm notları/README başlıkları, değişiklik
  günlüğü başlıkları ve yol haritası tabloları buna göre güncellendi.
- Eski git etiketleri (`v0.1.0-alpha.1` … `v0.6.0-alpha.1`) değiştirilmedi; bunlar
  kalıcı sürüm kimlikleridir.
- Takma adlar hayranlar tarafından seçilmiştir. Cartoon Network veya Warner Bros.
  Discovery ile bir ortaklık, bağlantı ya da onay ima edilmez.

## 3. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri | **Windows'ta 35, Unix'te 36** (11 birim; değişmedi) |
| ACVP vektörleri | **115 vaka** |
| Sable Lab testleri | **14/14** |
| Clippy (`-D warnings`) / fmt | temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| `scripts/check_reproducible.py` | iki release derlemesi bayt-özdeş (kontrollü ortam) |
| GitHub CI | test, audit, deny ve reproducible işleri |
| Bağımsız doğrulama | [independent-verification-v0.7.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.7.md) |

JSON alan doğrulamaları mevcut CLI testlerine eklendi. Bağımsız doğrulama raporu
yayından önce eklenmiştir. Testlerin, ACVP vektörlerinin, `cargo deny` sonucunun veya
tekrarlanabilirlik kontrolünün geçmesi güvenlik kanıtı değildir.

## 4. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi, şifreleme yapısı ve mevcut CLI davranışı v0.6.0-alpha.1
  ile aynıdır.
- Yeni yalnızca `inspect --json` seçeneğidir; eski `sable inspect <dosya>` çıktısı
  birebir korunur.
- Yeni normal veya dev bağımlılığı yoktur. SBOM kök sürümü `0.7.0-alpha.1` olur
  (CycloneDX 1.5, 139 bileşen, 140 bağımlılık düğümü).
- Fuzz hedefleri, `cargo deny` politikası, SBOM drift kontrolü ve `reproducible` CI
  işi korunur.

## 5. Bilinen sınırlar

- **ALPHA; bağımsız denetim yok.**
- `inspect --json` ve insan okunur `inspect` imza doğrulamaz, parola istemez ve içerik
  açmaz; `signature_verified` her zaman `false`'tur. Gerçek imza doğrulaması için
  `decrypt --from` kullanılmalıdır.
- Tekrarlanabilirlik yalnızca kontrollü aynı ortamda doğrulandı; imzalı sürüm veya
  ortamlar arası garanti yoktur.
- Kapsamlı yan kanal ölçümü, maskeleme incelemesi ve bağımsız değerlendirme yoktur.
- Bellek kilitleme yalnızca kısa ömürlü tamponlarla sınırlıdır ve en iyi çaba
  düzeyindedir; Windows ACL/DPAPI/TPM/HSM ve uzun ömürlü anahtar kilitleme yoktur.
- Kapsamlı libFuzzer kampanyası yoktur; dört hedef ve smoke işi vardır.
- `cargo deny` yinelenen sürümleri yalnızca uyarır.
- Gönderen imzası isteğe bağlıdır; `--from` veya bant dışı doğrulanmış `.sigpub`
  olmadan imza anahtarının sahibi kanıtlanmaz.
- Karakter adları yalnızca sürüm takma adlarıdır; teknik veya güvenlik iddiası taşımaz.

## 6. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [lab/docs/research/independent-verification-v0.7.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.7.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
