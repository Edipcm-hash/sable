# Sable — mühendislik durumu

> **Türkçe** | [English](STATUS.en.md)

**Durum:** **v2.1.1 Beta / Experimental (Bumblebee — Windows ARM64 ve bağımlılık tazeleme)**.
Bağımsız denetlenmedi ve dışarıdan test edilmedi; üretim sırları için kullanmayın.
v1.0–v1.9 "Format-Frozen, Unaudited" etiketi tarihseldir; Beta / Experimental etiketi
sürdükçe biçim değişebilir.

Kullanıcı hızlı başlangıcı [README](../README.tr.md) içindedir. Bu sayfa, eskiden
README'de duran mühendislik kanıtları ve sürüm geçmişidir.

## Güncel kontroller (v2.1.1)

| Kontrol | Sonuç |
|---|---|
| Rust testleri | **71 Windows / 73 Unix** (üçü Unix'e özel; 2 armor birim testi dahil) |
| Test Me v11 smoke | 86 kontrol |
| ACVP vektörleri | 115 kısmi NIST projeksiyonu (sertifikasyon değil) |
| SMT çerçeveleme kontrolleri | 7 (Z3 model düzeyi) |
| Fuzz v2.1.1 | 120 sn/hedef × 7 hedef; Ubuntu + Windows run `52119427857`, macOS-15 run `52123744570` — hepsi geçti |
| Fuzz (v1.8 bağımlılıkları) | 180 sn/hedef × 7 hedef × 3 OS; run `52090590125` geçti |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.1.1`, 142 bileşen / 143 düğüm |
| Kontrollü yerel binary | `9e36cce368d304cc96b91d48d399385b75841e01b72e64037e815727732951de` — 1.922.560 B |
| Hosted Windows reproducibility | GNU-host Rust 1.100.0 sabitli; run `52094140380`'da iki derleme bayt-özdeş (`6d62866a…`); bloklayıcı |
| v2.1.0 tag CI | run `52111447244` success (bloklayıcı Windows reproducibility dahil) |
| Linux ARM64 v2.1 | run `52118810566` success (cross derleme, QEMU altında Test Me v11) |
| macOS Intel v2.1 | run `52119437025` success (`macos-15` üzerinde `x86_64-apple-darwin`, Rosetta duman testi + Test Me v11) |
| v2.0.1 tag CI | run `52107783436` success (bloklayıcı Windows reproducibility dahil) |
| v2.0 tag CI | run `52102736771` success (bloklayıcı Windows reproducibility dahil) |
| CLI binary | `sable` (crate paketi: `sable-cli`) |

v2.0 kontrollü kontrolü `9e36cce3…` (1.922.560 bayt) üretti; tam hash yukarıdaki
tablodadır. Tam kapsam için v2.0 sürüm notlarına bakın.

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
- **`sable-cli` v2.1.1 crates.io'da yayında** (27 Aralık 2026 UTC; 28 Aralık yerel;
  yayın workflow run `52182405473` — success). `sable` binary'sini kurar. crates.io'dan
  doğrulandı: `cargo install sable-cli --version 2.1.1`, `sable 2.1.1 (Beta /
  Experimental)` kurdu. `cargo binstall sable-cli` ayrıca denenmedi.
- Diğer klonsuz seçenekler sürüm kurucuları (`install.sh` / `install.ps1`), canlı
  Homebrew tap'i ve
  `cargo install --git https://github.com/Edipcm-hash/sable --locked --bin sable`'dır.
- `cargo install --path . --locked --offline` yerelde doğrulandı: `sable.exe` kuruldu
  ve `sable 2.1.1 (Beta / Experimental)` bildirdi (v2.0.1 de daha önce doğrulandı).
- v2.1.1 için `cargo publish --dry-run --allow-dirty` 306 dosyayı paketleyip doğruladı
  (v2.0.0 dry-run: 287 dosya, 8,8 MiB). Elle tetiklenen, opt-in workflow
  (`.github/workflows/publish-crates.yml`) `CARGO_REGISTRY_TOKEN` sırrı ile paketleyip
  yayınlar; crates.io e-posta doğrulamasından sonra v2.1.1 yayınlandı (ilk gerçek koşu
  yüklemeden önce "verified email required" hatasıyla durdu).
- Homebrew tap'i **canlı**: https://github.com/Edipcm-hash/homebrew-sable (v2.1.1, macOS
  arm64/Intel + Linux x86_64/arm64); CI run `52120932699` `brew audit --strict --online` geçti,
  tap'ten kurdu ve Linux'ta `sable 2.1.1 (Beta / Experimental)` duman testini geçti.
  Üçüncü taraf tap'leri için `brew trust` gerekir. `Edipcm.Sable` 2.1.1 winget
  manifestleri `packaging/winget/` altında ve yerel `winget validate` geçiyor;
  `microsoft/winget-pkgs` deposuna **gönderilmedi**. Bkz. [packaging](../packaging/README.md).
- Artık hem macOS Apple Silicon hem macOS Intel paketleri yayınlanıyor (Intel cross
  derleme ve Rosetta testi, run `52119437025`); Linux ARM64 de yayında (run
  `52118810566`). Windows kurucusu yayınlanan v2.1.1 MSVC varlığına karşı
  çalıştırıldı ve `sable 2.1.1 (Beta / Experimental)` kurdu; yayınlanan v2.1.1 binary'si
  Test Me v11 (86 kontrol) ve `--ssh-key` ile imzalı+armorlu SSH alıcılı
  şifrele → doğrula → çöz akışını geçti. `install.sh` Ubuntu'da v2.1.1'a karşı test edildi
  (run `52120961924`, success; ayrıca `52119166449`); artık `aarch64` üzerinde Linux ARM64, `Darwin:x86_64`
  üzerinde macOS Intel varlığını seçer. v2.0.1 de daha önce test edilmişti (run `52110260382`).

## Neyin içinde, neyin dışında

**İçinde:** Sable alıcıları için hibrit kuantum sonrası şifreleme (X25519 + ML-KEM-768),
hibrit gönderen imzaları (Ed25519 + ML-DSA-65), Argon2id kimlik koruması, parçalı
AES-256-GCM, ASCII armor, **classical-only SSH Ed25519 alıcıları (`-R` / `--ssh-key`,
suite 2; ML-KEM yok)**, yerel güven deposu, doctor/quickstart, deterministik KAT'ler,
fuzz hedefleri, SBOM ve çoklu platform paketleri.

**v2.1'de dışında:** bağımsız denetim/dış test, OpenPGP/RFC 9980, üst veri gizliliği/ileri
gizlilik/anti-replay içeren v3 biçimi, KMS/HSM/TPM entegrasyonu, paralel parça akışı,
anahtar kurtarma/escrow, üretim seviyesinde GUI. SSH alıcıları yalnız classical-only
suite 2'dir (ML-KEM yok); bkz. [SSH_KEYS](SSH_KEYS.md), [V3_DECISION](V3_DECISION.md) ve
[tehdit modeli](THREAT_MODEL.md).

## Sürüm geçmişi

| Sürüm | Takma ad | Notlar |
|---|---|---|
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
