# Sable v2.5.0 Beta / Experimental (Killer Frost — OpenPGP Simetrik Mesaj Sürümü) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v2.5.0.en.md)

**Tarih:** 28 Aralık 2026  
**Etiket:** `v2.5.0`  
**Cargo sürümü:** `2.5.0` (paket `sable-cli`, binary `sable`)  
**Durum:** **Beta / Experimental — dışarıdan test edilmedi ve bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Killer Frost** (DC). v2.4.0'a göre yeni özellik: parola tabanlı (simetrik),
isteğe bağlı imzalı OpenPGP mesajları. Sable v1/v2 konteyner ve kimlik tel biçimleri ile
mevcut CLI JSON alan kümeleri değişmedi. Parola tabanlı OpenPGP mesajları klasik
OpenPGP'dir; Sable hibrit şifrelemesi veya Sable gönderen imzası değildir; bağımsız denetim
veya dış test yoktur.

## 1. Ne değişti

- **Parola tabanlı OpenPGP şifreleme (`sable openpgp-encrypt --symmetric`):** alıcı
  sertifikası olmadan, parolayla şifrelenmiş oturum anahtarı (SKESK v4) ve SEIPD v1
  (AES-256) içeren bir OpenPGP mesajı yazar. S2K belirteci rpgp'nin varsayılan sayısıyla
  yinelemeli-tuzlu SHA-256'dır; **Argon2 değildir ve bellek-sert değildir**, bu nedenle
  mesaj parolası güçlü olmalıdır. Mesaj parolası `--message-passphrase-file` veya
  `--message-passphrase` ile verilir; `--sign-key` yoksa `--passphrase-file` /
  `--passphrase` da mesaj parolası olarak kabul edilir. `--symmetric` ile `--recipient`
  birlikte kullanılamaz. İkili ve `--armor` çıktı, akışlı girdi, atomik çıktı, `--force`
  üzerine yazma kuralları ve boş mesaj parolasının reddi uygulanır.
- **İmzalı parola tabanlı mesajlar (`openpgp-encrypt --symmetric --sign-key`):**
  şifrelemeden önce SHA-256 OpenPGP imzası ekler (imzala-sonra-şifrele) ve `openpgp-sign`
  ile aynı anahtar seçimini kullanır. İmza anahtarının parolası `--passphrase*` ile,
  mesaj parolası `--message-passphrase*` ile verilir; böylece parola korumalı bir imza
  anahtarı ve ayrı bir mesaj parolası birlikte kullanılabilir. Alıcı gömülü imzayı
  zorunlu kılmak ve doğrulamak için `--verify-key` vermelidir; vermezse çözme imzanın
  doğrulanmadığını bildiren uyarı verir. İmzasız mesaj veya hiçbir sertifikanın
  doğrulamadığı imza reddedilir ve çıktı bırakmaz.
- **Parola tabanlı çözme (`sable openpgp-decrypt --symmetric`):** `--passphrase-file`
  veya `--passphrase` mesaj parolasını verir ve `--key` ile `--symmetric` birlikte
  kullanılamaz. Zırhlı ve ikili mesajlar, ZIP/ZLIB/BZIP2 ve sıkıştırılmamış katmanlar
  rpgp tarafından işlenir. Yanlış parola veya kurcalanmış şifreli metin çıktısız
  başarısız olur; geçici düz metin Windows'ta mümkün olduğunca ACL ile sıkılaştırılır ve
  hatada silinir. `--verify-key` gömülü imzalar için yukarıdaki gibi çalışır.
- **GnuPG 2.4.9 birlikte çalışabilirliği:** isteğe bağlı interop betiği artık **81 PASS,
  0 failure** bildirir. Yeni kapsam: Sable simetrik → GnuPG (ikili ve zırhlı), GnuPG
  `--symmetric` → Sable, parola korumalı imza anahtarıyla Sable imzalı simetrik → GnuPG
  (`GOODSIG`), GnuPG imzalı `--symmetric` → Sable (gömülü imza doğrulandı), iki yönde
  yanlış mesaj parolasının reddi ve karışık simetrik+alıcı ya da parolasız simetrik
  isteklerin reddi. Önceki alıcı, imzalama, armor, sıkıştırma, kurcalama ve yanlış
  anahtar kontrollerinin tümü hâlâ geçer.
- **Testler ve belgeler:** iki CLI testi eklendi (toplam altı OpenPGP CLI testi);
  simetrik gidiş dönüş, armor, yanlış parola, kurcalanmış şifreli metin, imzasız/boş
  parola reddi, doğru/yanlış sertifikayla imzalı+simetrik doğrulama ve yanlış mesaj
  parolaları kapsanır. GnuPG interop betiği; OpenPGP köprüsü belgeleri, README, durum,
  tehdit modeli, uyumluluk, kurulum, anahtar yönetimi ve sürüm süreci belgeleri
  güncellendi. Yeni bağımlılık eklenmedi (rpgp 0.23.1 SKESK/SEIPD ve parola çözmeyi zaten
  kapsıyor); SBOM 255 bileşen / 256 düğüm olarak kaldı. README demo GIF'i v2.5.0 için
  yenilendi. Sable v1/v2 tel biçimleri ve mevcut JSON alan kümeleri değişmedi.

## 2. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Rust testleri | **99 Windows / 101 Unix** (`cargo test --all-targets`) ve bir doctest, tümü geçti |
| Test Me v11 | 86 kontrol, PASS |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.5.0`, 255 bileşen / 256 düğüm |
| Tekrarlanabilir binary (kontrollü yerel) | `45bd23f95dc3e596954d15d841f0bb826880e5942ef068bdd13d9cceb46ea820` — **8.800.256 B** |
| GnuPG 2.4.9 OpenPGP interop | `failures=0`, **81 PASS** kontrol; iki yönde parola tabanlı mesajlar (imzasız ve imzalı, ikili ve zırhlı) ve yanlış parola reddi dahil |
| age 1.4.0 interop / C2SP-CCTV testkit | v2.4.0'dan değişmedi (yerel age kodu değiştirilmedi); testkit 128 geçti, 19 hibrit-PQ vektörü atlandı, tag CI'da yeniden koşuldu |
| TPM 2.0 donanım kontrolü (Windows, yerel) | v2.5.0 sürüm binary'siyle 12/12 kontrol geçti; barındırılan CI'da koşulmuyor |
| Sürüm provenance'ı ve CI | tag koşuları tamamlanınca [STATUS](../docs/STATUS.md) belgesine kaydedilir: tag CI, platform/Linux ARM64/Windows ARM64/macOS derlemeleri, sürüm dosyası attestation'ı, crates.io yayını ve Homebrew doğrulaması |

Bağımsız güvenlik denetimi veya dış test yoktur. Yeni bir v2.5.0 fuzz kampanyası
koşulmadı; simetrik OpenPGP yolları CLI/GnuPG testleriyle kapsanır, fuzz hedefleriyle
değil. S2K yinelemeli-tuzlu SHA-256'dır, bellek-sert bir KDF değildir; mesaj parolası
sınırlayıcı etkendir.

## 3. Varlıklar

Sürüm varlıkları yedi platform ZIP'ini hedefler (`linux-x86_64-gnu`,
`linux-aarch64-gnu`, `macos-native`, `macos-x86_64`, `windows-x86_64-msvc`,
`windows-x86_64-gnu`, `windows-aarch64-msvc`), ayrıca altı platform manifesti,
`RELEASE_MANIFEST.json`, `sbom.cdx.json` ve `SHA256SUMS` (16 dosya). CI'da derlenen altı
platform etiketi `refs/tags/v2.5.0` etiketine bağlı build-time provenance taşır;
Windows GNU paketi yerelde derlenir ve kontrollü yerel tekrarlanabilirlik kanıtı ile
sürüm dosyası attestation'ını taşır; birleşik sürüm dosyaları da sürüm dosyası
attestation'ı taşır. crates.io `sable-cli` 2.5.0 ve Homebrew tap bu sürüm için
güncellendi; tap Linux (`52267213102`) ve macOS 15 Apple Silicon (`52267213053`)
üzerinde geçti. Installer smoke koşusu `52271630169` ikinci denemede altı işin tümünü
geçti (`install.sh` Linux x86_64/ARM64 ve macOS arm64/Intel, `install.ps1` Windows
x64/ARM64); önceki koşu her iki macOS işini runner bulunamadığı için kaybetti. winget
2.5.0 manifesti
[microsoft/winget-pkgs#519604](https://github.com/microsoft/winget-pkgs/pull/519604)
olarak açık ve doğrulaması sürüyor; 2.4.0 (#519512), 2.3.0 (#519378) ve 2.1.1 (#519258)
PR'ları doğrulamayı tamamladı ve dış inceleme ile birleştirmeyi bekliyor.

## 4. Sınırlar / teslim edilmeyenler

- **Performans hedefi (age 1.4'ün %80'i) güvenilir biçimde karşılanmıyor**, özellikle
  çözmede; bu sürümde yeni benchmark kampanyası veya optimizasyon yok.
- **KMS/HSM entegrasyonu, donanım destekli Sable anahtarları, ssh-agent, TPM
  kullanıcı-varlığı/biyometrik/PCR politikası, anahtar escrow/kurtarma servisi ve v3**
  (üst veri gizliliği, ileri gizlilik, anti-replay, key commitment) uygulanmadı. TPM
  desteği yalnız donanım varlığıyla parolayı bekleyişte mühürlemekle sınırlıdır.
- **Kod imzalama veya macOS notarization yoktur.** Build-time provenance CI'da derlenen
  altı platform etiketini kapsar; yerel Windows GNU paketi ve birleşik sürüm dosyaları
  sürüm dosyası attestation'ı taşır. SLSA seviye iddiası, reproducible-build kanıtı,
  Authenticode veya Developer ID sertifikası yoktur.
- **OpenPGP köprüsü:** parola tabanlı mesajlar artık destekleniyor, ancak yalnız SKESK v4
  + SEIPD v1 (AES-256) ve yinelemeli-tuzlu SHA-256 S2K ile. Argon2 S2K, OpenPGP
  AEAD/SEIPD v2, `--symmetric` ile `--recipient` karışımı, güven ağı, anahtar
  sunucusu/WKD keşfi, iptal/son kullanma politikası, çoklu imzalayan, clearsigned düz
  metin çıkarımı, akıllı kart/gpg-agent veya RFC 9980 kuantum sonrası destek yoktur.
  OpenPGP imzaları ve şifrelemesi klasik kriptografi kullanır ve Sable hibrit imzası
  değildir. Yalnız GnuPG 2.4.9 birlikte çalışabilirliği test edildi.
- **age köprüsü:** `age1pq1`/PQ, `ssh-rsa`, plugin'ler veya etiketli donanım alıcıları
  yoktur; age dosyaları Sable imzası taşımaz; scrypt ve `ssh-ed25519` klasiktir.
- **TPM yolu:** `hardwareseal` 0.1.1 üçüncü taraftır ve denetlenmemiştir; aynı TPM ve
  etiketi kullanabilen her süreç parolayı açabilir; temizlenmiş/değiştirilmiş TPM veya
  taşınmış dosya açılamaz; mühürlü dosya yedek değildir.
- SSH `-R` classical-only kalır (X25519, ML-KEM yok). Üretim GUI'si yok. Simetrik OpenPGP
  yolları için yeni fuzz kampanyası yok.
- Bağımsız denetim veya dış test yok; **Beta / Experimental**.

## 5. Teşekkürler ve bağlantılar

Team Lead: Edipcm. Topluluk desteği ve geri bildirim: Xander1, GLoi, OneOneCat, SinaiT,
Valar1, NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt,
ByteWizard, DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. Bkz. [CREDITS](../CREDITS.md).

- [README](../README.tr.md) · [OpenPGP köprüsü](../docs/OPENPGP_INTEROP.md) · [Durum](../docs/STATUS.md) · [Provenance](../docs/PROVENANCE.md)
- [Anahtar yönetimi](../docs/KEY_MANAGEMENT.md) · [Sürüm süreci](../docs/RELEASE_PROCESS.md) · [Benchmark](../docs/BENCHMARK.md)
- [v2.4.0 sürüm notları](RELEASE_NOTES_v2.4.0.md) · [Tüm sürüm notları](README.md)
