# Uyumluluk matrisi — v1.9 Format-Frozen, Unaudited (Speedy — Verification & Prototype Release) (dondurulmuş)

> **Türkçe** | [English](COMPATIBILITY.en.md)

Bu belge **v1.9 Format-Frozen, Unaudited (Speedy — Verification & Prototype Release) için dondurulmuş biçim ve CLI uyumluluk sözleşmesini**
özetler. "Dondurulmuş" bir sürüm disiplini hedefidir: 1.x düzeltmeleri biçimleri ve CLI
JSON'unu korumalıdır; bunlarda değişiklik yeni bir major sürüm gerektirir. v1.2 burada
listelenen tel biçimlerinin veya kimlik biçimlerinin hiçbirini değiştirmez.
`decrypt --json` v1.2'de ayrı, yeni bir alan kümesi olarak eklenir; v1.2'deki tek
bilinçli JSON sözleşmesi değişikliği `inspect --json`'daki `signature_verified`
değerinin anlamıdır: artık `false` yerine `null` (kontrol edilmedi) raporlar; alan
kümesinin kendisi değişmemiştir (bkz. [JSON_CONTRACT.md](JSON_CONTRACT.md)). Bu bir
güvenlik veya üretim uygunluğu iddiası değildir.

## 1. Biçimler ve okuma/yazma desteği

| Öğe | Sürüm | Okuma | Yazma | Not |
|---|---|---|---|---|
| Konteyner `.sdr` | 1 (imzasız) | `decrypt`, `inspect` | `encrypt` (imzasız) | `verify` v1'i reddeder (imza yok) |
| Konteyner `.sdr` | 2 (imzalı) | `decrypt`, `inspect`, `verify` | `encrypt --sign` | ed25519 + ML-DSA-65 imza footer'ı zorunlu |
| Gizli kimlik `.sdrk` | 1 | `decrypt`, `encrypt --sign` **hayır** | — (eski dosya) | v1 kimlikte imza anahtarı yok; yükseltme için yeni kimlik |
| Gizli kimlik `.sdrk` | 2 | `decrypt`, `encrypt --sign` | `keygen` | güncel varsayılan üretim |
| Alıcı açık anahtarı `.sdrpub` | metin `sable-pub-v1:` | `encrypt --to`, `identity` | `.sdrpub` | 1216 bayt ham + hex metin |
| İmza açık anahtarı `.sigpub` | metin `sable-sign-pub-v1:` | `verify --from`, `identity` | `.sigpub` | 1984 bayt ham + hex metin |

- v1 konteynerler imzasızdır; `--from` v2 imzası zorunlu kılar. v2 footer'ı eksik veya
  bozuksa konteyner reddedilir.
- `keygen` her zaman v2 kimlik üretir. v1 kimlikleri okunmaya devam eder; v1 kimlikle
  `encrypt --sign` mümkün değildir.
- Desteklenen parça boyutu 65536 bayt ve suite 1'dir; `inspect` bunu `chunk_size=65536`,
  `suite=1` olarak raporlar. Diğer sürüm/suite değerleri reddedilir.

## 2. CLI davranışı ve JSON sözleşmesi

- `inspect --json`, `verify --json`, `identity --json` alan kümeleri ve tipleri
  [JSON_CONTRACT.md](JSON_CONTRACT.md) / [English](JSON_CONTRACT.en.md) belgesinde
  dondurulmuştur; `decrypt --json` v1.2'de ayrı, yeni bir alan kümesi olarak eklendi.
- Başarılı makine çıktısı stdout'a tek JSON nesnesi yazar; hata çıkış kodu sıfır dışı,
  açıklama stderr'de ve stdout boştur.
- `inspect` yalnız başlığı okur ve imza doğrulamaz (`signature_verified` her zaman
  `null`'dur — kontrol edilmedi); `verify` yalnız imza transcript'ini doğrular; `decrypt` parola/anahtar ve
  AEAD doğrulaması yapar.
- İnsan okunur çıktı biçimi otomasyon sözleşmesi değildir; otomasyon JSON'u kullanmalıdır.
- `--force` olmadan mevcut çıktı reddedilir; `--force` başarısız olursa eski çıktı geri
  yüklenmeye çalışılır.

## 3. Rust kütüphanesi ve sürümleme

- Cargo sürümü: `1.9.0`; görünen ad `v1.9 Format-Frozen, Unaudited (Speedy — Verification & Prototype Release)`.
- v1.0 mevcut biçim/CLI JSON sözleşmesini dondurdu; v1.1–v1.9 bunu korur. v1.2 hiçbir tel
  biçimi, kimlik biçimi veya mevcut JSON alan kümesini değiştirmez; tek JSON değişikliği
  inspect `signature_verified` değer anlamıdır (`false` → `null`). v1.3–v1.6, tel biçimi
  veya JSON alan kümelerini değiştirmeden CLI komutları (`doctor`, `quickstart`, `trust`,
  `--trusted`) ekler. v1.7 tel, CLI veya JSON değişikliği getirmez; post-v1.6 betik,
  CI, belge ve platform artefaktlarını paketler. v1.9 kripto ve RNG bağımlılıklarını
  günceller (rand 0.10, aes 0.9, aes-gcm 0.11, argon2 0.6, ghash 0.6, polyval 0.7).
  v1.9 doğrulama/benchmark yardımcıları, bir Tkinter prototipi ve Windows
  reproducibility düzeltmesi ekler; hiçbiri tel biçimi, CLI komutları veya JSON alan
  kümelerini değiştirmez. 1.0 öncesi hiçbir API için geriye uyumluluk garantisi yoktu;
  dondurulmuş biçim/CLI değişikliği yeni bir major sürüm gerektirir.
- v0.1–v0.9 alpha biçimleri ve vB-0.1–vB-0.9 beta davranışları bu matriste tarihsel
  olarak korunur; eski sürüm etiketleri değiştirilmez.
- Kaldırma/yeniden adlandırma önerisi: yeni sürümde duyuru, mümkünse bir geçiş süresi
  ve önceki davranışı koruyan bir okuma yolu. Sessiz kırma yapılmamalıdır.

## 4. Kapsam dışı

- Kriptografik primitiflerin/parametrelerin güvenliği, sabit zamanlılık ve yan kanal
  değerlendirmesi bu matrisin kapsamında değildir.
- Bağımsız denetim, resmi ACVP/FIPS sertifikasyonu veya SLSA provenance yoktur. v1.2
  release artefaktları SSH anahtarıyla imzalanmıştı (`release-keys/sable-release.pub`).
  Güncel v1.9 sürüm varlıkları checksum, SBOM ve manifest içerir; imza paketi yoktur.
  Bu, kod imzası veya SLSA değildir.
- Bu belge bir garanti veya hukuki taahhüt değildir; ayrıntılar
  [ROADMAP_v1.0_STABLE_UNTESTED.md](ROADMAP_v1.0_STABLE_UNTESTED.md) ve
  [THREAT_MODEL.md](THREAT_MODEL.md) içindedir.
