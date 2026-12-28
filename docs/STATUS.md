# Sable — mühendislik durumu

> **Türkçe** | [English](STATUS.en.md)

**Durum:** **v2.3.0 Beta / Experimental (Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü)**.
Bağımsız denetlenmedi ve dışarıdan test edilmedi; üretim sırları için kullanmayın.
v1.0–v1.9 "Format-Frozen, Unaudited" etiketi tarihseldir; Beta / Experimental etiketi
sürdükçe biçim değişebilir.

Kullanıcı hızlı başlangıcı [README](../README.tr.md) içindedir. Bu sayfa, eskiden
README'de duran mühendislik kanıtları ve sürüm geçmişidir.

> **v2.3.0 sonrasında main'de yayınlanmamış:** `openpgp-sign` (ayrık, clearsigned ve
> yalnız imzalı) ve imzalı+şifreli mesajlar (`openpgp-encrypt --sign-key`) ile bunların
> Rust/CLI/GnuPG birlikte çalışabilirlik kapsamı main'dedir. Yayınlanmış v2.3.0
> artefaktlarında yer almaz; aşağıdaki v2.3.0 satırları ve sürüm geçmişi sürüm kanıtı
> olarak kalır. Main CI koşusu `52228319903` (kod commit'i `39f2d08`) on işin
> tamamında yeşildir; Unix test işi doctest dahil 100 Rust testi çalıştırdı ve
> `openpgp interop: failures=0`, `age testkit: passed=128 skipped=19` ile Test Me 86
> sonuçlarını bildirdi.

> **v2.3.0 sonrasında main'de yayınlanmamış build-time provenance:** paket build
> workflow'ları artık artifact'ları için build-time SLSA provenance üretir (bkz.
> [PROVENANCE](PROVENANCE.md)). `0f4a82a` commit'inde `platform-build.yml` koşusu
> `52231390878` (Linux x86_64 GNU, macOS native, Windows x86_64 MSVC),
> `linux-arm64.yml` koşusu `52231391169` ve `windows-arm64.yml` koşusu `52231390977`
> başarılı oldu. İlk `macos-v230.yml` denemesi (`52231421815`), GitHub macOS arm64 runner
> tahsis edemediği için 15 dakika sonra iptal edildi; yeniden deneme `52233700013`
> başarılı oldu. `gh attestation verify` altı hedef etiketini kapsayan yedi CI-derlenen
> ZIP'in tümü için geçti ve `buildSignerURI` olarak build workflow'unu,
> `buildSignerDigest` olarak `0f4a82a` değerini gösterdi. Yerelde derlenen Windows GNU
> paketi ve birleşik sürüm dosyaları sürüm dosyası attestation'ı olarak kalır.

## Güncel kontroller (v2.3.0)

| Kontrol | Sonuç |
|---|---|
| Rust testleri | **93 Windows / 96 Unix** (üçü Unix'e özel) |
| Test Me v11 smoke | 86 kontrol |
| ACVP vektörleri | 115 kısmi NIST projeksiyonu (sertifikasyon değil) |
| SMT çerçeveleme kontrolleri | 7 (Z3 model düzeyi) |
| Fuzz v2.2.0 | 120 sn/hedef × 7 hedef; Ubuntu + Windows `52119427857` koşusunda geçti (macOS işi orada iptal edildi), macOS-15 `52123744570` yeniden koşusunda geçti; rpgp/TPM yolları için yeni v2.3.0 kampanyası yok |
| Fuzz (v1.8 bağımlılıkları) | 180 sn/hedef × 7 hedef × 3 OS; run `52090590125` geçti |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.3.0`, 255 bileşen / 256 düğüm |
| Kontrollü yerel binary | `78049f5e36c7b4552e7c7fd0456a1f587321635ca89b96ebec89209290f396e3` — 8.363.008 B |
| Hosted Windows reproducibility | GNU-host Rust 1.100.0 sabitli; bloklayıcı. v2.3.0 run `52211372969`: iki derleme bayt-özdeş (`b32327fe…`, 8.370.688 B); v2.2.0 run `52094140380` (`6d62866a…`) |
| v2.3.0 main CI | run `52211372969` success (`cargo-deny`, testler, age testkit 128 geçti / 19 PQ atlandı, GnuPG OpenPGP interop, Test Me 86 ve bloklayıcı Windows reproducibility dahil) |
| v2.1.0 tag CI | run `52111447244` success (bloklayıcı Windows reproducibility dahil) |
| v2.2.0 main CI | run `52192706401` success (`cargo-deny`, testler ve bloklayıcı Windows reproducibility dahil) |
| v2.1.1 main CI | run `52184299250` success (`cargo-deny`, testler ve bloklayıcı Windows reproducibility dahil) |
| Linux ARM64 v2.1 | run `52118810566` success (cross derleme, QEMU altında Test Me v11) |
| macOS Intel v2.1 | run `52119437025` success (`macos-15` üzerinde `x86_64-apple-darwin`, Rosetta duman testi + Test Me v11) |
| Sürüm provenance'ı (v2.1.1) | run `52189017031` success; 16 sürüm dosyası için GitHub/Sigstore SLSA provenance v1; `gh attestation verify` OK; kod imzalama değil |
| Sürüm provenance'ı (v2.2.0) | run `52196658239` success; 16 sürüm dosyası için SLSA provenance v1; `gh attestation verify` OK; kod imzalama değil |
| Sürüm provenance'ı (v2.3.0) | run `52212942501` success; 16 sürüm dosyası için SLSA sürüm dosyası provenance'ı v1; `gh attestation verify` OK; kod imzalama değil |
| v2.2.0 derlemeleri | platform `52192708944`; Linux ARM64 `52192744504`; Windows ARM64 `52193078207`; macOS arm64 + Intel `52192774805` — success |
| Installer smoke (v2.2.0) | run `52196872621` — altı iş de geçti |
| v2.3.0 derlemeleri | platform `52211411091`; Linux ARM64 `52211375568`; Windows ARM64 `52211375627`; macOS arm64 + Intel `52211496221` — success |
| Installer smoke (v2.3.0) | run `52213016460` — altı iş de geçti |
| v2.0.1 tag CI | run `52107783436` success (bloklayıcı Windows reproducibility dahil) |
| v2.0 tag CI | run `52102736771` success (bloklayıcı Windows reproducibility dahil) |
| CLI binary | `sable` (crate paketi: `sable-cli`) |

v2.3.0 kontrollü kontrolü `78049f5e…` (8.363.008 bayt) üretti; tam hash yukarıdaki
tablodadır. Tam kapsam için v2.3.0 sürüm notlarına bakın.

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
- **`sable-cli` v2.3.0 crates.io'da yayında** (yayın workflow run `52211940189` —
  success; v2.2.0 `52196655179`, v2.1.1 `52184790171`, v2.1.0 `52182405473`). `sable`
  binary'sini kurar. crates.io'dan doğrulandı: `cargo install sable-cli --version
  2.3.0`, `sable 2.3.0 (Beta / Experimental)` kurdu (yerel kaynak derlemesi, 1 dk 21 sn).
- `cargo binstall sable-cli --version 2.3.0` GitHub-release metadata'sını kullanıp
  hazır v2.3.0 ZIP'ini **3,1 sn**'de kurdu (kaynaktan derleme yok) ve `sable 2.3.0
  (Beta / Experimental)` bildirdi. v2.2.0 3,5 sn sürmüştü; v2.1.0 koşusu metadata
  olmadığı için kaynaktan derleme yedeğine düşmüştü.
- Diğer klonsuz seçenekler sürüm kurucuları (`install.sh` / `install.ps1`), canlı
  Homebrew tap'i ve
  `cargo install --git https://github.com/Edipcm-hash/sable --locked --bin sable`'dır.
- `cargo install --path . --locked --offline` v2.2.0 için yerelde doğrulandı; v2.3.0
  sürüm binary'si Test Me v11'i geçti.
- Elle tetiklenen, opt-in workflow (`.github/workflows/publish-crates.yml`)
  `CARGO_REGISTRY_TOKEN` sırrı ile paketleyip yayınlar. v2.3.0'ın dry-run'ı
  (`52211589921`) ve gerçek yayını (`52211940189`) başarılı oldu; v2.1.0, v2.1.1 ve
  v2.2.0 aynı workflow ile crates.io e-posta doğrulamasından sonra yayınlandı (ilk
  gerçek koşu yüklemeden önce "verified email required" hatasıyla durdu).
- Homebrew tap'i **canlı**: https://github.com/Edipcm-hash/homebrew-sable (v2.3.0;
  macOS arm64/Intel + Linux x86_64/arm64). v2.3.0 tap CI'ı Linux
  (`52212988332`) ve macOS 15 Apple Silicon (`52212988319`) üzerinde geçti:
  `brew audit --strict --online`/kurulum/smoke. v2.2.0 Linux (`52196682359`) ve macOS
  (`52196682406`) koşularında geçmişti. Üçüncü taraf tap'leri için `brew trust` gerekir.
- `Edipcm.Sable` 2.3.0 winget manifestleri `packaging/winget/` altında, yerel
  `winget validate` geçiyor ve **microsoft/winget-pkgs#519378** olarak açık. Önceki
  2.1.1 manifesti **#519258** olarak açıktı (CLA kabul edildi, doğrulama tamamlandı).
  Yazım sırasında ikisi de birleştirilmedi.
- Yedi paket de v2.3.0 için yayında: Linux x86_64/ARM64, macOS Apple Silicon/Intel,
  Windows x64 MSVC/GNU ve Windows ARM64 MSVC. v2.3.0 derlemeleri: platform
  `52211411091`; Linux ARM64 `52211375568`; Windows ARM64 `52211375627`; macOS
  arm64 + Intel `52211496221`. Installer smoke run `52213016460` altı işi de geçti:
  `install.sh` Linux x86_64/ARM64 ve macOS arm64/Intel; `install.ps1` Windows
  x64/ARM64. Yayınlanan v2.3.0 binary'si Test Me v11 (86) geçti; imzalı+armorlu SSH
  alıcı akışı aynı testlerle kapsanıyor.

## Neyin içinde, neyin dışında

**v2.3.0 içinde:** Sable alıcıları için hibrit kuantum sonrası şifreleme (X25519 +
ML-KEM-768), hibrit gönderen imzaları (Ed25519 + ML-DSA-65), Argon2id kimlik koruması,
parçalı AES-256-GCM, ASCII armor, **classical-only SSH Ed25519 alıcıları (`-R` /
`--ssh-key`, suite 2; ML-KEM yok)**, paralel sınırlı parça akışı, `sable rekey`,
`sable passwd`, klasik X25519, scrypt ve `ssh-ed25519` alıcıları ile sıkı ASCII armor
destekleyen yerel age v1 köprüsü, klasik OpenPGP açık anahtarlı şifreleme/çözme/doğrulama
köprüsü (rpgp 0.23.1; yalnız açık sertifikalar), isteğe bağlı TPM 2.0 mühürlü parola
(`tpm-seal`, Windows/Linux), anahtar escrow/kurtarma runbook'u (kurtarma servisi değil),
SLSA sürüm dosyası attestation'ı, yerel güven deposu, doctor/quickstart, deterministik
KAT'ler, fuzz hedefleri, SBOM ve çoklu platform paketleri.

**v2.3.0 dışında:** bağımsız denetim/dış test; üst veri gizliliği/ileri gizlilik/
anti-replay içeren v3 biçimi; KMS/HSM/ssh-agent entegrasyonu veya donanım destekli Sable
anahtarları; parola kurtarma ve yönetilen escrow servisi; üretim seviyesinde GUI; kod
imzalama veya notarization; güvenilir %80 performans hedefi. age köprüsü `age1pq1`,
`ssh-rsa` veya plugin desteklemez. OpenPGP imzalama ve imzalı+şifreli mesajlar (v2.3.0
sonrasında main'e eklendi), güven ağı, iptal/son kullanma politikası, clearsigned düz
metin çıkarımı, yalnız simetrik mesajlar, akıllı kart/gpg-agent ve RFC 9980 kuantum
sonrası OpenPGP v2.3.0'da yoktur. TPM mührü yalnız donanım varlığına dayanır
(PIN/biyometrik/PCR politikası yok) ve donanım destekli Sable anahtarları değildir. SSH
alıcıları yalnız classical-only suite 2'dir (ML-KEM yok); bkz.
[SSH_KEYS](SSH_KEYS.md), [V3_DECISION](V3_DECISION.md), [AGE_INTEROP](AGE_INTEROP.md),
[OPENPGP_INTEROP](OPENPGP_INTEROP.md), [TPM](TPM.md) ve [tehdit modeli](THREAT_MODEL.md).

## Sürüm geçmişi

| Sürüm | Takma ad | Notlar |
|---|---|---|
| v2.3.0 Beta / Experimental | Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü | `passwd`, age scrypt/ssh-ed25519/armor, OpenPGP şifrele/çöz/doğrula, TPM mühürlü parola, TPM/escrow belgeleri |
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

- Tarihsel araştırma ve doğrulama kayıtları: [docs/research](research/README.md).
- Depoda artık `lab/` dizini yoktur. Deneysel SL-128 araştırması
  [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab) deposundadır ve
  Sable'a bağlı değildir.
- v1.8 ölçümleri ve bellek/soğuk önbellek kontrolleri için [BENCHMARK](BENCHMARK.md),
  işlevsel smoke kapsamı için [TEST_ME](TEST_ME.md) belgelerine bakın.
