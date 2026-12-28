# Sable v2.4.0 Beta / Experimental (Jericho — OpenPGP İmzalama ve Provenance Sürümü) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v2.4.0.en.md)

**Tarih:** 28 Aralık 2026  
**Etiket:** `v2.4.0`  
**Cargo sürümü:** `2.4.0` (paket `sable-cli`, binary `sable`)  
**Durum:** **Beta / Experimental — dışarıdan test edilmedi ve bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Jericho** (Teen Titans). v2.3.0 üzerine yeni özellikler; Sable v1/v2
konteyner ve kimlik tel biçimleri ile mevcut CLI JSON alan kümeleri değişmedi. OpenPGP
imzalama klasik OpenPGP'dir ve Sable gönderen imzası değildir; bağımsız denetim veya dış
test yoktur.

## 1. Neler değişti

- **OpenPGP imzalama (`sable openpgp-sign`):** açıkça verilen bir gizli anahtarla SHA-256
  kullanarak ayrık (ikili veya `--armor`), clearsigned ve yalnız imzalı OpenPGP imzaları
  üretir. OpenPGP anahtar bayraklarına göre imzalama alt anahtarları tercih edilir,
  birincil anahtara geri düşülür; anahtar bayrağı paketi olmayan anahtarlar algoritma
  yeteneğini kullanır. Parola korumalı anahtarlar `--passphrase-file` / `--passphrase`
  ile çalışır. Çıktı atomiktir, mevcut çıktı için `--force` gerekir ve başarısız imza
  çıktı bırakmaz. GnuPG 2.4.9 Sable ayrık (ikili ve zırhlı), clearsigned ve yalnız imzalı
  imzalarını doğruladı; buna RSA anahtarı ve parola korumalı anahtar da dahildir.
  Kurcalanmış veri ve eksik/yanlış parola reddedildi.
- **İmzalı+şifreli OpenPGP mesajları (`sable openpgp-encrypt --sign-key`):**
  şifrelemeden önce OpenPGP imzası ekler. `openpgp-decrypt` komutuna `--verify-key`
  veren alıcı gömülü imzayı zorunlu kılar ve doğrular; vermezse çözme imzanın
  doğrulanmadığını belirterek uyarır. GnuPG, Sable imzalı+şifreli mesajlarını (ikili,
  zırhlı ve parola korumalı imzalayan) çözüp doğruladı; imzalayan ile alıcının farklı
  anahtarlar olduğu durum da denendi.
- **Build-time SLSA provenance:** `platform-build.yml`, `linux-arm64.yml`,
  `windows-arm64.yml` ve `macos-v230.yml` artık paketlemeden sonra
  `actions/attest-build-provenance` v3.2.0 çağırır. SLSA provenance v1 attestation'ları
  paket dosyalarını build workflow'una, kaynak commit/ref'ine ve koşuya bağlar.
  `0f4a82a` commit'inde altı platform etiketini kapsayan yedi CI-derlenen ZIP'in tümü
  `gh attestation verify` ve zorunlu signer workflow ile doğrulandı. İlk macOS Intel
  denemesi runner kapasitesi nedeniyle engellenmiş, yeniden denemede geçmişti. SLSA
  seviye iddiası, reproducible-build kanıtı, kod imzalama veya notarization yoktur.
- **Testler ve belgeler:** imzalama ve imzalı+şifreli mesajlar için iki Rust birim testi
  ve iki CLI testi eklendi; GnuPG interop betiği artık iki yönü ve korumalı anahtarları da
  kapsıyor. Yeni bağımlılık eklenmedi (SBOM 255 bileşen / 256 düğüm olarak kaldı). README
  demo GIF'i v2.4.0 için yeniden üretildi. Sable v1/v2 tel biçimleri ve mevcut JSON alan
  kümeleri değişmedi.

## 2. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Rust testleri | **97 Windows / 99 Unix** (`cargo test --all-targets`) ve bir doctest, tümü geçti |
| Test Me v11 | 86 kontrol, PASS |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.4.0`, 255 bileşen / 256 düğüm |
| Tekrarlanabilir binary (kontrollü yerel) | `a9d45cf341f9d28304dbdc84ed16734fddf083fdcbcb017e32677f62347e7549` — **8.765.440 bayt** |
| GnuPG 2.4.9 OpenPGP interop | `failures=0`; şifreleme/çözme, imzalama (ayrık, clearsigned, yalnız imzalı), imzalı+şifreli mesajlar, RSA ve korumalı anahtarlar |
| age 1.4.0 interop / C2SP-CCTV testkit | v2.3.0'daki gibi iki yön; testkit 128 geçti, 19 hibrit-PQ vektörü atlandı |
| TPM 2.0 donanım kontrolü (Windows, yerel) | v2.4.0 release binary'siyle 12/12 kontrol geçti; barındırılan CI'da koşulmuyor |
| Build-time provenance | `v2.4.0` etiketinde (`53cc788`): 7 CI-derlenen ZIP / 6 platform etiketi `--source-ref refs/tags/v2.4.0` ile doğrulandı; yerel Windows GNU ve birleşik sürüm dosyaları sürüm dosyası attestation'ı olarak kalıyor. Sürüm dosyası attestation'ı `52242109579` 16 varlığın tümünü doğruladı |
| CI / derlemeler | v2.4.0 tag CI `52236092574` success; tag derlemeleri `52239654997` (platform), `52239658121` (Linux ARM64), `52239661735` (Windows ARM64), `52239665115` (macOS native + Intel); crates.io yayını `52242359100`; ayrıntılar [STATUS](../docs/STATUS.md) belgesinde |

Bağımsız güvenlik denetimi veya dış test yoktur. Yeni bir v2.4.0 fuzz kampanyası
koşulmadı; OpenPGP imzalama ve imzalı+şifreleme yolları birim/CLI/GnuPG testleriyle
kapsanır, fuzz hedefleriyle değil.

## 3. Varlıklar

Sürüm varlıkları yedi platform ZIP'ini hedefler (`linux-x86_64-gnu`,
`linux-aarch64-gnu`, `macos-native`, `macos-x86_64`, `windows-x86_64-msvc`,
`windows-x86_64-gnu`, `windows-aarch64-msvc`), ayrıca altı platform manifesti,
`RELEASE_MANIFEST.json`, `sbom.cdx.json` ve `SHA256SUMS`. CI'da derlenen altı platform
etiketi build-time provenance taşır; Windows GNU paketi yerelde derlenir ve kontrollü
yerel tekrarlanabilirlik kanıtı ile sürüm dosyası attestation'ını taşır; birleşik sürüm
dosyaları da sürüm dosyası attestation'ı taşır. crates.io `sable-cli` 2.4.0 ve Homebrew
tap bu sürüm için güncellendi; tap Linux (`52242200522`) ve macOS 15 Apple Silicon
(`52242200459`) üzerinde geçti. Installer smoke koşusu `52242113420`, üçüncü denemede
altı işin tümünü geçti (`install.sh` Linux x86_64/ARM64 ve macOS arm64/Intel,
`install.ps1` Windows x64/ARM64); 1. ve 2. denemelerde macOS ARM64 işi runner
bulunamadığı için kaybedilmişti. winget 2.4.0 manifesti
[microsoft/winget-pkgs#519512](https://github.com/microsoft/winget-pkgs/pull/519512)
olarak açık ve doğrulaması sürüyor; 2.3.0 (#519378) ve 2.1.1 (#519258) PR'ları açık.

## 4. Sınırlar / teslim edilmeyenler

- **Performans hedefi (age 1.4'ün %80'i) güvenilir biçimde karşılanmıyor**, özellikle
  çözmede; v2.2.0 ölçümleri gürültülü tek-makine gözlemleri olarak kalır ve bu sürümle
  iyileştirilmedi.
- **KMS/HSM entegrasyonu, donanım destekli Sable anahtarları, ssh-agent, TPM
  kullanıcı-varlığı/biyometrik/PCR politikası, anahtar escrow/kurtarma servisi ve v3**
  (üst veri gizliliği, ileri gizlilik, anti-replay, key commitment) uygulanmadı. TPM
  desteği parolayı bekleyişte mühürlemekle sınırlıdır.
- **Kod imzalama veya macOS notarization yoktur.** Build-time provenance CI'da derlenen
  altı platform etiketini kapsar; yerel Windows GNU paketi ve birleşik sürüm dosyaları
  sürüm dosyası attestation'ı taşır. SLSA seviye iddiası, reproducible-build kanıtı,
  Authenticode veya Developer ID sertifikası yoktur.
- **OpenPGP köprüsü:** güven ağı, iptal/son kullanma politikası, çoklu imzalayan, yalnız
  simetrik mesajlar, akıllı kart/gpg-agent, clearsigned düz metin çıkarımı veya RFC 9980
  kuantum sonrası destek yoktur. OpenPGP imzaları klasik kriptografi kullanır ve Sable
  hibrit imzası değildir. Yalnız GnuPG 2.4.9 birlikte çalışabilirliği test edildi.
- **age köprüsü:** `age1pq1`/PQ, `ssh-rsa`, plugin'ler veya etiketli donanım alıcıları
  yoktur; age dosyaları Sable imzası taşımaz; scrypt ve `ssh-ed25519` klasiktir.
- **TPM yolu:** `hardwareseal` 0.1.1 üçüncü taraftır ve denetlenmemiştir; aynı TPM ve
  etiketi kullanabilen her süreç parolayı açabilir; temizlenen/değiştirilen TPM veya
  taşınan dosya açılamaz; mühürlü dosya yedek değildir.
- SSH `-R` classical-only (X25519, ML-KEM yok) kalır. Üretim GUI'si yoktur. Yeni imzalama
  yolları için yeni fuzz kampanyası yoktur.
- Bağımsız denetim veya dış test yok; **Beta / Experimental**.

## 5. Katkılar ve bağlantılar

Team Lead: Edipcm. Topluluk desteği ve geri bildirimi: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. Bkz. [CREDITS](../CREDITS.md).

- [README](../README.tr.md) · [OpenPGP köprüsü](../docs/OPENPGP_INTEROP.md) · [Provenance](../docs/PROVENANCE.md) · [Durum](../docs/STATUS.md)
- [Anahtar yönetimi](../docs/KEY_MANAGEMENT.md) · [Sürüm süreci](../docs/RELEASE_PROCESS.md) · [Benchmark](../docs/BENCHMARK.md)
- [v2.3.0 sürüm notları](RELEASE_NOTES_v2.3.0.md) · [Tüm sürüm notları](README.md)
