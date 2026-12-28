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
(2.1.1; doğrulama tamamlandı, CLA kabul edildi) ve
[microsoft/winget-pkgs#519378](https://github.com/microsoft/winget-pkgs/pull/519378)
(2.3.0) olarak açık; ikisi de henüz birleştirilmedi. Bkz. [paketleme](packaging/README.tr.md).

**Cargo (crates.io — v2.3.0 yayında):**

```sh
cargo install sable-cli --version 2.3.0
# veya: cargo install sable-cli
# veya cargo-binstall kuruluysa: cargo binstall sable-cli
```

Crate **`sable-cli`** adıyla yayında ve `sable` binary'sini kurar. `crates.io`'daki
`sable` adı ilgisiz bir oyun motoruna aittir; `cargo install sable` bu proje değildir.
crates.io'dan doğrulandı: `cargo install sable-cli --version 2.3.0`,
`sable 2.3.0 (Beta / Experimental)` kurdu. Git yedeği:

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

## Durum ve sınırlar

- **Beta / Experimental.** Bağımsız güvenlik denetimi, dış sızma testi, FIPS/ACVP
  sertifikasyonu yok. Testler, KAT'ler, fuzz koşuları ve CI mühendislik kontrolleridir;
  kanıt değildir. Üretim verisi veya gerçek sırlar için kullanmayın.
- **v2.3.0 sonrasında main'de yayınlanmamış:** OpenPGP imzalama (`sable openpgp-sign`:
  ayrık, clearsigned ve yalnız imzalı mesajlar) ve imzalı+şifreli mesajlar
  (`sable openpgp-encrypt --sign-key`) main'de uygulandı ve GnuPG birlikte çalışabilirlik
  testleriyle kapsanıyor. Bir sonraki sürüme kadar yayınlanmış v2.3.0 arşivlerinde,
  crate'te, Homebrew veya winget paketlerinde yer almaz. Bkz.
  [OpenPGP köprüsü](docs/OPENPGP_INTEROP.md).
- v1.0–v1.9 **Format-Frozen** etiketi v2.0'da kaldırıldı. Eski sürüm notları bu tarihsel
  etiketi korur; güncel belgeler ve binary **Beta / Experimental** der.
- [Tehdit modeli](docs/THREAT_MODEL.md) neyin korunduğunu ve neyin korunmadığını listeler:
  üst veri gizliliği, ileri gizlilik, konteyner sayacı ötesinde anti-replay, anahtar
  kurtarma/escrow veya KMS/HSM entegrasyonu yok.
- v1/v2 tel konteynerleri okunmaya devam eder; ancak Experimental etiketi sürdükçe
  v2.x içinde biçim kararlılığı vaat edilmez.

## Doğrulama özeti

| Kontrol | v2.3.0 |
|---|---:|
| Rust testleri (Windows / Unix) | 93 / 96 (üçü Unix'e özel) |
| Test Me v11 smoke | 86 kontrol |
| ACVP vektörleri | 115 (kısmi NIST projeksiyonları) |
| SMT çerçeveleme kontrolleri | 7 |
| Fuzz kampanyası | v2.2.0: 120 sn/hedef × 7 hedef × 3 OS (Ubuntu, Windows, macOS-15); yeni rpgp/TPM yolları için yeni v2.3.0 kampanyası yok |
| SBOM | 255 bileşen / 256 düğüm |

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
- [Kurulum](docs/INSTALL.md) · [Anahtar yönetimi](docs/KEY_MANAGEMENT.md) · [SSH anahtar notu](docs/SSH_KEYS.md)
- [Mühendislik durumu](docs/STATUS.md) · [Test Me](docs/TEST_ME.md) · [Benchmark](docs/BENCHMARK.md) · [Uyumluluk](docs/COMPATIBILITY.md)
  - [Sürüm süreci](docs/RELEASE_PROCESS.md) · [Değişiklik günlüğü](CHANGELOG.md#turkce) · [Tüm sürüm notları](release-notes/README.md) · [Yol haritası kapanışı](docs/ROADMAP_NEXT.md)
  - [Sürüm provenance'ı](docs/PROVENANCE.md) — GitHub/Sigstore sürüm dosyası attestation'ları (v2.3.0) ve v2.3.0 sonrasında main'e eklenen build-time provenance; kod imzalama değil
  - [age v1 köprüsü](docs/AGE_INTEROP.md) — yerel X25519, scrypt, ssh-ed25519 ve ASCII armor; age1pq1/ssh-rsa/OpenPGP yok
  - [OpenPGP köprüsü](docs/OPENPGP_INTEROP.md) — rpgp ile klasik açık anahtarlı şifreleme/çözme; ayrık/clearsigned/yalnız imzalı imzalama, `--sign-key` imzalı+şifreli mesajlar ve açık sertifikalarla doğrulama (imzalama v2.3.0 sonrasında main'e eklendi); güven ağı veya RFC 9980 PQC yok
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
