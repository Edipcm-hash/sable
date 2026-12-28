# Sable v2.1.1 Beta / Experimental (Bumblebee — Windows ARM64 ve bağımlılık tazeleme) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v2.1.1.en.md)

**Tarih:** 28 Aralık 2026  
**Etiket:** `v2.1.1`  
**Cargo sürümü:** `2.1.1` (paket `sable-cli`, binary `sable`)  
**Durum:** **Beta / Experimental — dışarıdan test edilmedi, bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Bumblebee** (yama sürümü).

## 1. Özet

v2.1.1, v2.1.0 üzerine tel biçimi veya CLI seçeneği değiştirmeyen bir yama sürümüdür:

- **Windows ARM64:** native `aarch64-pc-windows-msvc` paketi (`windows-11-arm` derlemesi,
  Test Me v11) ve `install.ps1` içinde otomatik mimari seçimi.
- **Bağımlılık tazeleme:** `field-offset 0.3.7` crates.io'da yanked oldu; kilitli bağımlılık
  artık `field-offset 0.3.8` (`windows-acl` üzerinden). `cargo-deny` yeniden geçiyor.
- **cargo-binstall:** paket metadata'sı hedef başına GitHub release ZIP'lerini gösterir;
  `cargo binstall sable-cli` kaynaktan derlemek yerine hazır binary'yi kurabilir.
- **Doğrulama:** Homebrew tap'inin macOS 15 Apple Silicon kurulumu geçti; `install.sh`
  smoke Linux x86_64 + ARM64 ve macOS Apple Silicon'ı; `install.ps1` Windows x64 + ARM64'ü kapsar.

## 2. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Rust testleri | 71 Windows / 73 Unix (değişmedi) |
| Test Me v11 | 86 kontrol, PASS |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.1.1`, 142 bileşen / 143 düğüm |
| Tekrarlanabilir binary (kontrollü yerel) | `9e36cce368d304cc96b91d48d399385b75841e01b72e64037e815727732951de` — **1.922.560 B** |
| Windows ARM64 derleme | run `52184331351` — success (`windows-11-arm`, Test Me v11) |
| Platform derlemeleri (Linux x86_64, Windows MSVC, macOS) | run `52184264537` — success; Linux ARM64 `52184299153`; macOS arm64 + Intel `52184345322` |
| Homebrew v2.1.1 tap | Linux run `52185375955` + macOS 15 Apple Silicon run `52185375921` — success (`brew audit`/kurulum/smoke) |
| Installer smoke | run `52184264942` — altı iş de geçti: Linux x86_64/ARM64, macOS arm64/Intel, Windows x64/ARM64 |
| cargo-binstall | `cargo binstall sable-cli --version 2.1.1` yeni metadata ile GitHub release ZIP'ini indirdi ve `sable 2.1.1`'i 3,1 sn'de kurdu (kaynaktan derleme yok) |

Bağımsız güvenlik denetimi veya dış test yok; SSH `-R` alıcıları classical-only
(X25519, ML-KEM yok, ileri gizlilik yok) kalır.

## 3. Varlıklar

- `sable-v2.1.1-windows-x86_64-gnu.zip`
- `sable-v2.1.1-linux-x86_64-gnu.zip`
- `sable-v2.1.1-linux-aarch64-gnu.zip`
- `sable-v2.1.1-macos-native.zip` (Apple Silicon)
- `sable-v2.1.1-macos-x86_64.zip` (Intel)
- `sable-v2.1.1-windows-x86_64-msvc.zip`
- `sable-v2.1.1-windows-aarch64-msvc.zip` (yeni)
- `SHA256SUMS`, `RELEASE_MANIFEST.json`, platform manifestleri ve `sbom.cdx.json`

crates.io: `sable-cli` 2.1.1. Homebrew tap'i 2.1.1; 2.1.1 winget manifestleri
microsoft/winget-pkgs#519258 olarak açıktır ve katkıcı CLA'sını bekler.

**Provenance:** v2.1.1'in 16 sürüm dosyası için GitHub/Sigstore SLSA v1 artifact
attestation'ı (run `52189017031`); `gh attestation verify <dosya> --repo Edipcm-hash/sable`
geçti. Bu bir sürüm-dosyası attestation'ıdır; kod imzalama/notarization veya
build-time/reproducibility kanıtı değildir — bkz. [PROVENANCE](../docs/PROVENANCE.md).

## 4. Sınırlar / teslim edilmeyenler

Bağımsız denetim/dış test, OpenPGP/RFC 9980, v3 biçimi (meta veri gizliliği, ileri
gizlilik, anti-replay, key commitment), KMS/HSM/TPM entegrasyonu, anahtar
rotasyonu/escrow, paralel parça akışı, üretim GUI'si ve kod imzalama/SLSA bu yamanın
dışındadır. Sürüm Beta / Experimental kalır.

## 5. Katkıda bulunanlar ve bağlantılar

Team Lead: Edipcm. Topluluk desteği ve geri bildirim: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. Bkz. [CREDITS](../CREDITS.md).

- [README](../README.tr.md) · [Test özeti v2.1.0 (TR)](../docs/assets/test-summary-v2.1.1.tr.png)
- [Durum](../docs/STATUS.md) · [Güvenlik](../SECURITY.md)
- [v2.1.0 sürüm notları](RELEASE_NOTES_v2.1.md) · [Tüm sürüm notları](README.md)
