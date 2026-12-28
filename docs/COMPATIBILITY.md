# Uyumluluk matrisi — v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü)

> **Türkçe** | [English](COMPATIBILITY.en.md)

Bu belge **v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü) için güncel
biçim ve CLI uyumluluk sözleşmesini** özetler. Format-Frozen etiketi kaldırıldı; Beta /
Experimental etiketi sürdükçe biçim ve CLI JSON'u dış geri bildirimle değişebilir.
v1/v2 konteynerleri burada okunur; v2.1–v2.5'te Sable tel biçiminde değişiklik yapılmadı;
yeni komutlar age/OpenPGP köprülerini, `passwd`, isteğe bağlı TPM mühürlü parolayı ve
çevrimdışı eşikli kurtarma paylaşımlarını ekler. v1.2 burada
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

**Köprüler ve anahtar yönetimi komutları (v2.6.0):**

- `age-encrypt` / `age-decrypt` klasik X25519, scrypt parolaları ve OpenSSH
  `ssh-ed25519` alıcıları için sıradan age v1 dosyalarını ikili veya sıkı ASCII armor
  olarak okur/yazar. Sable konteyneri okumaz/yazmaz; `age1pq1`, `ssh-rsa` ve plugin'ler
  desteklenmez.
- `openpgp-encrypt` / `openpgp-decrypt` açık sertifikalar/gizli anahtarlar için OpenPGP
  SEIPD v1 (AES-256) mesajlarını okur/yazar; `openpgp-verify` yalnız imzalı, clearsigned
  ve ayrık imzaları açık sertifikalara karşı doğrular. `openpgp-sign` ayrık, clearsigned
  ve yalnız imzalı imzalar üretir; `openpgp-encrypt --sign-key` şifrelemeden önce imza
  ekler. `--symmetric` parola tabanlı (SKESK v4 + SEIPD v1) mesajları üretir/açar ve
  isteğe bağlı imzalanabilir; `--recipient` ile birlikte kullanılamaz ve S2K
  yinelemeli-tuzlu SHA-256'dır (bellek-sert değil). Bu klasik OpenPGP'dir; RFC 9980 PQ
  değildir.
- `passwd`, `.sdrk` parolasını aynı anahtarlar ve parmak izleriyle yerinde değiştirir;
  yeni salt/Argon2id mührü kullanır. `tpm-seal`, `--passphrase-file` kabul edilen her
  yerde kullanılabilen makineye bağlı bir parola dosyası yazar; `.sdrk` biçimini
  değiştirmez.
- `recovery-split` / `recovery-combine`, kimlik parolasını GF(256) üzerinde çevrimdışı
  N-of-K Shamir paylaşımlarıyla (2–32 paylaşım, eşik 2 veya daha büyük) böler ve yeniden
  oluşturur. `recovery-combine`, yeniden oluşturulan parolayı `.sdrk` dosyasını açarak
  doğrular; parolayı değiştirmek mevcut paylaşımları geçersiz kılar. Paylaşımlar ayrı
  bir dosya biçimidir (konteyner değildir) ve `.sdrk` ile parmak izlerini değiştirmez.
  Bkz. [RECOVERY](RECOVERY.md).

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

- Cargo sürümü: `2.6.0`; görünen ad `v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü)`.
- v1.0 mevcut biçim/CLI JSON sözleşmesini dondurdu; v1.1–v1.9 bunu korudu ve v1/v2
  konteynerleri v2.0'da da okunur. v2.0 **Format-Frozen** etiketini kaldırıp **Beta /
  Experimental**'a geçer: bu etiket sürdükçe tel biçimi ve JSON için geriye uyumluluk
  garanti edilmez. Mevcut konteynerler dış geri bildirimle değişebilir.
  v1.2 yalnız inspect `signature_verified` değer anlamını değiştirdi (`false` → `null`).
  v1.3–v1.6 tel biçimini değiştirmeden CLI komutları (`doctor`, `quickstart`, `trust`,
  `--trusted`) ekledi. v1.8 kripto/RNG bağımlılıklarını güncelledi; v1.9 doğrulama
  yardımcıları, GUI prototipi ve Windows reproducibility düzeltmesini ekledi. v2.0
  ASCII armor, dağıtım/kurulum araçları ve yeni etiketi ekler; tel v1/v2 ve mevcut
  JSON alan kümeleri değişmez. v2.1 classical-only SSH Ed25519 alıcılarını ekledi; v2.2.0
  paralel parça akışı, `rekey` ve age v1 X25519 köprüsünü ekledi; v2.3.0 `passwd`,
  genişletilmiş age v1 köprüsü, klasik OpenPGP köprüsü ve isteğe bağlı TPM mühürlü
  parolaları Sable v1/v2 biçimini değiştirmeden ekler; v2.4.0 OpenPGP imzalama,
  imzalı+şifreli mesajlar ve build-time provenance ekler; v2.5.0 isteğe bağlı imzalı
  parola tabanlı (simetrik) OpenPGP mesajlarını; v2.6.0 kimlik parolası için çevrimdışı
  N-of-K eşikli kurtarma paylaşımlarını Sable v1/v2 biçimini değiştirmeden ekler.
  1.0 öncesi hiçbir API için geriye uyumluluk garantisi yoktu.
- v0.1–v0.9 alpha biçimleri ve vB-0.1–vB-0.9 beta davranışları bu matriste tarihsel
  olarak korunur; eski sürüm etiketleri değiştirilmez.
- Kaldırma/yeniden adlandırma önerisi: yeni sürümde duyuru, mümkünse bir geçiş süresi
  ve önceki davranışı koruyan bir okuma yolu. Sessiz kırma yapılmamalıdır.

## 4. Kapsam dışı

- Kriptografik primitiflerin/parametrelerin güvenliği, sabit zamanlılık ve yan kanal
  değerlendirmesi bu matrisin kapsamında değildir.
- Bağımsız denetim, resmi ACVP/FIPS sertifikasyonu veya SLSA derleme provenance'ı yoktur
  (sürüm dosyaları SLSA sürüm dosyası attestation'ı taşır; bkz.
  [PROVENANCE](PROVENANCE.md)). v1.2
  release artefaktları SSH anahtarıyla imzalanmıştı (`release-keys/sable-release.pub`).
  Güncel sürüm varlıkları checksum, SBOM, manifest ve sürüm dosyası attestation'ı
  içerir; kod imzalama/notarization veya imza paketi yoktur.
- Bu belge bir garanti veya hukuki taahhüt değildir; ayrıntılar
  [ROADMAP_v1.0_STABLE_UNTESTED.md](ROADMAP_v1.0_STABLE_UNTESTED.md) ve
  [THREAT_MODEL.md](THREAT_MODEL.md) içindedir.
