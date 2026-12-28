# CLI JSON sözleşmesi — v2.3.0 Beta / Experimental (Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü)

> **Türkçe** | [English](JSON_CONTRACT.en.md)

Bu belge `inspect --json`, `verify --json`, `identity --json` ve `decrypt --json`
komutlarının başarı çıktısını ve hata davranışını tanımlar. `inspect`/`verify`/
`identity` alan kümeleri v1.0'da eklenmiştir ve v2.3.0'a kadar değişmedi; `decrypt
--json` v1.2'de ayrı, yeni bir alan kümesi olarak eklendi. Alan adları, tipleri ve
anlamları güncel sürümde kararlıdır; Beta / Experimental olduğu sürece uyumluluk
garanti edilmez, değişiklik sürüm notu (kırıcıysa yeni bir major sürüm) gerektirir. Bu bir
güvenlik iddiası veya biçim doğrulaması değildir. v1.2'deki tek bilinçli değişiklik
`inspect --json` içindeki `signature_verified` alanının değeridir: artık `false`
yerine `null`'dur (bkz. §2); alan kümesinin kendisi değişmemiştir.

## 1. Genel kurallar

- Başarılı çıktı **tek bir JSON nesnesidir** (stdout); başka metin karışmaz.
- Alan adı kümesi tamdır; bu sürümde bilinmeyen ek alanlar bu komutların sözleşmesine
  dahil değildir.
- Hex alanları **küçük harflidir**; `recipient_id_hex` 32 hex karakter (16 bayt),
  `fingerprint_hex` / `signer_fingerprint_hex` 64 hex karakter (32 bayt).
- Hatalarda çıkış kodu sıfır dışıdır, açıklama stderr'e yazılır ve **stdout'a başarı
  JSON'u basılmaz**.
- `inspect` yalnızca başlığı okur; imza doğrulamaz. `verify` imza transcript'ini
  doğrular; AEAD/parola doğrulaması yapmaz. `decrypt` tam AEAD/parola (v2'de ayrıca
  imza) doğrulaması yapar ve JSON'u ancak tüm işlem başarılıysa basar.

## 2. `sable inspect <dosya> --json`

| Alan | Tip | Anlam |
|---|---|---|
| `version` | sayı | Konteyner biçim sürümü: 1 (imzasız) veya 2 (imzalı) |
| `suite` | sayı | Şu an 1 (X25519 + ML-KEM-768 / HKDF-SHA-256 / AES-256-GCM) |
| `chunk_size` | sayı | Parça düz metin üst sınırı: 65536 |
| `file_id_hex` | string (32 hex) | Dosya kimliği |
| `recipients` | dizi | Her öğe tam olarak `{ "recipient_id_hex": string(32 hex) }` |
| `signature_present` | boolean | Yalnız başlık sürümü 2 ise `true`; footer doğrulanmış değildir |
| `signature_verified` | null | Her zaman `null` ("kontrol edilmedi"); inspect imzayı doğrulamaz |

`null` "kontrol edilmedi" anlamına gelir: inspect imzayı hiç doğrulamaz; bu yüzden bu
değer başarısız bir doğrulamayla karıştırılmamalıdır. Boolean `true` yalnızca
`verify --json` / `decrypt --json` başarı çıktısında görünür. v1.0/v1.1'de bu alan
`false`'tu; v1.2 alan kümesini değiştirmeden değeri `null` yaptı.

## 3. `sable verify <dosya> [--from <sigpub>] --json`

Yalnızca başarıda üretilir (v2 imza doğrulandığında).

| Alan | Tip | Anlam |
|---|---|---|
| `format_version` | sayı | Doğrulanan biçim sürümü: 2 |
| `signature_verified` | boolean | Başarıda `true` |
| `signer_fingerprint_hex` | string (64 hex) | İmza açık anahtarının SHA-256 parmak izi |
| `signer_pinned` | boolean | `--from` ile beklenen anahtar verildiyse `true` |

v1 (imzasız), bozuk/kesik/fazladan verili konteyner ve yanlış `--from` çıkış kodu
sıfır dışı + stderr üretir; stdout boştur.

## 4. `sable decrypt <dosya> --key <kimlik> [--from <sigpub>] --json`

v1.2'de eklendi. Yalnızca başarıda üretilir (konteyner çözüldüğünde ve v2'de imza
doğrulandığında).

| Alan | Tip | Anlam |
|---|---|---|
| `format_version` | sayı | Çözülen konteynerin biçim sürümü: 1 (imzasız) veya 2 (imzalı) |
| `signature_verified` | boolean | Doğrulanmış v2 imzası için `true`; `format_version` 1 ise her zaman `false` |
| `signer_fingerprint_hex` | string (64 hex) veya null | İmza açık anahtarının SHA-256 parmak izi; `format_version` 1 ise `null` |
| `signer_pinned` | boolean | `--from` ile beklenen anahtar verildiyse `true`; aksi hâlde `false` |

- v1 (imzasız) konteynerde `signature_verified` `false`, `signer_fingerprint_hex`
  `null` ve `signer_pinned` `false`'tur.
- `--require-signature` imzasız v1 konteynerleri çözümden önce reddeder.
- Başarısızlıkta (yanlış anahtar/parola, bozuk konteyner, AEAD veya imza hatası,
  yanlış `--from`) çıkış kodu sıfır dışıdır, açıklama stderr'e yazılır ve stdout
  boştur. Düz metin çıktı dosyasına yine yalnızca başarıda yazılır.

## 5. `sable identity <açık anahtar> --json`

Anahtar dosyasının türüne göre iki biçim vardır.

Alıcı anahtarı:

| Alan | Tip | Anlam |
|---|---|---|
| `kind` | string | `"recipient"` |
| `recipient_id_hex` | string (32 hex) | Alıcı kimliği |
| `fingerprint_hex` | string (64 hex) | Açık anahtar parmak izi |
| `size_bytes` | sayı | 1216 |

İmza açık anahtarı:

| Alan | Tip | Anlam |
|---|---|---|
| `kind` | string | `"signer"` |
| `fingerprint_hex` | string (64 hex) | İmza açık anahtarı parmak izi |
| `size_bytes` | sayı | 1984 |

İmza açık anahtarı JSON'unda `recipient_id_hex` **bulunmaz**.

## 6. Uyumluluk ve doğrulama

- `tests/cli.rs` doğrudan alanları; `tests/json_contract.rs` ise **tam anahtar
  kümesini, tipleri, hex uzunluklarını ve hata çıktısı boşluğunu** dondurma testi
  olarak doğrular (v1.2'de `decrypt --json` alan kümesiyle genişletildi; v1.2'den
  beri inspect `signature_verified` tipi JSON `null` olarak assert edilir).
- `scripts/test_me.py` (Test Me v11) aynı sözleşmeyi bağımsız dış değerlendirme
  smoke'unda da kontrol eder: 86 kontrol.
- İnsan okunur çıktılar bilgilendirme amaçlıdır; otomasyon JSON kullanmalıdır.
- Bu sözleşme biçim v1/v2'nin geriye uyumluluğunu, kriptografik doğrulamayı veya
  güvenlik iddialarını kapsamaz. Ayrıntılı biçim: [FORMAT.md](FORMAT.md) /
  [FORMAT.en.md](FORMAT.en.md).
