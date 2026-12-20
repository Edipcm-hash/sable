# CLI JSON sözleşmesi — vB-0.8 dondurma adayı

> **Türkçe** | [English](JSON_CONTRACT.en.md)

Bu belge `inspect --json`, `verify --json` ve `identity --json` komutlarının başarı
çıktısını ve hata davranışını tanımlar. vB-0.8'de bu sözleşme **dondurma adayıdır**:
alan adları, tipleri ve anlamları v1.0'a kadar değişmemelidir. Değişiklik gerekiyorsa
sürüm notlarında açıkça duyurulur ve mümkünse yeni bir alan/sürüm eklenir. Bu bir
güvenlik iddiası veya biçim doğrulaması değildir.

## 1. Genel kurallar

- Başarılı çıktı **tek bir JSON nesnesidir** (stdout); başka metin karışmaz.
- Alan adı kümesi tamdır; bu sürümde bilinmeyen ek alanlar bu komutların sözleşmesine
  dahil değildir.
- Hex alanları **küçük harflidir**; `recipient_id_hex` 32 hex karakter (16 bayt),
  `fingerprint_hex` / `signer_fingerprint_hex` 64 hex karakter (32 bayt).
- Hatalarda çıkış kodu sıfır dışıdır, açıklama stderr'e yazılır ve **stdout'a başarı
  JSON'u basılmaz**.
- `inspect` yalnızca başlığı okur; imza doğrulamaz. `verify` imza transcript'ini
  doğrular; AEAD/parola doğrulaması yapmaz.

## 2. `sable inspect <dosya> --json`

| Alan | Tip | Anlam |
|---|---|---|
| `version` | sayı | Konteyner biçim sürümü: 1 (imzasız) veya 2 (imzalı) |
| `suite` | sayı | Şu an 1 (X25519 + ML-KEM-768 / HKDF-SHA-256 / AES-256-GCM) |
| `chunk_size` | sayı | Parça düz metin üst sınırı: 65536 |
| `file_id_hex` | string (32 hex) | Dosya kimliği |
| `recipients` | dizi | Her öğe tam olarak `{ "recipient_id_hex": string(32 hex) }` |
| `signature_present` | boolean | Yalnız başlık sürümü 2 ise `true`; footer doğrulanmış değildir |
| `signature_verified` | boolean | Her zaman `false`; inspect imzayı doğrulamaz |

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

## 4. `sable identity <açık anahtar> --json`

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

## 5. Uyumluluk ve doğrulama

- `tests/cli.rs` doğrudan alanları; yeni `tests/json_contract.rs` ise **tam anahtar
  kümesini, tipleri, hex uzunluklarını ve hata çıktısı boşluğunu** dondurma testi
  olarak doğrular.
- `scripts/test_me.py` (Test Me v2) aynı sözleşmeyi bağımsız dış değerlendirme
  smoke'unda da kontrol eder: 43 kontrol.
- İnsan okunur çıktılar bilgilendirme amaçlıdır; otomasyon JSON kullanmalıdır.
- Bu sözleşme biçim v1/v2'nin geriye uyumluluğunu, kriptografik doğrulamayı veya
  güvenlik iddialarını kapsamaz. Ayrıntılı biçim: [FORMAT.md](FORMAT.md) /
  [FORMAT.en.md](FORMAT.en.md).
