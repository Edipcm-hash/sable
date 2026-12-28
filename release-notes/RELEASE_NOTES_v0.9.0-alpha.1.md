# Sable v0.9.0-alpha.1 (Bubbles) — ALPHA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v0.9.0-alpha.1.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `v0.9.0-alpha.1`
**Durum:** **ALPHA — bağımsız denetim yok, üretimde kullanmayın.**

v0.9, tel biçimini, şifreleme yapısını ve mevcut insan okunur çıktıları değiştirmez.
Bu sürüm **`verify --json`**, **`identity --json`** ve yeni **`verify` fuzz hedefini**
getirir.

## 1. `verify --json`

```powershell
sable verify dosya.sdr --json
sable verify dosya.sdr --from alice.sigpub --json
```

Başarılı doğrulamadan sonra stdout'a yalnızca JSON yazılır:

```json
{
  "format_version": 2,
  "signature_verified": true,
  "signer_fingerprint_hex": "…",
  "signer_pinned": false
}
```

| Alan | Anlam |
|---|---|
| `format_version` | Doğrulanan imzalı biçim sürümü (2) |
| `signature_verified` | Bu komutun v2 imzasını Ed25519 + ML-DSA-65 ile doğruladığını gösterir |
| `signer_fingerprint_hex` | Footer'daki imza açık anahtarının SHA-256 parmak izi |
| `signer_pinned` | `--from` verildiyse ve eşleştiyse `true`, aksi halde `false` |

- Hata durumunda stdout'a başarı JSON'u **yazılmaz**; hata stderr'e gider ve çıkış kodu
  sıfır dışı olur. `--from` uyuşmazlığında da aynı kural geçerlidir.
- `signature_verified: true`, yalnızca imza transcript'inin doğrulandığını söyler;
  AEAD etiketinin geçerli veya içeriğin çözülebilir olduğunu kanıtlamaz.
- `signer_pinned: false` iken anahtarın sahibi kanıtlanmış sayılmaz; parmak izini
  güvenilir kanaldan karşılaştırın veya `--from` kullanın.
- İnsan okunur `sable verify <dosya>` çıktısı değişmedi.

## 2. `identity --json`

```powershell
sable identity alice.sdrpub --json
sable identity alice.sigpub --json
```

Alıcı açık anahtarı için:

```json
{
  "kind": "recipient",
  "recipient_id_hex": "…",
  "fingerprint_hex": "…",
  "size_bytes": 1216
}
```

İmza açık anahtarı için:

```json
{
  "kind": "signer",
  "fingerprint_hex": "…",
  "size_bytes": 1984
}
```

- `kind`, dosyanın türünü belirtir: `recipient` veya `signer`.
- Yalnızca başarıda JSON basılır; okuma/çözümleme hataları stderr + sıfır dışı çıkış
  kodudur.
- İnsan okunur `sable identity <anahtar>` çıktısı değişmedi.

## 3. Yeni fuzz hedefi: `verify`

- `fuzz/fuzz_targets/verify.rs`: rastgele baytları `sable::container::verify_signature`
  ile işler; panik olmaması ve hata dönüşlerini sınar.
- `fuzz.yml` smoke işi artık beş hedefi çalıştırır: `inspect`, `decrypt`,
  `public_keys`, `identity`, `verify`.
- `fuzz/README.md` ve `fuzz/README.tr.md` yeni hedefle güncellendi.
- Yeni hedef kapsamlı bir fuzzing kampanyası veya bağımsız denetim değildir.

## 4. Sürüm takma adı

v0.9.0-alpha.1'in karakteri: **Bubbles** (The Powerpuff Girls).

Tüm sürümler: v0.1.0-alpha.1 (Finn the Human), v0.2.0-alpha.1 (Samurai Jack),
v0.3.0-alpha.1 (Dexter), v0.4.0-alpha.1 (Gumball Watterson), v0.5.0-alpha.1 (Garnet),
v0.6.0-alpha.1 (Ben Tennyson), v0.7.0-alpha.1 (Steven Universe), v0.8.0-alpha.1
(Jake the Dog), v0.9.0-alpha.1 (Bubbles). Eski adlar ve git etiketleri korunur.
Takma adlar hayran seçimidir; Cartoon Network veya Warner Bros. Discovery ile
ortaklık/onay ima edilmez.

## 5. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri | **Windows'ta 35, Unix'te 36** (11 birim; değişmedi) |
| ACVP vektörleri | **115 vaka** |
| Sable Lab testleri | **14/14** |
| Clippy (`-D warnings`) / fmt | temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| `scripts/check_reproducible.py` | iki release derlemesi bayt-özdeş (kontrollü ortam) |
| GitHub CI | test, audit, deny ve reproducible işleri |
| Bağımsız doğrulama | [independent-verification-v0.9.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.9.md) |

JSON alan doğrulamaları mevcut CLI testlerine eklendi; yeni test fonksiyonu
eklenmedi. Bağımsız doğrulama raporu yayından önce eklenmiştir. Testlerin, ACVP
vektörlerinin veya `cargo deny` sonucunun geçmesi güvenlik kanıtı değildir.

## 6. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi, şifreleme yapısı ve mevcut komutların insan okunur çıktısı
  v0.8.0-alpha.1 ile aynıdır.
- Yeni seçenekler: `verify --json`, `identity --json`.
- Yeni fuzz hedefi: `verify` (toplam beş hedef).
- Yeni normal veya dev bağımlılığı yoktur. SBOM kök sürümü `0.9.0-alpha.1` olur
  (CycloneDX 1.5, 139 bileşen, 140 bağımlılık düğümü).
- `inspect --json`, `cargo deny`, SBOM drift kontrolü ve `reproducible` CI işi korunur.

## 7. Bilinen sınırlar

- **ALPHA; bağımsız denetim yok.**
- `verify --json` yalnızca imza transcript'ini doğrular; AEAD geçerliliği, içerik
  çözülebilirliği, anahtar sahipliği, tazelik/tekrar oynatma veya iptal sağlamaz.
  `signature_verified: true` bir güvenlik/sahiplik onayı değildir.
- `identity --json` yalnızca açık anahtar dosyasını okur; `kind` ve boyut, dosyanın
  dosya türüne göre belirlenir; imza anahtarının sahibini kanıtlamaz.
- `inspect --json` ve insan okunur `inspect` imzayı doğrulamaz; `signature_verified`
  her zaman `false`'tur.
- Tekrarlanabilirlik yalnızca kontrollü aynı ortamda doğrulandı; imzalı sürüm veya
  ortamlar arası garanti yoktur.
- Kapsamlı yan kanal ölçümü, maskeleme incelemesi ve bağımsız değerlendirme yoktur.
- Bellek kilitleme yalnızca kısa ömürlü tamponlarla sınırlıdır ve en iyi çaba
  düzeyindedir; Windows ACL/DPAPI/TPM/HSM ve uzun ömürlü anahtar kilitleme yoktur.
- Kapsamlı libFuzzer kampanyası yoktur; beş hedef ve smoke işi vardır.
- Karakter adları yalnızca sürüm takma adlarıdır; teknik veya güvenlik iddiası taşımaz.

## 8. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md) / [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [fuzz/README.md](../fuzz/README.md) / [fuzz/README.tr.md](../fuzz/README.tr.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [lab/docs/research/independent-verification-v0.9.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.9.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
