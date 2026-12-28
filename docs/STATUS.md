# Sable — mühendislik durumu

> **Türkçe** | [English](STATUS.en.md)

**Durum:** **v2.2.0 Beta / Experimental (Bumblebee — Windows ARM64 ve bağımlılık tazeleme)**.
Bağımsız denetlenmedi ve dışarıdan test edilmedi; üretim sırları için kullanmayın.
v1.0–v1.9 "Format-Frozen, Unaudited" etiketi tarihseldir; Beta / Experimental etiketi
sürdükçe biçim değişebilir.

Kullanıcı hızlı başlangıcı [README](../README.tr.md) içindedir. Bu sayfa, eskiden
README'de duran mühendislik kanıtları ve sürüm geçmişidir.

## Güncel kontroller (v2.2.0)

| Kontrol | Sonuç |
|---|---|
| Rust testleri | **78 Windows / 80 Unix** (üçü Unix'e özel; 2 armor birim testi dahil) |
| Test Me v11 smoke | 86 kontrol |
| ACVP vektörleri | 115 kısmi NIST projeksiyonu (sertifikasyon değil) |
| SMT çerçeveleme kontrolleri | 7 (Z3 model düzeyi) |
| Fuzz v2.1.0 | 120 sn/hedef × 7 hedef; Ubuntu + Windows run `52119427857`, macOS-15 run `52123744570` — hepsi geçti |
| Fuzz (v1.8 bağımlılıkları) | 180 sn/hedef × 7 hedef × 3 OS; run `52090590125` geçti |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.2.0`, 150 bileşen / 151 düğüm |
| Kontrollü yerel binary | `bce3226cb719ca6e4a0e7b2ccb24f5af3e3e23b4413e3cfb408a171ccf0f1b02` — 2.162.688 B |
| Hosted Windows reproducibility | GNU-host Rust 1.100.0 sabitli; run `52094140380`'da iki derleme bayt-özdeş (`6d62866a…`); bloklayıcı |
| v2.1.0 tag CI | run `52111447244` success (bloklayıcı Windows reproducibility dahil) |
| v2.2.0 main CI | run `52192706401` success (`cargo-deny`, testler ve bloklayıcı Windows reproducibility dahil) |
| v2.1.1 main CI | run `52184299250` success (`cargo-deny`, testler ve bloklayıcı Windows reproducibility dahil) |
| Linux ARM64 v2.1 | run `52118810566` success (cross derleme, QEMU altında Test Me v11) |
| macOS Intel v2.1 | run `52119437025` success (`macos-15` üzerinde `x86_64-apple-darwin`, Rosetta duman testi + Test Me v11) |
| Sürüm provenance'ı (v2.1.1) | run `52189017031` success; 16 sürüm dosyası için GitHub/Sigstore SLSA provenance v1; `gh attestation verify` OK; kod imzalama değil |
| Sürüm provenance'ı (v2.2.0) | run `52196658239` success; 16 sürüm dosyası için SLSA provenance v1; `gh attestation verify` OK; kod imzalama değil |
| v2.2.0 derlemeleri | platform `52192708944`; Linux ARM64 `52192744504`; Windows ARM64 `52193078207`; macOS arm64 + Intel `52192774805` — success |
| Installer smoke (v2.2.0) | run `52196872621` — altı iş de geçti |
| v2.0.1 tag CI | run `52107783436` success (bloklayıcı Windows reproducibility dahil) |
| v2.0 tag CI | run `52102736771` success (bloklayıcı Windows reproducibility dahil) |
| CLI binary | `sable` (crate paketi: `sable-cli`) |

v2.2.0 kontrollü kontrolü `bce3226c…` (2.162.688 bayt) üretti; tam hash yukarıdaki
tablodadır. Tam kapsam için v2.2.0 sürüm notlarına bakın.

Yerel doğrulama komutları:

```powershell
cargo fmt --check
cargo clippy --all-targets --locked --offline -- -D warnings
cargo test --all-targets --locked --offline
cargo test --doc --locked --offline
python scripts/test_me.py --binary target/repro-a/release/sable.exe
python scripts/check_reproducible.py --offline
python scripts/check_docs.py
python scripts/trust_store.py --self-test
python scripts/validate_sbom.py --sbom sbom.cdx.json
```

`check_reproducible.py` aynı makinede kontrollü bir kontroldür; ortamlar arası garanti
değildir. Hosted ve yerel hash'lerin eşitliği iddia edilmez. Bkz.
[RELEASE_PROCESS](RELEASE_PROCESS.md).

## crates.io ve dağıtım durumu

- `crates.io`'daki **`sable` adı ilgisiz bir oyun motoruna aittir**; bu proje o adla
  `cargo install sable` yayınlayamaz.
- **`sable-cli` v2.2.0 crates.io'da yayında** (yayın workflow run `52196655179` —
  success; v2.1.1 `52184790171`, v2.1.0 `52182405473`). `sable` binary'sini kurar.
  crates.io'dan doğrulandı: `cargo install sable-cli --version 2.2.0`, `sable 2.2.0
  (Beta / Experimental)` kurdu.
- `cargo binstall sable-cli --version 2.2.0` yeni GitHub-release metadata'sını kullanıp
  hazır ZIP'i 3,5 sn'de kurdu (kaynaktan derleme yok). v2.1.0 binstall koşusu metadata
  olmadığı için kaynaktan derleme yedeğine düşmüştü.
- Diğer klonsuz seçenekler sürüm kurucuları (`install.sh` / `install.ps1`), canlı
  Homebrew tap'i ve
  `cargo install --git https://github.com/Edipcm-hash/sable --locked --bin sable`'dır.
- `cargo install --path . --locked --offline` yerelde doğrulandı: `sable.exe` kuruldu
  ve `sable 2.2.0 (Beta / Experimental)` bildirdi (v2.0.1 de daha önce doğrulandı).
- v2.1.0 için `cargo publish --dry-run --allow-dirty` 306 dosyayı paketleyip doğruladı
  (v2.0.0 dry-run: 287 dosya, 8,8 MiB). Elle tetiklenen, opt-in workflow
  (`.github/workflows/publish-crates.yml`) `CARGO_REGISTRY_TOKEN` sırrı ile paketleyip
  yayınlar; crates.io e-posta doğrulamasından sonra v2.1.0, v2.1.1 ve v2.2.0 yayınlandı (ilk
  gerçek koşu yüklemeden önce "verified email required" hatasıyla durdu).
- Homebrew tap'i **canlı**: https://github.com/Edipcm-hash/homebrew-sable (v2.2.0, macOS
  arm64/Intel + Linux x86_64/arm64). v2.2.0 tap CI'ı Linux (`52196682359`) ve macOS 15
  Apple Silicon (`52196682406`) üzerinde geçti: `brew audit --strict --online`/kurulum/
  smoke. Üçüncü taraf tap'leri için `brew trust` gerekir.
- `Edipcm.Sable` 2.1.1 winget manifestleri `packaging/winget/` altında, yerel
  `winget validate` geçiyor ve **microsoft/winget-pkgs#519258** olarak açık. CLA kabul
  edildi ve doğrulama tamamlandı (`10. Validation Completed` success) — **henüz
  birleştirilmedi**. 2.2.0 manifesti onu takip eder.
- Yedi paket de yayında: Linux x86_64/ARM64, macOS Apple Silicon/Intel, Windows x64
  MSVC/GNU ve Windows ARM64 MSVC. v2.2.0 derlemeleri: platform `52192708944`; Linux
  ARM64 `52192744504`; Windows ARM64 `52193078207`; macOS arm64 + Intel `52192774805`.
  Installer smoke run `52196872621` altı işi de geçti: `install.sh` Linux x86_64/ARM64
  ve macOS arm64/Intel; `install.ps1` Windows x64/ARM64. Yayınlanan v2.2.0 binary'si
  Test Me v11 (86) geçti; imzalı+armorlu SSH alıcı akışı v2.1.1'de doğrulandı ve aynı
  testlerle kapsanıyor.

## Neyin içinde, neyin dışında

**v2.2.0 içinde:** Sable alıcıları için hibrit kuantum sonrası şifreleme (X25519 +
ML-KEM-768), hibrit gönderen imzaları (Ed25519 + ML-DSA-65), Argon2id kimlik koruması,
parçalı AES-256-GCM, ASCII armor, **classical-only SSH Ed25519 alıcıları (`-R` /
`--ssh-key`, suite 2; ML-KEM yok)**, paralel sınırlı parça akışı, `sable rekey`, klasik
X25519 alıcıları için yerel age v1 köprüsü, SLSA sürüm dosyası attestation'ı, yerel
güven deposu, doctor/quickstart, deterministik KAT'ler, fuzz hedefleri, SBOM ve çoklu
platform paketleri.

**v2.2.0'de dışında:** bağımsız denetim/dış test, OpenPGP/RFC 9980, üst veri
gizliliği/ileri gizlilik/anti-replay içeren v3 biçimi, KMS/HSM/TPM entegrasyonu veya
donanım destekli anahtarlar, parola kurtarma ve yönetilen escrow servisi, üretim
seviyesinde GUI. age köprüsü `age1pq1`, `ssh-rsa` veya plugin desteklemez.
v2.2.0 sonrası yayınlanmamış geliştirme derlemesi `sable passwd`, scrypt ve
`ssh-ed25519` age alıcılarını, age dosyaları için sıkı ASCII armor'u, anahtar
escrow/kurtarma runbook'unu (kurtarma servisi değil) ve rpgp 0.23.1 üzerine kurulu
klasik OpenPGP açık anahtarlı şifreleme/çözme köprüsünü ekler (OpenPGP imzalama yok;
doğrulama yalnız açık sertifikalarla `--verify-key` veya `openpgp-verify` ile; RFC 9980
kuantum sonrası OpenPGP,
akıllı kart/gpg-agent entegrasyonu yok). SSH alıcıları yalnız classical-only suite
2'dir (ML-KEM yok); ayrıca isteğe bağlı bir TPM 2.0 mühürlü parola seçeneği
(`tpm-seal`, Windows/Linux; yalnız donanım varlığı, biyometrik/kullanıcı varlığı
politikası yok; donanım destekli Sable anahtarları değil) ekler. Bkz.
[SSH_KEYS](SSH_KEYS.md), [V3_DECISION](V3_DECISION.md), [AGE_INTEROP](AGE_INTEROP.md),
[OPENPGP_INTEROP](OPENPGP_INTEROP.md), [TPM](TPM.md) ve [tehdit modeli](THREAT_MODEL.md).

## Sürüm geçmişi

| Sürüm | Takma ad | Notlar |
|---|---|---|
| v2.2.0 Beta / Experimental | Nightwing — Paralel Akış ve age Köprüsü Sürümü | paralel parça akışı, `rekey`, yerel age v1 klasik X25519 köprüsü, SLSA sürüm attestation'ı |
| v2.1.1 Beta / Experimental | Bumblebee — Windows ARM64 ve bağımlılık tazeleme | `field-offset 0.3.8`; Windows ARM64; `install.ps1` mimarisi; binstall metadata |
| v2.1.0 Beta / Experimental | Bumblebee — SSH Klasik Alıcı Sürümü | `-R`/`--ssh-key` classical-only X25519-SSH suite 2; `ssh-key` bağımlılığı; ML-KEM iddiası yok |
| v2.0.1 Beta / Experimental | Terra — ASCII Armor düzeltmesi | sistem TEMP kullanılamadığında armor geçici dosya düzeltmesi |
| v2.0.0 Beta / Experimental | Terra — Dağıtım ve ASCII Armor Sürümü | armor, Beta etiketi, kurucular, README/hikâye yenileme |
| v1.9.0 Format-Frozen, Unaudited | Speedy — Doğrulama ve Prototip Sürümü | bellek/soğuk önbellek, pqfe, GUI prototipi, fuzz, bloklayıcı repro düzeltmesi |
| v1.8.0 Format-Frozen, Unaudited | Kid Flash — Bağımlılık Geçişi | rand 0.10 / aes 0.9 / aes-gcm 0.11 / argon2 0.6 |
| v1.7.0 Format-Frozen, Unaudited | Aqualad — Bakım Sürümü | CI, araç, benchmark, belge, platform paketleri |
| v1.6.0 Format-Frozen, Unaudited | Beast Boy — Karar Sürümü | v3 ertelendi, bakım modu |
| v1.5.0 Format-Frozen, Unaudited | Cyborg | birlikte çalışabilirlik kararı, benchmark temeli |
| v1.4.0 Format-Frozen, Unaudited | Starfire | yerel güven deposu, `--trusted` |
| v1.3.0 Format-Frozen, Unaudited | Raven | `doctor`, `quickstart`, Test Me #4 |
| v1.2.0 Format-Frozen, Unaudited | Buttercup — Güvenlik Güncellemesi | parola/DACL sertleştirme, `--require-signature` |
| v1.1.0 Stable Untested | Blossom | lisanslar, SMT çerçeveleme, çoklu-OS fuzz |
| v1.0.0 Stable Untested | Robin | dondurulmuş biçim/API/JSON temeli |
| vB-0.1–vB-0.9 Beta | Mordecai … Johnny Bravo | beta treni; sürüm notlarına bakın |
| v0.1.0–v0.9.0 alpha | Finn … Bubbles | MVP → verify/JSON |

Tüm sürüm notları: [release-notes/README](../release-notes/README.md). Tarihsel notlar
o sürümde geçerli olan etiketi korur.

## Tarihsel notlar

- Depoda artık `lab/` dizini yoktur. Deneysel SL-128 araştırması
  [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab) deposundadır ve
  Sable'a bağlı değildir.
- v1.8 ölçümleri ve bellek/soğuk önbellek kontrolleri için [BENCHMARK](BENCHMARK.md),
  işlevsel smoke kapsamı için [TEST_ME](TEST_ME.md) belgelerine bakın.
