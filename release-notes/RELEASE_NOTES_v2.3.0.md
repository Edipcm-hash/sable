# Sable v2.3.0 Beta / Experimental (Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v2.3.0.en.md)

**Tarih:** 28 Aralık 2026  
**Etiket:** `v2.3.0`  
**Cargo sürümü:** `2.3.0` (paket `sable-cli`, binary `sable`)  
**Durum:** **Beta / Experimental — dışarıdan test edilmedi, bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Blue Beetle** (Teen Titans). v2.2.0 üzerine yeni özellikler; Sable v1/v2
konteyner ve kimlik tel biçimleri değişmedi. Açıkça belirtilmedikçe tüm yeni köprü
özellikleri klasiktir; bağımsız denetim veya dış test yoktur.

## 1. Değişenler

- **`sable passwd`:** kimliğin parolasını aynı anahtarlar ve açık parmak izleri
  korunarak yerinde değiştirir. Yeni salt ve Argon2id parametreleriyle yeniden mühürler,
  özel geçici dosyayla atomik yazar, yanlış eski parolada dosyayı değiştirmez ve
  entegrasyon testleri vardır. Mevcut `encrypt`/`decrypt` araçlarıyla escrow/kurtarma
  runbook'u eklendi; parola kurtarma servisi yoktur.
- **age v1 köprüsü genişletildi:** yerel **scrypt parola** (`--passphrase`,
  `--passphrase-file`, `--work-factor` varsayılan 18 / kabul 10–22), **OpenSSH
  `ssh-ed25519`** (`--ssh-key`) alıcıları, tekrarlanabilir `--age-identity` (parolasız
  OpenSSH Ed25519 gizli anahtarları dahil) ve **sıkı ASCII armor**
  (`age-encrypt --armor`; `age-decrypt` armorlu/ikili girdiyi otomatik algılar). Başlık
  ayrıştırıcısı genel ve sıkıdır: büyük/küçük harf duyarlı stanza türleri, kanonik
  padsiz Base64 argümanları, tam 64 sütunluk gövde satırları, çok satırlı gövdeler,
  scrypt yalnız tek stanza olmalı, work factor >22 reddedilir, düşük mertebeli X25519
  iptal eder. age 1.4.0 ile iki yönde 0/1/65535/65536/65537/131077 bayt, karışık
  alıcılar ve armorlu dosyalarla doğrulandı. C2SP/CCTV testkit desteklenen kapsamı:
  **128 geçti, 0 başarısız** (19 hibrit PQ vektörü atlandı). Testkit indirmesi pinli
  tarball ve retry/backoff kullanır ve ana CI'da koşar. Hâlâ `age1pq1`, `ssh-rsa`,
  plugin veya RFC 9980 PQ yok.
- **Yerel OpenPGP köprüsü (rpgp 0.23.1):** `sable openpgp-encrypt` / `openpgp-decrypt`
  ile klasik açık anahtarlı şifreleme (SEIPD v1, AES-256; RSA/ECDH/EdDSA), anahtar
  bayrakları, çoklu alıcı, ikili veya `--armor` çıktı, parola korumalı gizli anahtarlar,
  ZIP/ZLIB/BZIP2 açma ve tekrarlanabilir `--recipient`/`--key`. Gömülü imzalar
  `--verify-key` ile zorunlu olarak doğrulanabilir; `sable openpgp-verify` yalnız imzalı
  mesajları (isteğe bağlı düz metin çıktısıyla), clearsigned mesajları (yalnız
  doğrulama) ve ayrık imzaları (`--signature`) doğrular. Doğrulama yalnız açıkça
  verilen sertifikalara karşıdır (birincil anahtarlar ve imzalama alt anahtarları).
  GnuPG 2.4.9 ile iki yönde doğrulandı: sınır boyutları, RSA-2048 ve Ed25519+cv25519
  anahtarları, çoklu alıcı/anahtar, parola korumalı anahtarlar, sıkıştırma, armor,
  gömülü/ayrık/yalnız-imzalı/clearsigned imzalar, yanlış sertifikalar, kurcalanmış veri
  ve imzasız/şifreli reddi. OpenPGP imzalama, güven ağı, iptal/son kullanma politikası,
  yalnız simetrik mesajlar, akıllı kart/gpg-agent, clearsigned düz metin çıkarma veya
  RFC 9980 PQ desteği yoktur.
- **İsteğe bağlı TPM 2.0 mühürlü parola (Windows/Linux):** `sable tpm-seal`, bir kimlik
  parolasını `hardwareseal` 0.1.1 ile yerel TPM'e mühürler; oluşan özel metin dosyası
  `--passphrase-file` kabul edilen her yerde kullanılabilir. `AccessPolicy::None`
  kullanır (yalnız donanım varlığı; PIN/biyometrik/kullanıcı varlığı veya PCR politikası
  yok), parolayı 64 baytla sınırlar, etiketi alıcı kimliğinden türetir ve ayrıştırma/
  unseal hatalarında kapalı kalır. Windows TPM 2.0 makinesinde `scripts/check_tpm.py`
  12/12 doğrulandı (mühürle/çöz, kurcalama, yanlış kimlik, `passwd` rotasyonu ve yeniden
  mühürleme); barındırılan CI'da koşmaz çünkü runner'larda genellikle TPM yoktur.
  Donanım destekli Sable anahtarları, KMS, HSM veya ssh-agent **değildir**.
- **Bağımlılıklar ve araç zinciri:** `scrypt 0.12.0`, `pgp` (rpgp) `0.23.1`,
  `hardwareseal 0.1.1` eklendi; ilan edilen MSRV **Rust 1.91**'e yükseltildi (zaten
  gereken bağımlılıklarla uyumlu); `cargo deny` izin listesine izin verici `Zlib` ve
  `bzip2-1.0.6` eklendi ve `hardwareseal`'in sabitlediği eski RustCrypto sürümleri
  kaydedildi. SBOM: 255 bileşen / 256 düğüm. v2.2.0'ın paralel parça akışı, `rekey`,
  age v1 X25519 köprüsü, Windows ARM64, `field-offset 0.3.8`, binstall metadata ve SLSA
  sürüm dosyası attestation'ı dahildir.
- **CI sağlamlaştırma:** age testkit uyumu ve GnuPG OpenPGP karşılıklı testi artık ana
  test işinde koşar; parola fixture'ları Unix'te özel izinlerle oluşturulur.

## 2. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Rust testleri | **93 Windows / 96 Unix** (`cargo test --all-targets`) |
| Test Me v11 | 86 kontrol, PASS |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.3.0`, 255 bileşen / 256 düğüm |
| Tekrarlanabilir binary (kontrollü yerel) | `78049f5e36c7b4552e7c7fd0456a1f587321635ca89b96ebec89209290f396e3` — **8.363.008 bayt** |
| age 1.4.0 karşılıklı çalışma | iki yön, altı sınır boyutu, karışık alıcılar ve armor; yerelde doğrulandı |
| C2SP/CCTV age testkit | 128 geçti, 0 başarısız (19 hibrit PQ vektörü atlandı) |
| GnuPG 2.4.9 OpenPGP karşılıklı çalışma | tüm script kontrolleri geçti (şifreleme/çözme, anahtarlar, sıkıştırma, armor, imza doğrulama, kurcalama/yanlış anahtar reddi) |
| TPM 2.0 donanım kontrolü (Windows, yerel) | 12/12 kontrol geçti; barındırılan CI'da koşmadı |
| CI | etiket için ana CI, `cargo deny`, SBOM kontrolü, platform derlemeleri ve installer smoke koşar; run ID'leri [STATUS](../docs/STATUS.md) içindedir |

Bağımsız güvenlik denetimi veya dış test yoktur. v2.3.0 için yeni fuzz kampanyası
koşulmadı; mevcut fuzz hedefleri Sable konteyner/kimlik kodunu kapsar, yeni rpgp veya
TPM kod yollarını kapsamaz.

## 3. Varlıklar

Sürüm varlıkları yedi platform ZIP'ini (`linux-x86_64-gnu`, `linux-aarch64-gnu`,
`macos-native`, `macos-x86_64`, `windows-x86_64-msvc`, `windows-x86_64-gnu`,
`windows-aarch64-msvc`), altı platform manifesti artı `RELEASE_MANIFEST.json`,
`sbom.cdx.json` ve `SHA256SUMS` hedefler. crates.io `sable-cli` 2.3.0, Homebrew tap ve
installer smoke testleri bu sürüm için güncellenir. Winget 2.1.1 manifest PR'ı
(microsoft/winget-pkgs#519258) sürüm hazırlığı sırasında açıktı; 2.3.0 manifesti onu
takip eder.

## 4. Sınırlar / teslim edilmeyenler

- **Performans hedefi (age 1.4'ün %80'i) güvenilir biçimde karşılanmıyor**, özellikle
  çözmede; v2.2.0 ölçümleri (yaklaşık %80–82 şifreleme, %52–63 çözme) yeni köprü
  özellikleriyle iyileştirilmedi ve tek makine/gürültülü gözlemler olarak kalır.
- **KMS/HSM entegrasyonu, donanım destekli Sable anahtarları, ssh-agent, TPM
  kullanıcı varlığı/biyometrik/PCR politikası, anahtar escrow/kurtarma servisi ve v3**
  (üst veri gizliliği, ileri gizlilik, anti-replay, key commitment) uygulanmadı. TPM
  yalnız parolanın durağan mühürlenmesiyle sınırlıdır.
- **Kod imzalama veya macOS notarization yoktur.** SLSA sürüm dosyası attestation'ı
  sürüm dosyaları için provenance'dır; kod imzalama, notarization veya build-time kanıt
  değildir. Bu sürümde imzalama sertifikası yoktur.
- OpenPGP köprüsü: OpenPGP imzalama, güven ağı, iptal/son kullanma politikası, simetrik
  mesajlar, akıllı kart/gpg-agent, clearsigned düz metin çıkarma veya RFC 9980 PQ yok.
  Yalnız GnuPG 2.4.9 karşılıklı çalışması test edildi.
- age köprüsü: `age1pq1`/PQ, `ssh-rsa`, plugin veya etiketli donanım alıcıları yok; age
  dosyaları Sable imzası taşımaz; scrypt ve `ssh-ed25519` klasiktir. `ssh-ed25519`
  başlıkta 32-bit açık anahtar parmak izi taşır.
- TPM yolu: `hardwareseal` 0.1.1 üçüncü taraf ve denetlenmemiştir; aynı TPM ve etiketi
  kullanabilen her süreç parolayı açabilir; temizlenen/değiştirilen TPM veya taşınan
  dosya açılamaz; mühürlü dosya yedek değildir. Linux `/dev/tpmrm0` bu ortamda test
  edilmedi.
- SSH `-R` classical-only (X25519, ML-KEM yok) kalır. Üretim seviyesinde GUI yoktur.
- Bağımsız denetim veya dış test yok; **Beta / Experimental**.

## 5. Katkılar ve bağlantılar

Proje lideri: Edipcm. Topluluk desteği ve geri bildirim: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. Bkz. [CREDITS](../CREDITS.md).

- [README](../README.tr.md) · [age köprüsü](../docs/AGE_INTEROP.md) · [OpenPGP köprüsü](../docs/OPENPGP_INTEROP.md) · [TPM mühürlü parola](../docs/TPM.md)
- [Anahtar yönetimi](../docs/KEY_MANAGEMENT.md) · [Provenance](../docs/PROVENANCE.md) · [Benchmark](../docs/BENCHMARK.md) · [Durum](../docs/STATUS.md)
- [v2.2.0 sürüm notları](RELEASE_NOTES_v2.2.0.md) · [Tüm sürüm notları](README.md)
