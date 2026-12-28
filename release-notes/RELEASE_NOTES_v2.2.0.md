# Sable v2.2.0 Beta / Experimental (Nightwing — Paralel Akış ve age Köprüsü Sürümü) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v2.2.0.en.md)

**Tarih:** 28 Aralık 2026  
**Etiket:** `v2.2.0`  
**Cargo sürümü:** `2.2.0` (paket `sable-cli`, binary `sable`)  
**Durum:** **Beta / Experimental — dışarıdan test edilmedi, bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Nightwing** (Teen Titans). v2.1.1 üzerine yeni özellikler; Sable v1/v2 tel biçimleri değişmedi.

## 1. Değişenler

- **Paralel sınırlı parça akışı.** Parçalar sınırlı `rayon` havuzuyla işlenir (en fazla 8 worker, parti başına worker başına bir 64 KiB parça, 256 KiB stack). Sable v1/v2 tel biçimi, parça nonce/AAD ve çıktı sırası değişmedi. `SABLE_THREADS` (1 paralelliği kapatır) ve `SABLE_BATCH_CHUNKS` ayar kolları; çıktı yazımları partili. Tüm testler/KAT'ler geçti; 32 MiB Job Object testi encrypt tepe 7.4 MiB / decrypt tepe 24.2 MiB ile geçti.
- **`sable rekey`** bir konteyneri yeni Sable veya SSH alıcıları için taze CEK, dosya kimliği ve nonce önekiyle yeniden şifreler. İmzalı (v2) girdi yeni konteyner için `--sign` ister; `--allow-unsigned` açıkça v1'e dönüştürür; `--from`/`--trusted` eski göndereni sabitler. Geçici düz metin başarıda ve hatada silinir.
- **Yerel age v1 klasik X25519 köprüsü:** `sable age-encrypt` / `sable age-decrypt`, klasik `age1…` / `AGE-SECRET-KEY-1…` alıcıları için sıradan age v1 dosyalarını okuyup yazar. Gerçek `age 1.4.0` ile iki yönde 0/1/65535/65536/65537/131077 bayt ve çoklu alıcı için karşılaştırıldı. **`age1pq1` PQ alıcıları, scrypt/parola, SSH age alıcıları, plugin'ler, ASCII armor ve OpenPGP/RFC 9980 desteklenmez.** age dosyalarında Sable imzası yoktur. Klasik anahtar için `age-keygen -pq=false` gerekir (age 1.4 varsayılanı PQ).
- **SLSA sürüm provenance'ı:** `.github/workflows/attest-release.yml`, sürüm dosyaları için GitHub/Sigstore SLSA v1 artifact attestation'ı üretir; v2.1.1'in 16 dosyası `52189017031` run'ında attest edildi ve `gh attestation verify` ile doğrulandı. Bu bir sürüm-dosyası attestation'ıdır; **kod imzalama/notarization veya build-time provenance değildir**; bkz. [PROVENANCE](../docs/PROVENANCE.md).
- **Bağımlılıklar:** `rayon 1.12.0`, `chacha20poly1305 0.11.0`, `bech32 0.12.0`; SBOM 150 bileşen / 151 düğüm. v2.1.1'in `field-offset 0.3.8` ve Windows ARM64 paketi dahil.

## 2. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Rust testleri | **78 Windows / 80 Unix** (rekey + age testleri eklenir) |
| Test Me v11 | 86 kontrol, PASS |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.2.0`, 150 bileşen / 151 düğüm |
| Tekrarlanabilir binary (kontrollü yerel) | `bce3226cb719ca6e4a0e7b2ccb24f5af3e3e23b4413e3cfb408a171ccf0f1b02` — **2.162.688 B** |
| age 1.4 interop | iki yön, altı sınır boyutu + iki alıcı; yerelde doğrulandı |
| Bellek (32 MiB Job Object, 256 MiB) | encrypt tepe 7.4 MiB / decrypt tepe 24.2 MiB, round-trip eşleşti |
| Benchmark (en iyi gözlem, tek makine) | encrypt 900.8 / 941.9 / 1003.4 MiB/s (64/128/1024 MiB; age'in ~%82 / %80.5 / %79.9'u); decrypt 572.7 / 705.2 / 846.0 MiB/s (~%52 / %58 / %63); gürültülü, hedef kararlı değil |
| Derlemeler | Linux x86_64/ARM64, macOS arm64/Intel, Windows x64 MSVC/GNU, Windows ARM64 |

Bağımsız güvenlik denetimi veya dış test yoktur.

## 3. Varlıklar

Yedi platform ZIP'i (`linux-x86_64-gnu`, `linux-aarch64-gnu`, `macos-native`, `macos-x86_64`, `windows-x86_64-msvc`, `windows-x86_64-gnu`, `windows-aarch64-msvc`), altı manifest + `RELEASE_MANIFEST.json`, `sbom.cdx.json`, `SHA256SUMS`.
crates.io: `sable-cli` 2.2.0. Homebrew tap 2.2.0'a güncellenir.
Winget: 2.1.1 manifest PR'ı (microsoft/winget-pkgs#519258) doğrulamadaydı; 2.2.0 manifest güncellemesi onu takip eder.

## 4. Sınırlar / teslim edilmeyenler

- Performans hedefi (age 1.4'ün %80'i) **kararlı biçimde karşılanmıyor**, özellikle çözmede; referans Windows VM'de thread ölçeklenmesi mütevazı ve ölçümler gürültülü.
- age köprüsü yalnız klasik X25519; **age1pq1/PQ, scrypt, SSH age alıcıları, plugin'ler, armor veya OpenPGP yok**; age dosyalarında Sable imzası yok.
- SSH `-R` classical-only (X25519, ML-KEM yok) kalır.
- KMS/HSM/TPM, ssh-agent donanım entegrasyonu, anahtar escrow/kurtarma servisi, v3 biçimi (meta veri gizliliği, ileri gizlilik, anti-replay, key commitment), kod imzalama/notarization ve üretim GUI'si hâlâ yok.
- SLSA attestation'ı sürüm-dosyası attestation'ıdır; reproducible-build veya kod imzalama iddiası değildir. Bağımsız denetim/dış test yok.
- Build-time attestation ve imzalama adımları takip işidir.

## 5. Katkıda bulunanlar ve bağlantılar

Team Lead: Edipcm. Topluluk desteği ve geri bildirim: Xander1, GLoi, OneOneCat, SinaiT, Valar1, NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard, DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid, B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon, Vo1dWalker. Bkz. [CREDITS](../CREDITS.md).

- [README](../README.tr.md) · [age köprüsü](../docs/AGE_INTEROP.md) · [Anahtar yönetimi](../docs/KEY_MANAGEMENT.md)
- [Provenance](../docs/PROVENANCE.md) · [Benchmark](../docs/BENCHMARK.md) · [Durum](../docs/STATUS.md)
- [v2.1.1 sürüm notları](RELEASE_NOTES_v2.1.1.md) · [Tüm sürüm notları](README.md)
