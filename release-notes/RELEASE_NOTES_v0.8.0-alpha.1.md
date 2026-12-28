# Sable v0.8.0-alpha.1 (Jake the Dog) — ALPHA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v0.8.0-alpha.1.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `v0.8.0-alpha.1`
**Durum:** **ALPHA — bağımsız denetim yok, üretimde kullanmayın.**

v0.8, tel biçimini, kimlik biçimini veya mevcut komutların çıktısını değiştirmez.
Bu sürüm **şifre çözmeden v2 imza doğrulama** (`sable verify`) ve karşılık gelen
kütüphane API'sini ekler.

## 1. `sable verify`

```powershell
sable verify dosya.sdr
sable verify dosya.sdr --from alice.sigpub
```

`sable verify`; v2 bir konteynerin gönderen imzasını **parola, kimlik dosyası veya
alıcı anahtarı olmadan** doğrular:

- başlığı ve tüm parça çerçevelerini (uzunluk, son-parça bayrağı, kesme/fazladan veri)
  doğrular;
- başlık + tüm parça çerçeveleri + footer'ın açık anahtar öneki üzerinden SHA-512
  transcript özetini hesaplar;
- footer'daki **Ed25519 ve ML-DSA-65** imzalarının ikisini de doğrular;
- imzalayanın SHA-256 parmak izini yazdırır.

`--from <sigpub>` verilirse imzalayanın bu anahtarla eşleşmesi zorunludur; uymayan
anahtar hata verir. `--from` olmadan imza geçerlidir ancak anahtarın sahibi
kanıtlanmış sayılmaz; parmak izini güvenilir kanaldan karşılaştırın.

Reddedilen durumlar: imzasız v1 konteyner, bozuk/kesik parça veya footer, geçersiz
Ed25519/ML-DSA-65 imzası, son parçadan sonra fazladan veri.

`sable verify` hiçbir düz metin yazmaz, alıcı kimlik dosyası istemez ve şifreli içeriği
açmaz. Doğrulama, **footer'daki anahtarın konteyneri imzaladığını** kanıtlar; bu
anahtarın kime ait olduğunu veya dosyanın güncel/tek kullanımlık olduğunu kanıtlamaz.
Gerçek sahiplik için `--from` veya bant dışı parmak izi karşılaştırması gerekir.
Geçerli imza, AEAD etiketinin geçerli veya içeriğin çözülebilir olduğu anlamına gelmez;
`verify` yalnızca imza transcript'ini kontrol eder.

## 2. Kütüphane API'si

```rust
pub fn verify_signature<R: Read>(input: &mut R) -> Result<SignerPublic>
```

- Başarıda gömülü imza açık anahtarını (`SignerPublic`) döndürür.
- v1 imzasız konteynerler için `Error::Signature` döner.
- Biçim/uzunluk hataları `Error::Format`/`Error::Unsupported`, başarısız imza
  doğrulaması `Error::Signature` olur.
- `decrypt_with_info` ve `decrypt` davranışı değişmedi.

## 3. Sürüm takma adı

v0.8.0-alpha.1'in karakteri: **Jake the Dog** (Adventure Time).

Tüm sürümler: v0.1.0-alpha.1 (Finn the Human), v0.2.0-alpha.1 (Samurai Jack),
v0.3.0-alpha.1 (Dexter), v0.4.0-alpha.1 (Gumball Watterson), v0.5.0-alpha.1 (Garnet),
v0.6.0-alpha.1 (Ben Tennyson), v0.7.0-alpha.1 (Steven Universe), v0.8.0-alpha.1
(Jake the Dog). Eski sürüm adları ve git etiketleri korunur. Takma adlar hayran
seçimidir; Cartoon Network veya Warner Bros. Discovery ile ortaklık/onay ima edilmez.

## 4. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri | **Windows'ta 35, Unix'te 36** (11 birim; değişmedi) |
| ACVP vektörleri | **115 vaka** |
| Sable Lab testleri | **14/14** |
| Clippy (`-D warnings`) / fmt | temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| `scripts/check_reproducible.py` | iki release derlemesi bayt-özdeş (kontrollü ortam) |
| GitHub CI | test, audit, deny ve reproducible işleri |
| Bağımsız doğrulama | [independent-verification-v0.8.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.8.md) |

Verify kontrolleri mevcut CLI ve imza testlerine eklendi: geçerli v2 imzası (parmak
izli), `--from` ile sabitleme, yanlış imzalayanın reddi, v1 imzasız konteynerin reddi
ve bozuk imza/kesik footer reddi. Bağımsız doğrulama raporu yayından önce eklenmiştir.
Testlerin, ACVP vektörlerinin veya `cargo deny` sonucunun geçmesi güvenlik kanıtı değildir.

## 5. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi, şifreleme yapısı ve mevcut komutların davranışı
  v0.7.0-alpha.1 ile aynıdır.
- Yeni komut: `sable verify <dosya> [--from <sigpub>]`.
- Yeni public API: `sable::container::verify_signature`.
- Yeni normal veya dev bağımlılığı yoktur. SBOM kök sürümü `0.8.0-alpha.1` olur
  (CycloneDX 1.5, 139 bileşen, 140 bağımlılık düğümü).
- Fuzz hedefleri, `inspect --json`, `cargo deny`, SBOM drift kontrolü ve
  `reproducible` CI işi korunur.

## 6. Bilinen sınırlar

- **ALPHA; bağımsız denetim yok.**
- `sable verify` imzanın geçerliliğini ve gömülü anahtarın dosyayı imzaladığını
  doğrular; anahtarın sahipliğini, gönderen kimliğini, tazeliği/tekrar oynatmayı veya
  geri alınmayı kanıtlamaz. Anahtar sahipliği için `--from` veya bant dışı parmak izi
  karşılaştırması gerekir.
- v1 konteynerler imzasızdır; `verify` onları reddeder. `decrypt` v1'i okumaya devam eder.
- `inspect --json` ve insan okunur `inspect` imzayı doğrulamaz; `signature_verified`
  her zaman `false`'tur. `signature_present` yalnızca başlık sürümünden gelir.
- Tekrarlanabilirlik yalnızca kontrollü aynı ortamda doğrulandı; imzalı sürüm veya
  ortamlar arası garanti yoktur.
- Kapsamlı yan kanal ölçümü, maskeleme incelemesi ve bağımsız değerlendirme yoktur.
- Bellek kilitleme yalnızca kısa ömürlü tamponlarla sınırlıdır ve en iyi çaba
  düzeyindedir; Windows ACL/DPAPI/TPM/HSM ve uzun ömürlü anahtar kilitleme yoktur.
- Kapsamlı libFuzzer kampanyası yoktur; dört hedef ve smoke işi vardır.
- Karakter adları yalnızca sürüm takma adlarıdır; teknik veya güvenlik iddiası taşımaz.

## 7. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md) / [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [lab/docs/research/independent-verification-v0.8.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.8.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
