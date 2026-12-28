# Sable v2.1.0 Beta / Experimental (Bumblebee — SSH Klasik Alıcı Sürümü) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v2.1.en.md)

**Tarih:** 27 Aralık 2026  
**Etiket:** `v2.1.0`  
**Cargo sürümü:** `2.1.0` (paket `sable-cli`, binary `sable`)  
**Durum:** **Beta / Experimental — dışarıdan test edilmedi, bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Bumblebee** (Teen Titans) — **SSH Klasik Alıcı Sürümü**.

## 1. Özet

v2.1 mevcut SSH Ed25519 anahtarlarını Sable alıcısı olarak kullanılabilir yapar:

```sh
sable encrypt rapor.pdf -R ~/.ssh/id_ed25519.pub --sign alice.sdrk --armor -o rapor.pdf.sdr.asc
sable decrypt rapor.pdf.sdr.asc --ssh-key ~/.ssh/id_ed25519 --from alice.sigpub -o rapor.pdf
```

**Bu alıcı yolu açıkça classical-only'dir (suite 2): X25519, ML-KEM yok.** Ed25519 SSH
açık anahtarının ML-KEM gizli yarısı yoktur; CLI ve tüm belgeler bunu yazar. Gönderen
imzası (`--sign`) normal hibrit Ed25519 + ML-DSA-65 v2 footer'ı olarak kalır. Sable
`.sdrpub` alıcıları hibrit X25519 + ML-KEM-768 (suite 1) olmaya devam eder.

## 2. v2.0.1'den bu yana değişenler

- **SSH Ed25519 alıcıları:** `encrypt` üzerinde yeni `-R`/`--ssh-recipient <ssh_pubkey>`
  ve `decrypt` üzerinde `--ssh-key <openssh_private_key>`. OpenSSH açık/gizli anahtarları
  `ssh-key 0.7.1` ile ayrıştırılır; Ed25519→X25519 dönüşümü `ed25519-dalek`'in belgelenmiş
  X25519 metotlarını kullanır. Parola korumalı OpenSSH gizli anahtarları
  `--passphrase-file` veya istemle çalışır. RSA/ECDSA anahtarları ve SSH sertifikaları
  reddedilir.
- **Yeni suite 2 (`X25519-SSH`):** v1/v2 başlık ve alıcı girdisi boyutları değişmez;
  `mlkem_ct` 1088 sıfır bayt, `mlkem_ek` 1184 sıfır bayttır; KDF ayrı HKDF info etiketi
  (`sable/v{1,2}/hkdf-x25519-ssh-to-kek`) kullanır. Sable ve SSH alıcıları tek konteynerde
  karıştırılamaz.
- **Açık güvenlik etiketi:** suite 2 yalnız klasik X25519'dur; ileri gizlilik ve kuantum
  sonrası koruma yoktur. `inspect` şunu gösterir:
  `Suite: 2 (X25519 (SSH Ed25519, classical-only; no ML-KEM))`. Uzun ömürlü SSH imza
  anahtarının ECDH için yeniden kullanımı önerilmez; bkz. [SSH_KEYS](../docs/SSH_KEYS.md).
- **Belgeler:** README SSH bölümü gerçek komutları ve sınırları belgeler;
  [SSH_KEYS](../docs/SSH_KEYS.md) ve [FORMAT](../docs/FORMAT.md) §3.2 yapıyı ve tehdit
  sınırlarını verir.
- **Bağımlılıklar:** `ssh-key 0.7.1` (`ed25519` + `encryption` özellikleri) eklendi;
  SBOM 131/132'den 142 bileşen / 143 düğüme çıkar.

## 3. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Rust testleri | **71 Windows / 73 Unix** (2 SSH birim testi eklenir) |
| Test Me v11 | **86 kontrol**, PASS |
| ACVP / SMT | 115 / 7 (değişmedi) |
| Fuzz | v2.1.0: Ubuntu + Windows'da 120 sn/hedef × 7 hedef (run `52119427857`), macOS-15'te (run `52123744570`) — hepsi geçti; eski 180 sn × 3 OS run `52090590125` (v1.8 bağımlılıkları) |
| SSH akışı | Ed25519 pub→X25519, parola korumalı SSH anahtarı, imzalı+armorlu şifrele → doğrula → çöz; RSA/ECDSA ayrıştırıcı testlerinde reddedilir |
| Linux ARM64 paketi | `aarch64-unknown-linux-gnu` cross derleme; QEMU altında Test Me v11; run `52118810566` geçti |
| macOS Intel paketi | `macos-15` üzerinde `x86_64-apple-darwin` cross derleme; Rosetta duman testi + Test Me v11; run `52119437025` geçti |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.1.0`, 142 bileşen / 143 düğüm |
| Tekrarlanabilir binary (kontrollü yerel) | `f505ad5057fc8805a4e03fa25eb27ea39a8d9ee72bb394e49c666c094f0edaf0` — **1.922.560 B** |

Bağımsız güvenlik denetimi, dış test veya sertifikasyon yoktur. SSH suite 2 açıkça
**kuantum sonrası değildir**.

## 4. Varlıklar

- `sable-v2.1.0-windows-x86_64-gnu.zip` (birincil Windows GNU paketi)
- `sable-v2.1.0-linux-x86_64-gnu.zip`
- `sable-v2.1.0-linux-aarch64-gnu.zip` (aynı v2.1.0 sürümüne sonradan eklendi; cross derleme, QEMU duman testi)
- `sable-v2.1.0-macos-native.zip` (Apple Silicon)
- `sable-v2.1.0-macos-x86_64.zip` (Intel; aynı v2.1.0 sürümüne sonradan eklendi, Rosetta testli)
- `sable-v2.1.0-windows-x86_64-msvc.zip`
- `SHA256SUMS`, `RELEASE_MANIFEST.json`, platform manifestleri ve `sbom.cdx.json`
- **crates.io:** `sable-cli` 2.1.0 (binary `sable`), e-posta doğrulamasından sonra
  27 Aralık 2026 UTC'de yayınlandı; `cargo install sable-cli --version 2.1.0`
  crates.io'dan doğrulandı. `cargo install sable` başka bir crate'tir (ad başkasına ait).
- **Homebrew:** canlı tap https://github.com/Edipcm-hash/homebrew-sable
  (`brew tap Edipcm-hash/sable`, `brew trust Edipcm-hash/sable`, `brew install sable`).

İmza paketi yoktur; kod imzalama veya SLSA provenance yoktur.

## 5. Sınırlar / teslim edilmeyenler

- SSH Ed25519 alıcıları **classical-only**, ML-KEM yok, ileri gizlilik yok; RSA/ECDSA
  veya SSH sertifikaları yok; ssh-agent/donanım token desteği yok.
- Bağımsız denetim/dış test, OpenPGP/RFC 9980, winget kataloğuna gönderim (manifestler
  doğrulandı ama PR açılmadı), v3 biçimi, KMS/HSM entegrasyonu, paralel parça akışı ve
  üretim seviyesinde GUI hâlâ yok.
- v2.0.1 önceki sürümdür; v2.0.0/v2.0.1 sürüm notları tarihini korur.

## 6. Katkıda bulunanlar ve bağlantılar

Team Lead: Edipcm. Topluluk desteği ve geri bildirim: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. Bkz. [CREDITS](../CREDITS.md).

- [README](../README.tr.md) · [SSH anahtarları](../docs/SSH_KEYS.md) · [Biçim §3.2](../docs/FORMAT.md)
- [Test özeti v2.1 (TR)](../docs/assets/test-summary-v2.1.tr.png)
- [Durum](../docs/STATUS.md) · [Güvenlik](../SECURITY.md)
- [v2.0.1 sürüm notları](RELEASE_NOTES_v2.0.1.md) · [Tüm sürüm notları](README.md)
