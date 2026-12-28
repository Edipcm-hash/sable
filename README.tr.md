# Sable

> [English](README.md) | **Türkçe**

> **Kuantum sonrası dosya şifreleme, yerleşik gönderen imzasıyla — tek komut, tek dosya, tek doğrulanabilir zarf.**

![15 saniyelik Sable demosu: şifrele, imzala, ASCII armor, doğrula, çöz](docs/assets/why-sable-demo.gif)

[![Durum: Beta / Experimental](https://img.shields.io/badge/durum-Beta%20%2F%20Experimental-d97706)](#durum-ve-sınırlar)
[![Dil: Rust](https://img.shields.io/badge/dil-Rust-orange)](https://www.rust-lang.org/)
[![Lisans: MIT OR Apache-2.0](https://img.shields.io/badge/lisans-MIT%20OR%20Apache--2.0-blue)](#lisans)

**Sable**, bir dosyayı bir veya daha fazla alıcı için hibrit **X25519 + ML-KEM-768**
anahtar kapsülleme ve **AES-256-GCM** ile şifreler; aynı konteyneri hibrit
**Ed25519 + ML-DSA-65** ile imzalayabilir — tek komutta. `encrypt` ile durursanız
gizlilik elde edersiniz; `--sign` eklerseniz alıcı, dosyayı çözerken üreticinin kim
olduğunu da doğrular.

> **Beta / Experimental — bağımsız denetlenmedi; üretim sırları için kullanmayın.**
> Eski "Format-Frozen" etiketi kaldırıldı: v2.0'da tel biçimi kullanıcı ve dış inceleme
> geri bildirimleriyle değişebilir. v1/v2 konteynerleri burada okunmaya devam eder.

## Sable ne çözer?

- **Şimdi topla, sonra çöz riski.** Anahtarlar X25519 **ve** ML-KEM-768'e (FIPS 203)
  kapsüllenir; birinin kırılması diğerini kırmaz. Dosya şifreleme 64 KiB doğrulanmış
  parçalarla AES-256-GCM kullanır.
- **"Bu dosyayı kim gönderdi?" sorusu ikinci araç olmadan.** age ve rage iyi şifreler
  ama gönderen doğrulamasını minisign gibi ikinci bir araca bırakır. Sable'ın v2
  konteyneri Ed25519 **ve** ML-DSA-65 imza footer'ı taşır; `decrypt --from <sigpub>`
  çözme sırasında göndereni doğrular, `verify` parola veya anahtar olmadan kontrol eder.
- **E-posta, sohbet veya bilete yapıştırma.** `--armor` konteyneri PEM benzeri Base64
  bloğuna sarar; `decrypt`, `verify` ve `inspect` armor'u otomatik algılar.
- **Yerel öncelikli gizlilik.** Kimlik dosyaları Argon2id korumalıdır (varsayılan 19 MiB,
  t=2); gizli anahtarlar makineden çıkmaz, çalışma anında telemetri veya ağ çağrısı yoktur.

Sable standart primitifleri birleştirir; kendi şifresini **icat etmez**. Deneysel SL-128
araştırması ayrı [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab)
deposundadır, bu crate veya binary'nin parçası değildir ve Sable tarafından kullanılmaz.

## Neden Sable?

| | Sable | age / rage | minisign |
|---|---|---|---|
| Hibrit PQ şifreleme | ✅ X25519 + ML-KEM-768 | ✅ (age 1.4) | — |
| Yerleşik gönderen imzası | ✅ Ed25519 + ML-DSA-65 | — (ikinci araç) | ✅ yalnız imza |
| Tek komut, tek dosya | ✅ `encrypt --sign` | ayrı adımlar | ayrı adımlar |
| Armor metin çıktısı | ✅ `--armor` | kısmi | ✅ |

Ayrıntılı karşılaştırma: [Neden Sable?](docs/WHY_SABLE.md). Tam yapı:
[biçim belgesi](docs/FORMAT.md).

## 30 saniyede kurulum

### Tek satırlık sürüm kurucusu (git clone yok)

**Linux / macOS**

```sh
curl -fsSL https://raw.githubusercontent.com/Edipcm-hash/sable/main/install.sh | sh
```

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/Edipcm-hash/sable/main/install.ps1 | iex
```

Kurucular en son [GitHub sürümünü](https://github.com/Edipcm-hash/sable/releases) alır,
Linux x86_64/ARM64 / macOS Apple Silicon/Intel / Windows x64/ARM64 için doğru binary'yi seçer, `SHA256SUMS`
ile doğrular ve `sable`'ı PATH'e ekler. Sürüm ZIP'leri her sürüme doğrudan eklenir.
(Windows ARM64 v2.1.1'den itibaren dahil; Linux ARM64 ve macOS Intel v2.1.0'a ilk
varlıklardan sonra eklendi.)

**Homebrew (macOS Apple Silicon/Intel, Linux x86_64/ARM64):**

```sh
brew tap Edipcm-hash/sable
brew trust Edipcm-hash/sable
brew install sable
```

Tap canlı: [Edipcm-hash/homebrew-sable](https://github.com/Edipcm-hash/homebrew-sable).
Linux ve macOS 15 CI'ında `brew audit --strict --online` ve kurulum duman testiyle
doğrulanır. Windows winget manifestleri
[microsoft/winget-pkgs#519258](https://github.com/microsoft/winget-pkgs/pull/519258)
(2.1.1; doğrulama tamamlandı, CLA kabul edildi),
[microsoft/winget-pkgs#519378](https://github.com/microsoft/winget-pkgs/pull/519378)
(2.3.0; doğrulama tamamlandı),
[microsoft/winget-pkgs#519512](https://github.com/microsoft/winget-pkgs/pull/519512)
(2.4.0; doğrulama tamamlandı),
[microsoft/winget-pkgs#519604](https://github.com/microsoft/winget-pkgs/pull/519604)
(2.5.0; doğrulama tamamlandı) ve
[microsoft/winget-pkgs#519774](https://github.com/microsoft/winget-pkgs/pull/519774)
(2.6.0; 01–07 kontrolleri geçti, 08–10 yazım sırasında beklemede) olarak açık; hiçbiri
henüz birleştirilmedi. Bkz. [paketleme](packaging/README.tr.md).

**Cargo (crates.io — v2.6.0 yayında):**

```sh
cargo install sable-cli --version 2.6.0
# veya: cargo install sable-cli
# veya cargo-binstall kuruluysa: cargo binstall sable-cli
```

Crate **`sable-cli`** adıyla yayında ve `sable` binary'sini kurar. `crates.io`'daki
`sable` adı ilgisiz bir oyun motoruna aittir; `cargo install sable` bu proje değildir.
crates.io'dan doğrulandı: `cargo install sable-cli --version 2.6.0`,
`sable 2.6.0 (Beta / Experimental)` kurdu. Git yedeği:

```sh
cargo install --git https://github.com/Edipcm-hash/sable --locked --bin sable
```

## Hızlı başlangıç

```sh
# 1. Kimlik üret: alice.sdrk (gizli), alice.sdrpub (şifreleme), alice.sigpub (doğrulama)
sable keygen --out alice.sdrk

# 2. Tek komutta şifrele ve imzala
sable encrypt rapor.pdf --to alice.sdrpub --sign alice.sdrk -o rapor.pdf.sdr

# 3. Çöz ve Alice'in imzasını zorunlu kıl
sable decrypt rapor.pdf.sdr --key alice.sdrk --from alice.sigpub -o rapor.pdf

# 4. Parola veya anahtar olmadan imzayı doğrula
sable verify rapor.pdf.sdr --from alice.sigpub
```

`keygen` parolayı etkileşimli sorar. Betik/CI için `--passphrase-file <özel-dosya>`
kullanın.

### ASCII armor (e-posta / sohbet uyumlu)

```sh
sable encrypt rapor.pdf --to bob.sdrpub --sign alice.sdrk --armor -o rapor.pdf.sdr.asc
sable verify rapor.pdf.sdr.asc --from alice.sigpub
sable decrypt rapor.pdf.sdr.asc --key bob.sdrk --from alice.sigpub -o rapor.pdf
```

Armorlu dosya `-----BEGIN SABLE MESSAGE-----` ile başlar, `-----END SABLE MESSAGE-----`
ile biter; aynı doğrulanmış konteynerin Base64'e sarılmış halidir. Armor tek başına
şifreleme değildir — göndereni güvenilir kanaldan doğrulayın.

### SSH anahtarları (classical-only)

`-R` bir `ssh-ed25519` açık anahtarı kabul eder ve dönüştürülmüş X25519 anahtarıyla
şifreler; `--ssh-key` eşleşen OpenSSH Ed25519 gizli anahtarıyla çözer (şifreli
anahtarlar `--passphrase-file` veya istemle çalışır):

```sh
sable encrypt rapor.pdf -R ~/.ssh/id_ed25519.pub --sign alice.sdrk --armor -o rapor.pdf.sdr.asc
sable verify rapor.pdf.sdr.asc --from alice.sigpub
sable decrypt rapor.pdf.sdr.asc --ssh-key ~/.ssh/id_ed25519 --from alice.sigpub -o rapor.pdf
```

**Bu alıcı yolu açıkça classical-only'dir: suite 2 X25519 kullanır, ML-KEM yoktur.**
Ed25519 SSH anahtarının ML-KEM gizli yarısı yoktur; alıcı gizliliği kuantum sonrası
değildir. Gönderen imzası (`--sign`) hibrit Ed25519 + ML-DSA-65 olarak kalır. Sable
`.sdrpub` ve SSH alıcıları tek konteynerde karıştırılamaz. RSA/ECDSA SSH anahtarları
reddedilir. Ayrıntılar ve sınırlar: [SSH anahtarları](docs/SSH_KEYS.md).

### OpenPGP imzalama (v2.4.0)

`sable openpgp-sign`, açıkça verilen bir gizli anahtarla (SHA-256) ayrık (ikili veya
`--armor`), clearsigned ve yalnız imzalı OpenPGP imzaları üretir.
`openpgp-encrypt --sign-key` şifrelemeden önce OpenPGP imzası ekler; alıcı bunu
`openpgp-decrypt --verify-key` ile doğrular.

```sh
sable openpgp-sign rapor.txt --key alice.sec.asc --armor -o rapor.txt.sig.asc
gpg --verify rapor.txt.sig.asc rapor.txt
sable openpgp-encrypt rapor.txt --recipient bob.asc --sign-key alice.sec.asc -o rapor.txt.gpg
sable openpgp-decrypt rapor.txt.gpg --key bob.sec.asc --verify-key alice.asc -o rapor.txt
```

### OpenPGP parola tabanlı mesajlar (v2.5.0)

`sable openpgp-encrypt --symmetric`, sertifikalara şifrelemek yerine parola tabanlı bir
OpenPGP mesajı (SKESK v4 + SEIPD v1, AES-256) yazar; `--sign-key` bir OpenPGP imzası
ekler. `openpgp-decrypt --symmetric` mesajı `--passphrase-file` / `--passphrase` ile
açar; `--verify-key` gömülü imzayı zorunlu kılıp doğrular. GnuPG 2.4.9 Sable'ın parola
mesajlarını, Sable da GnuPG'ninkileri imzasız ve imzalı olarak iki yönde açar.

```sh
sable openpgp-encrypt rapor.txt --symmetric --message-passphrase-file parola.txt -o rapor.txt.gpg
sable openpgp-encrypt rapor.txt --symmetric --message-passphrase-file parola.txt \
  --sign-key alice.sec.asc -o rapor.txt.gpg
sable openpgp-decrypt rapor.txt.gpg --symmetric --passphrase-file parola.txt \
  --verify-key alice.asc -o rapor.txt
gpg --pinentry-mode loopback --passphrase-file parola.txt --decrypt rapor.txt.gpg
```

S2K belirteci yinelemeli-tuzlu SHA-256'dır (Argon2 değil, bellek-sert değil); bu nedenle
mesaj parolası güçlü olmalıdır. Simetrik mesajlar klasiktir ve Sable hibrit şifrelemesi
taşımaz; `--symmetric` ile `--recipient` birlikte kullanılamaz.

Bu klasik OpenPGP'dir (RSA/ECDH/EdDSA); kuantum sonrası değildir ve Sable gönderen imzası
değildir. Doğrulama yalnız açık sertifikalara dayanır; güven ağı veya RFC 9980 kuantum
sonrası destek yoktur. Ayrıntılar ve sınırlar: [OpenPGP köprüsü](docs/OPENPGP_INTEROP.md).

### Eşikli kurtarma paylaşımları (v2.6.0)

`recovery-split`, bir kimlik parolasını GF(256) üzerinde Shamir gizli paylaşımı ile
2–32 paylaşıma böler (eşik 2 veya daha büyük); `recovery-combine` eşik sayıda paylaşımdan
parolayı yeniden oluşturur ve `.sdrk` dosyasını açarak doğrular.

```sh
sable recovery-split --key alice.sdrk --passphrase-file parola.txt \
  --shares 5 --threshold 3 --out-dir kurtarma-paylasimlari
sable recovery-combine --key alice.sdrk \
  --share kurtarma-paylasimlari/share-1-of-5.sable-recovery \
  --share kurtarma-paylasimlari/share-3-of-5.sable-recovery \
  --share kurtarma-paylasimlari/share-5-of-5.sable-recovery -o kurtarilan-parola.txt
```

Paylaşımlarda parola doğrulayıcı yoktur; bu nedenle `k`'dan az paylaşım parola hakkında
bilgi vermez, herhangi `k` paylaşım ise parolayla eşdeğerdir. Bu çevrimdışı bir
yardımcıdır; kurtarma veya escrow servisi değildir: `.sdrk` dosyası ve `k` paylaşım
birlikte gerekir, bozuk paylaşımlar yalnız `.sdrk` kontrolüyle tespit edilir ve
`sable passwd` mevcut paylaşımları geçersiz kılar. Ayrıntılar ve sınırlar:
[Kurtarma paylaşımları](docs/RECOVERY.md).

## Durum ve sınırlar

- **Beta / Experimental.** Bağımsız güvenlik denetimi, dış sızma testi, FIPS/ACVP
  sertifikasyonu yok. Testler, KAT'ler, fuzz koşuları ve CI mühendislik kontrolleridir;
  kanıt değildir. Üretim verisi veya gerçek sırlar için kullanmayın.
- **Bağımsız denetim durumu:** 28 Aralık 2026'da bağımsız inceleme başvuruları
  gönderildi. OTF Security Lab başvurusu `#24991` inceleme altında; OSTIF erken aşama
  olduğu için Sable'ı şu anda üstlenemeyeceğini bildirdi; Anthropic OSS Scanner kaydı
  [PR #1935](https://github.com/anthropics/oss-scanner/pull/1935) kayıt yapılmadan
  kapatıldı. **Hiçbiri kabul edilmedi/tamamlanmadı, tarama yapılmadı; bağımsız denetim,
  dış test veya rapor yok.** Bkz.
  [STATUS](docs/STATUS.md#bağımsız-denetim-durumu-yalnızca-başvuru).
- **v2.6.0'da yeni:** kimlik parolası için çevrimdışı N-of-K eşikli kurtarma paylaşımları
  (`sable recovery-split` / `sable recovery-combine`); yeni bağımlılık yok ve Sable
  v1/v2 biçimleri değişmedi. Bkz.
  [v2.6.0 sürüm notları](release-notes/RELEASE_NOTES_v2.6.0.md).
- **v2.5.0'da ayrıca:** OpenPGP parola tabanlı (simetrik) mesajlar:
  `sable openpgp-encrypt --symmetric [--sign-key]` ve
  `sable openpgp-decrypt --symmetric [--verify-key]`; GnuPG 2.4.9 ile birlikte çalışır.
  Bu eklemlidir ve Sable v1/v2 biçimlerini değiştirmedi. Bkz.
  [v2.5.0 sürüm notları](release-notes/RELEASE_NOTES_v2.5.0.md).
- v1.0–v1.9 **Format-Frozen** etiketi v2.0'da kaldırıldı. Eski sürüm notları bu tarihsel
  etiketi korur; güncel belgeler ve binary **Beta / Experimental** der.
- [Tehdit modeli](docs/THREAT_MODEL.md) neyin korunduğunu ve neyin korunmadığını listeler:
  üst veri gizliliği, ileri gizlilik, konteyner sayacı ötesinde anti-replay, anahtar
  kurtarma/escrow servisi (çevrimdışı N-of-K kurtarma paylaşımları vardır) veya KMS/HSM
  entegrasyonu yok.
- v1/v2 tel konteynerleri okunmaya devam eder; ancak Experimental etiketi sürdükçe
  v2.x içinde biçim kararlılığı vaat edilmez.

## Doğrulama özeti

| Kontrol | v2.6.0 |
|---|---:|
| Rust testleri (Windows / Unix) | 106 / 108 (`--all-targets`) ve 1 doctest |
| Test Me v11 smoke | 86 kontrol |
| ACVP vektörleri | 115 (kısmi NIST projeksiyonları) |
| SMT çerçeveleme kontrolleri | 7 |
| Fuzz kampanyası | v2.2.0: 120 sn/hedef × 7 hedef × 3 OS (Ubuntu, Windows, macOS-15); yeni rpgp/TPM/imzalama/simetrik/kurtarma yolları için yeni v2.3.0–v2.6.0 kampanyası yok |
| SBOM | 255 bileşen / 256 düğüm |
| Build-time provenance | 7 CI-derlenen ZIP (6 platform etiketi) `gh attestation verify` ile doğrulandı; yerel Windows GNU ve birleşik sürüm dosyaları sürüm dosyası attestation'ı taşır |

Tüm geçmiş, sürüm tablosu ve bu sayıları nasıl yeniden üreteceğiniz:
[Mühendislik durumu](docs/STATUS.md). Benchmark: [BENCHMARK](docs/BENCHMARK.md).

## Sable'ın arkasındaki hikâye

Bu, modern kriptografinin yalnızca çağrılmasını değil, nasıl birleştirildiğini öğrenmek
için başladı. Proje hibrit KEM, ikinci bir imza katmanı,
kilitli anahtar tamponları, tekrarlanabilir derlemeler, yerel güven deposu, birlikte
çalışabilirlik çalışmaları ve kullanıcı geri bildirimiyle biçimi erken dondurmaktan
vazgeçme kararıyla büyüdü. v2.0, dağıtımı açtığımız ve daha çok dinlediğimiz sürüm.
Kişisel teknik hikâye: [Sable nasıl kuruldu](docs/STORY.md).

## Belgeler

- [Neden Sable?](docs/WHY_SABLE.md) · [Biçim belgesi](docs/FORMAT.md) · [Tehdit modeli](docs/THREAT_MODEL.md) · [Güvenlik politikası](SECURITY.md)
- [Kurulum](docs/INSTALL.md) · [Anahtar yönetimi](docs/KEY_MANAGEMENT.md) · [Kurtarma paylaşımları](docs/RECOVERY.md) · [SSH anahtar notu](docs/SSH_KEYS.md)
- [Mühendislik durumu](docs/STATUS.md) · [Test Me](docs/TEST_ME.md) · [Benchmark](docs/BENCHMARK.md) · [Uyumluluk](docs/COMPATIBILITY.md)
  - [Sürüm süreci](docs/RELEASE_PROCESS.md) · [Değişiklik günlüğü](CHANGELOG.md#turkce) · [Tüm sürüm notları](release-notes/README.md) · [Yol haritası kapanışı](docs/ROADMAP_NEXT.md)
  - [Sürüm provenance'ı](docs/PROVENANCE.md) — GitHub/Sigstore build-time provenance (v2.4.0+) ve sürüm dosyası attestation'ları; kod imzalama değil
  - [age v1 köprüsü](docs/AGE_INTEROP.md) — yerel X25519, scrypt, ssh-ed25519 ve ASCII armor; age1pq1/ssh-rsa/OpenPGP yok
  - [OpenPGP köprüsü](docs/OPENPGP_INTEROP.md) — rpgp ile klasik açık anahtarlı ve parola tabanlı şifreleme/çözme; ayrık/clearsigned/yalnız imzalı imzalama, `--sign-key` imzalı+şifreli ve imzalı+simetrik mesajlar, açık sertifikalarla doğrulama; güven ağı veya RFC 9980 PQC yok
  - [TPM mühürlü parola](docs/TPM.md) — Windows/Linux'ta isteğe bağlı TPM 2.0 mühürlü parola; donanım destekli Sable anahtarları değil
- [GUI prototipi](docs/GUI_PROTOTYPE.md) · [Katkıda bulunma](CONTRIBUTING.tr.md) · [Destek](SUPPORT.tr.md) · [Teşekkürler](CREDITS.md)

## Teşekkürler

Sable, zamanını, takma adını ve geri bildirimini veren insanlar sayesinde var. Teşekkürler:
**Edipcm** (Team Lead), **Xander1**, **GLoi**, **OneOneCat**, **SinaiT**, **Valar1**,
**NeoCode**, **Andar**, **IstariDAT**, **DevKiller**, **C0deGhost**, **SyntaxError**,
**NuLLPo1nt**, **ByteWizard**, **DarkC0der**, **Ph4ntomX**, **R00tKing**, **CyberNinja**,
**H4x0rLord**, **DebugDemon**, **Scr1ptKid**, **B1naryBoy**, **KernelPnc**, **LogicLord**,
**P1xelPirate**, **StackOverlow**, **QueryQueen**, **C0dagon**, **Vo1dWalker**.

Tam teşekkür listesi: [CREDITS](CREDITS.md). Sable, Cartoon Network karakterlerinden
esinlenen hayran adları kullanır; bağlantı veya onay ima edilmez.

## Lisans

MIT OR Apache-2.0. Bkz. [LICENSE-MIT](LICENSE-MIT) ve [LICENSE-APACHE](LICENSE-APACHE).
