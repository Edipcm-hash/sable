# Sable — mühendislik durumu

> **Türkçe** | [English](STATUS.en.md)

**Durum:** **v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü)**.
Bağımsız denetlenmedi ve dışarıdan test edilmedi; üretim sırları için kullanmayın.
v1.0–v1.9 "Format-Frozen, Unaudited" etiketi tarihseldir; Beta / Experimental etiketi
sürdükçe biçim değişebilir.

Kullanıcı hızlı başlangıcı [README](../README.tr.md) içindedir. Bu sayfa, eskiden
README'de duran mühendislik kanıtları ve sürüm geçmişidir.

> **v2.6.0 sürüm kanıtı:** kimlik parolası için çevrimdışı N-of-K eşikli kurtarma
> paylaşımları (`recovery-split` / `recovery-combine`) dahildir. `03e8a29` commit'indeki
> tag CI `52277137557` tüm işlerde geçti (Unix doctest dahil 109 test,
> `openpgp interop: failures=0` ve 81 PASS kontrol, `recovery cross-check: failures=0`,
> age testkit 128 geçti / 19 atlandı, Test Me 86). Tag derlemeleri `52281651035`
> (platform-build; Linux x86_64, macOS native, Windows x86_64 MSVC), `52281655109`
> (Linux ARM64), `52281659184` (Windows ARM64) ve `52298522350` (macOS native + Intel;
> 15 dakikalık dört runner kapasitesi iptalinden sonra beşinci deneme) başarılı oldu.
> Sürüm dosyası attestation'ı `52301144295` 16 dosyanın tümünü doğruladı, crates.io
> yayını `52284253655` başarılı oldu, installer smoke `52301148935` altı işin tümünü
> birinci denemede geçti, Homebrew Linux doğrulaması `52301749481` geçti (macOS
> doğrulama yeniden denemesi `52301749472` yazım sırasında sıradaydı) ve winget 2.6.0
> PR'ı `#519774`'tür. Yerel kontroller: `fmt`/`clippy` temiz; 106 Windows / 108 Unix
> all-targets testi ve bir doctest; Test Me 86; kontrollü yerel tekrarlanabilir binary
> `52c616ed…` (8.869.376 B); bağımsız kurtarma çapraz kontrolü 21/21 (failures=0);
> GnuPG 2.4.9 OpenPGP interop `failures=0` (81 PASS kontrol); TPM 12/12. v2.5.0 sürüm
> kanıtı aşağıdaki tabloda ve sürüm geçmişinde kalmaya devam eder.

## Güncel kontroller (v2.6.0)

| Kontrol | Sonuç |
|---|---|
| Rust testleri | **106 Windows / 108 Unix** (`cargo test --all-targets`) ve bir doctest |
| Test Me v11 smoke | 86 kontrol |
| ACVP vektörleri | 115 kısmi NIST projeksiyonu (sertifikasyon değil) |
| SMT çerçeveleme kontrolleri | 7 (Z3 model düzeyi) |
| Fuzz v2.2.0 | 120 sn/hedef × 7 hedef; Ubuntu + Windows `52119427857` koşusunda geçti (macOS işi orada iptal edildi), macOS-15 `52123744570` yeniden koşusunda geçti; rpgp/TPM/imzalama/simetrik/kurtarma yolları için yeni v2.3.0–v2.6.0 kampanyası yok |
| Fuzz (v1.8 bağımlılıkları) | 180 sn/hedef × 7 hedef × 3 OS; run `52090590125` geçti |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.6.0`, 255 bileşen / 256 düğüm |
| Kontrollü yerel binary | `52c616edd2f6ed4823994344e9227f90d99e5e40e0bcf7b7dca9d52ee144e295` — 8.869.376 B |
| Kurtarma paylaşımı bağımsız çapraz kontrolü | 21/21 geçti (`failures=0`): bağımsız Python uygulamasında GF(256) Shamir interpolasyonu, CLI turu, kurcalanmış/karışık/yinelenen/yanlış kimlik reddi |
| GnuPG 2.4.9 OpenPGP interop (v2.6.0 sürüm binary'si) | `failures=0`, 81 PASS kontrol; iki yönde parola tabanlı mesajlar (imzasız ve imzalı, ikili ve zırhlı) ve yanlış parola reddi dahil |
| TPM 2.0 donanım kontrolü (v2.6.0 sürüm binary'si, yerel) | **12/12** geçti; barındırılan CI'da koşulmuyor |
| Build-time provenance (yayın öncesi tatbikat) | Sürümden önce `gh attestation verify`, `0f4a82a` commit'inde 7 CI-derlenen ZIP / 6 platform etiketi için geçti; koşular `52231390878` (platform-build), `52231391169` (Linux ARM64), `52231390977` (Windows ARM64), `52233700013` (macOS native + Intel). İlk macOS denemesi (`52231421815`), macOS arm64 runner bulunamadığı için 15 dk sonra iptal edilmişti. Bu tatbikat tarihseldir; v2.4.0 tag kanıtı sonraki satırdır |
| Build-time provenance (v2.4.0 tag) | `gh attestation verify`, `--source-ref refs/tags/v2.4.0 --source-digest 53cc788…` ile 7 CI-derlenen ZIP / 6 platform etiketi için geçti; imzalayan workflow'lar `platform-build.yml`, `linux-arm64.yml`, `windows-arm64.yml`, `macos-v240.yml` `@refs/tags/v2.4.0` gösterir; koşular `52239654997`, `52239658121`, `52239661735`, `52239665115`. Windows GNU yerel paketi ve birleşik sürüm dosyaları yalnız sürüm dosyası attestation'ı taşır |
| Build-time provenance (v2.5.0 tag) | `gh attestation verify`, `--source-ref refs/tags/v2.5.0 --source-digest 564ed75…` ile 7 CI-derlenen ZIP / 6 platform etiketi için geçti; imzalayan workflow'lar `platform-build.yml` (koşu `52253382023`), `linux-arm64.yml` (`52253385595`), `windows-arm64.yml` (`52253389643`) ve `macos-v250.yml` (`52265372070`) `@refs/tags/v2.5.0` gösterir. Windows GNU yerel paketi ve birleşik sürüm dosyaları yalnız sürüm dosyası attestation'ı taşır |
| Build-time provenance (v2.6.0 tag) | `gh attestation verify`, `--source-ref refs/tags/v2.6.0 --source-digest 03e8a29…` ile altı CI-derlenen paket (altı hedef etiketi; macOS native her iki workflow'u üzerinden doğrulanan yedi ZIP) için geçti; imzalayan workflow'lar `platform-build.yml` (koşu `52281651035`), `linux-arm64.yml` (`52281655109`), `windows-arm64.yml` (`52281659184`) ve `macos-v260.yml` (`52298522350`) `@refs/tags/v2.6.0` gösterir. Windows GNU yerel paketi ve birleşik sürüm dosyaları yalnız sürüm dosyası attestation'ı taşır |
| Hosted Windows reproducibility | GNU-host Rust 1.100.0 sabitli; bloklayıcı. v2.6.0 run `52277137557`: iki derleme bayt-özdeş (`89a361f6…`, 8.877.568 B); yerel kontrollü derlemeden (`52c616ed…`, 8.869.376 B) farklıdır ve eşitlik iddia edilmez. v2.5.0 run `52249657570`: iki derleme bayt-özdeş (`f59f72c5…`, 8.808.448 B); yerel kontrollü derlemeden (`45bd23f9…`, 8.800.256 B) farklıdır ve eşitlik iddia edilmez. v2.4.0 run `52236092574` (`eed91ead…`, 8.773.120 B); v2.3.0 run `52211372969` (`b32327fe…`); v2.2.0 run `52094140380` (`6d62866a…`) |
| v2.6.0 tag CI | run `52277137557`, `03e8a29` commit'inde success (tüm işler: `cargo-deny`, testler, age testkit 128 geçti / 19 atlandı, GnuPG OpenPGP interop `failures=0` ve 81 PASS kontrol, `recovery cross-check: failures=0`, Test Me 86, bloklayıcı Windows reproducibility, formal, audit, OSV) |
| v2.5.0 tag CI | run `52249657570`, `564ed75` commit'inde success (on işin tümü: `cargo-deny`, testler, age testkit 128 geçti / 19 atlandı, GnuPG OpenPGP interop `failures=0` ve 81 PASS kontrol, Test Me 86, bloklayıcı Windows reproducibility, formal, audit, OSV). `cda6cfb` üzerindeki önceki CI koşusu yalnız iki yeni Unix OpenPGP testinde başarısız oldu (parola dosyaları sahip-dışı okunabilirdi); özel test parola yazıcısı düzeltmesi `564ed75`'e girdi |
| v2.4.0 tag CI | run `52236092574`, `53cc788` commit'inde success (on işin tümü: `cargo-deny`, testler, age testkit 128 geçti / 19 atlandı, GnuPG OpenPGP interop `failures=0`, Test Me 86, bloklayıcı Windows reproducibility, formal, audit, OSV) |
| v2.3.0 main CI | run `52211372969` success (`cargo-deny`, testler, age testkit 128 geçti / 19 PQ atlandı, GnuPG OpenPGP interop, Test Me 86 ve bloklayıcı Windows reproducibility dahil) |
| v2.1.0 tag CI | run `52111447244` success (bloklayıcı Windows reproducibility dahil) |
| v2.2.0 main CI | run `52192706401` success (`cargo-deny`, testler ve bloklayıcı Windows reproducibility dahil) |
| v2.1.1 main CI | run `52184299250` success (`cargo-deny`, testler ve bloklayıcı Windows reproducibility dahil) |
| Linux ARM64 v2.1 | run `52118810566` success (cross derleme, QEMU altında Test Me v11) |
| macOS Intel v2.1 | run `52119437025` success (`macos-15` üzerinde `x86_64-apple-darwin`, Rosetta duman testi + Test Me v11) |
| Sürüm provenance'ı (v2.1.1) | run `52189017031` success; 16 sürüm dosyası için GitHub/Sigstore SLSA provenance v1; `gh attestation verify` OK; kod imzalama değil |
| Sürüm provenance'ı (v2.2.0) | run `52196658239` success; 16 sürüm dosyası için SLSA provenance v1; `gh attestation verify` OK; kod imzalama değil |
| Sürüm provenance'ı (v2.3.0) | run `52212942501` success; 16 sürüm dosyası için SLSA sürüm dosyası provenance'ı v1; `gh attestation verify` OK; kod imzalama değil |
| Sürüm provenance'ı (v2.4.0) | run `52242109579` success; 16 sürüm dosyasının tümü GitHub/Sigstore SLSA sürüm dosyası provenance'ı v1 taşır ve `gh attestation verify`, imzalayan `attest-release.yml` ile 16/16 geçti; kod imzalama değil |
| Sürüm provenance'ı (v2.5.0) | run `52267171807` success; 16 sürüm dosyasının tümü GitHub/Sigstore SLSA sürüm dosyası provenance'ı v1 taşır ve `gh attestation verify`, imzalayan `attest-release.yml` ile 16/16 geçti; kod imzalama değil |
| Sürüm provenance'ı (v2.6.0) | run `52301144295` success (1. deneme); 16 sürüm dosyasının tümü GitHub/Sigstore SLSA sürüm dosyası provenance'ı v1 taşır ve `gh attestation verify`, imzalayan `attest-release.yml` ile 16/16 geçti; kod imzalama değil |
| v2.2.0 derlemeleri | platform `52192708944`; Linux ARM64 `52192744504`; Windows ARM64 `52193078207`; macOS arm64 + Intel `52192774805` — success |
| Installer smoke (v2.2.0) | run `52196872621` — altı iş de geçti |
| v2.3.0 derlemeleri | platform `52211411091`; Linux ARM64 `52211375568`; Windows ARM64 `52211375627`; macOS arm64 + Intel `52211496221` — success |
| Installer smoke (v2.3.0) | run `52213016460` — altı iş de geçti |
| v2.6.0 derlemeleri | platform `52281651035`; Linux ARM64 `52281655109`; Windows ARM64 `52281659184`; macOS arm64 + Intel `52298522350` — success, `v2.6.0` etiketinde. macOS, dört runner kapasitesi iptalinden sonra yeniden denendi (`52281663350`, `52283277228`, `52285843761`, `52295996356`; her biri 15 dk sonra iptal) |
| v2.4.0 derlemeleri | platform `52239654997`; Linux ARM64 `52239658121`; Windows ARM64 `52239661735`; macOS arm64 + Intel `52239665115` — success, `v2.4.0` etiketinde |
| Installer smoke (v2.6.0) | run `52301148935` — altı iş de birinci denemede geçti: `install.sh` Linux x86_64/ARM64 ve macOS arm64/Intel, `install.ps1` Windows x64/ARM64 |
| Installer smoke (v2.4.0) | run `52242113420` — üçüncü denemede altı iş de geçti: `install.sh` Linux x86_64/ARM64 ve macOS arm64/Intel, `install.ps1` Windows x64/ARM64. 1. ve 2. denemelerde macOS ARM64 işi runner bulunamadan 15 dk sonra iptal edildi |
| v2.5.0 derlemeleri | platform `52253382023`; Linux ARM64 `52253385595`; Windows ARM64 `52253389643`; macOS arm64 + Intel `52265372070` — success, `v2.5.0` etiketinde. macOS, runner kapasitesi iptallerinden sonra yeniden denendi (`52253393381`, `52257841314`, `52260252444`, `52262755502`; her biri 15 dk sonra iptal) |
| Installer smoke (v2.5.0) | run `52271630169` — ikinci denemede altı iş de geçti: `install.sh` Linux x86_64/ARM64 ve macOS arm64/Intel, `install.ps1` Windows x64/ARM64. Önceki `52267176119` koşusu her iki macOS işini runner bulunamadığı için kaybetti (1. ve 2. denemelerde 15 dk sonra iptal) |
| v2.0.1 tag CI | run `52107783436` success (bloklayıcı Windows reproducibility dahil) |
| v2.0 tag CI | run `52102736771` success (bloklayıcı Windows reproducibility dahil) |
| CLI binary | `sable` (crate paketi: `sable-cli`) |

v2.6.0 kontrollü kontrolü `52c616ed…` (8.869.376 bayt) üretti; tam hash yukarıdaki
tablodadır. Tam kapsam için v2.6.0 sürüm notlarına bakın.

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
- **`sable-cli` v2.6.0 crates.io'da yayında** (yayın workflow run `52284253655` —
  success; dry run `52282532209`). Önceki koşular: v2.5.0 `52254688873`, v2.4.0
  `52242359100`, v2.3.0 `52211940189`, v2.2.0 `52196655179`, v2.1.1 `52184790171`,
  v2.1.0 `52182405473`. `sable` binary'sini kurar. crates.io'dan doğrulandı:
  `cargo install sable-cli --version 2.6.0 --locked`, `sable 2.6.0 (Beta /
  Experimental)` kurdu (yerel kaynak derlemesi, Windows GNU; `dlltool` PATH'te
  gerekti).
- `cargo binstall sable-cli --version 2.6.0` GitHub-release metadata'sını kullanıp
  hazır v2.6.0 ZIP'ini **3,5 sn**'de kurdu (kaynaktan derleme yok) ve
  `sable 2.6.0 (Beta / Experimental)` bildirdi. v2.5.0'ın hızlı yolu 3,7 sn sürmüştü
  (sürüm yayınlanmadan önceki ilk deneme 83,8 sn kaynaktan derlemişti); v2.4.0 2,9 sn,
  v2.3.0 3,1 sn ve v2.2.0 3,5 sn sürmüştü; v2.1.0 koşusu metadata olmadığı için
  kaynaktan derleme yedeğine düşmüştü.
- Diğer klonsuz seçenekler sürüm kurucuları (`install.sh` / `install.ps1`), canlı
  Homebrew tap'i ve
  `cargo install --git https://github.com/Edipcm-hash/sable --locked --bin sable`'dır.
- `cargo install --path . --locked --offline` v2.2.0 için yerelde doğrulandı; v2.6.0
  Windows GNU sürüm binary'si Test Me v11'i (86 kontrol), kurtarma çapraz kontrolünü
  21/21 ve GnuPG OpenPGP interop'u `failures=0` (81 PASS kontrol) geçti.
- Elle tetiklenen, opt-in workflow (`.github/workflows/publish-crates.yml`)
  `CARGO_REGISTRY_TOKEN` sırrı ile paketleyip yayınlar. v2.6.0'ın dry-run'ı
  (`52282532209`) ve gerçek yayını (`52284253655`) başarılı oldu; v2.1.0, v2.1.1,
  v2.2.0, v2.3.0, v2.4.0 ve v2.5.0 aynı workflow ile crates.io e-posta doğrulamasından
  sonra yayınlandı (ilk gerçek koşu yüklemeden önce "verified email required" hatasıyla
  durdu).
- Homebrew tap'i **canlı**: https://github.com/Edipcm-hash/homebrew-sable (v2.6.0; tap
  commit'i `c784e68c`; macOS arm64/Intel + Linux x86_64/arm64). v2.6.0 için tap CI'ı
  Linux (`52301749481`) koşusunda geçti; macOS 15 Apple Silicon doğrulaması
  (`52301749472`) ilk denemede runner bulunamadığı için yeniden denendi ve yazım
  sırasında sıradaydı. v2.5.0 Linux (`52267213102`) ve macOS 15 Apple Silicon
  (`52267213053`), v2.4.0 Linux (`52242200522`) ve macOS 15 Apple Silicon
  (`52242200459`), v2.3.0 Linux (`52212988332`) ve macOS (`52212988319`), v2.2.0 Linux
  (`52196682359`) ve macOS (`52196682406`) koşularında geçmişti. Üçüncü taraf tap'leri
  için `brew trust` gerekir.
- `Edipcm.Sable` 2.6.0 winget manifestleri `packaging/winget/` altında, yerel
  `winget validate` geçiyor ve **microsoft/winget-pkgs#519774** olarak açık. Yazım
  sırasında 01–07 kontrolleri ve CLA geçmişti; 08 Installation Validation sürüyordu,
  09–10 sıradaydı. 2.5.0 manifesti **#519604**, 2.4.0 manifesti **#519512**, 2.3.0
  manifesti **#519378** ve 2.1.1 manifesti **#519258** olarak açıktır; doğrulama
  kontrollerini ve CLA'yı tamamladılar ve dış inceleme bekliyor. Yazım sırasında
  hiçbiri birleştirilmedi.
- Yedi paket de v2.6.0 için yayında: Linux x86_64/ARM64, macOS Apple Silicon/Intel,
  Windows x64 MSVC/GNU ve Windows ARM64 MSVC. v2.6.0 derlemeleri: platform
  `52281651035`; Linux ARM64 `52281655109`; Windows ARM64 `52281659184`; macOS
  arm64 + Intel `52298522350` (beşinci deneme; `52281663350`, `52283277228`,
  `52285843761`, `52295996356` macOS runner bulunamadığı için 15'er dakika sonra iptal
  edilmişti). Sürüm seti 16 dosyadır; `SHA256SUMS`'in 15 girdisinin tümü taze
  indirmeden doğrulandı ve 16 dosyanın tümü `gh attestation verify` ile
  `attest-release.yml` imzalayanına karşı geçti (koşu `52301144295`). Installer smoke
  run `52301148935` birinci denemede altı işin tümünü geçti: `install.sh` Linux
  x86_64/ARM64 ve macOS arm64/Intel, `install.ps1` Windows x64/ARM64. Yerelde derlenen
  Windows GNU paketi, tag commit'i `03e8a29…` üzerinde temiz ağaçla üretilen
  tekrarlanabilir binary `52c616ed…` (8.869.376 B) için `68bb4e03…` (3.493.011 B)
  hash'ine sahiptir; o ve birleşik sürüm dosyaları yalnız sürüm dosyası attestation'ı
  taşır. Altı CI-derlenen paket `refs/tags/v2.6.0` etiketine bağlı build-time
  provenance taşır.

## Bağımsız denetim durumu (yalnızca başvuru)

**Sable için bağımsız denetim, dış test, sertifikasyon veya denetim raporu yoktur.**
Proje Beta / Experimental olarak kalır ve böyle bir iddia taşımaz. 28 Aralık 2026'da
bağımsız inceleme için aşağıdaki başvurular gönderildi; 29 Aralık 2026 itibarıyla üçü
de yanıt aldı ve hiçbiri denetim, angajman veya tarama ile sonuçlanmadı.

| Başvuru | Gönderim | Sonuç (29 Ara 2026 itibarıyla) |
|---|---|---|
| OTF Security Lab (in-kind güvenlik denetimi) | 28 Ara 2026 | Başvuru `#24991`; OTF onay e-postası alındı; **inceleme altında**. Kabul edilmedi; angajman, kapsam veya rapor yok. |
| OSTIF (Open Source Technology Improvement Fund) intake | 28 Ara 2026 | Intake formu gönderildi ve onaylandı. OSTIF 28 Ara 2026'da yanıtladı (Helen Woeste, Cc Tom Welter): OSTIF küçük bir ekip ve **şu anda Sable'ı üstlenemiyor** — dış güvenlik fonu; yaygın benimsenmiş projeleri, kritik altyapıyı veya güvenlikle ilgili/kırıcı değişiklikleri yayınlamak üzere olan yaygın katkılı projeleri hedefliyor; Sable erken aşamada. `github.com/mechko/awesome-maintainer-funding`, `github.com/ostif-org/best-practices-guide` ve `ostif.org/get-an-audit/` kaynaklarını önerdiler ve projenin durumu değişirse tekrar yazmamızı istediler. Angajman değildir. |
| Anthropic OSS Scanner kaydı | 28 Ara 2026 | [anthropics/oss-scanner#1935](https://github.com/anthropics/oss-scanner/pull/1935) PR'ı 28 Ara 2026'da **kayıt yapılmadan kapatıldı** (Sam Barani / `sb-`): "We're not able to enroll it at this time... If you believe it fits the enrollment criteria, please comment here." Tüm teknik kontroller geçmişti (CLA, trusted reporter, kontrol listesi 8/8, `tools/validate.py`, `tools/check`/Build 9m3s); otomatik triage projenin 8 günlük olduğunu, 0 yıldız/çatal/izleyici ve 0.14 kritiklik puanını gösteriyordu; bu nedenle kayıt kriterleri karşılanmadı. Tarama yapılmadı; dolayısıyla OSS Scanner raporu veya bulgusu yok. Proje ileride kaydedilirse OSS Scanner raporları insan incelemesinden geçmemiş, AI tarafından üretilen otomatik bulgular olur; bağımsız insan denetimi veya dış test değildir. |

Bu tablodaki hiçbir şey OTF, OSTIF veya Anthropic'in onayı değildir. Bir angajman kabul
edilip tamamlanırsa denetim firması, kapsam, tarih ve kamuya açık rapor bağlantısı burada
kaydedilir; o zamana kadar doğru ifade yalnızca bağımsız denetim veya dış testin
tamamlanmadığıdır. OTF tek aktif başvuru olarak kalır; OSTIF ve OSS Scanner'a benimsenme
ve kullanıcı tabanı büyüdükçe yeniden başvurulabilir. OTF başvuru kaydı
[OTF_SECURITY_LAB_APPLICATION.en.md](OTF_SECURITY_LAB_APPLICATION.en.md) dosyasındadır.

## Neyin içinde, neyin dışında

**v2.6.0 içinde:** Sable alıcıları için hibrit kuantum sonrası şifreleme (X25519 +
ML-KEM-768), hibrit gönderen imzaları (Ed25519 + ML-DSA-65), Argon2id kimlik koruması,
parçalı AES-256-GCM, ASCII armor, **classical-only SSH Ed25519 alıcıları (`-R` /
`--ssh-key`, suite 2; ML-KEM yok)**, paralel sınırlı parça akışı, `sable rekey`,
`sable passwd`, klasik X25519, scrypt ve `ssh-ed25519` alıcıları ile sıkı ASCII armor
destekleyen yerel age v1 köprüsü, klasik OpenPGP açık anahtarlı şifreleme/çözme/doğrulama
köprüsü (rpgp 0.23.1; yalnız açık sertifikalar) ve artık `openpgp-sign` (ayrık,
clearsigned ve yalnız imzalı) ile `openpgp-encrypt --sign-key` imzalı+şifreli mesajlar,
isteğe bağlı imzalı parola tabanlı (simetrik) OpenPGP mesajları (`--symmetric`),
isteğe bağlı TPM 2.0 mühürlü parola (`tpm-seal`, Windows/Linux), anahtar
escrow/kurtarma runbook'u ve kimlik parolası için çevrimdışı N-of-K eşikli kurtarma
paylaşımları (`recovery-split` / `recovery-combine`; GF(256) üzerinde Shamir; kurtarma
servisi değil), CI'da derlenen altı platform
paketi için build-time SLSA provenance ve birleşik dosyalar için sürüm dosyası
attestation'ı, yerel güven deposu, doctor/quickstart, deterministik KAT'ler, fuzz
hedefleri, SBOM ve çoklu platform paketleri.

**v2.6.0 dışında:** bağımsız denetim/dış test; üst veri gizliliği/ileri gizlilik/
anti-replay içeren v3 biçimi; KMS/HSM/ssh-agent entegrasyonu veya donanım destekli Sable
anahtarları; yönetilen kurtarma/escrow servisi, donanım korumalı kurtarma paylaşımları,
paylaşım yenileme veya paylaşım iptali; üretim seviyesinde GUI; kod
imzalama veya notarization; güvenilir %80 performans hedefi. age köprüsü `age1pq1`,
`ssh-rsa` veya plugin desteklemez. OpenPGP güven ağı, iptal/son kullanma politikası,
clearsigned düz metin çıkarımı, çoklu imzalayan, akıllı kart/gpg-agent ve RFC 9980
kuantum sonrası OpenPGP desteklenmez; Argon2 S2K, OpenPGP
AEAD/SEIPD v2 ve karışık simetrik+alıcı mesajları da yoktur; simetrik S2K
yinelemeli-tuzlu SHA-256'dır ve bellek-sert değildir. Build-time provenance
yerelde derlenen Windows GNU paketini ve birleşik sürüm dosyalarını kapsamaz. TPM mührü
yalnız donanım varlığına dayanır
(PIN/biyometrik/PCR politikası yok) ve donanım destekli Sable anahtarları değildir. SSH
alıcıları yalnız classical-only suite 2'dir (ML-KEM yok); bkz.
[SSH_KEYS](SSH_KEYS.md), [V3_DECISION](V3_DECISION.md), [AGE_INTEROP](AGE_INTEROP.md),
[OPENPGP_INTEROP](OPENPGP_INTEROP.md), [TPM](TPM.md) ve [tehdit modeli](THREAT_MODEL.md).

## Sürüm geçmişi

| Sürüm | Takma ad | Notlar |
|---|---|---|
| v2.6.0 Beta / Experimental | Zatanna — Eşikli Kurtarma Sürümü | Kimlik parolası için çevrimdışı N-of-K eşikli kurtarma paylaşımları; GF(256) üzerinde Shamir; bağımsız Python çapraz kontrolü |
| v2.5.0 Beta / Experimental | Killer Frost — OpenPGP Simetrik Mesaj Sürümü | İsteğe bağlı imzalı parola tabanlı (simetrik) OpenPGP mesajları; GnuPG 2.4.9 birlikte çalışabilirliği |
| v2.4.0 Beta / Experimental | Jericho — OpenPGP İmzalama ve Provenance Sürümü | OpenPGP imzalama ve imzalı+şifreli mesajlar; CI-derlenen platform paketleri için build-time SLSA provenance |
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
| vB-0.1-beta–vB-0.9-beta | Mordecai … Johnny Bravo | beta treni; sürüm notlarına bakın |
| v0.1.0-alpha.1–v0.9.0-alpha.1 | Finn … Bubbles | MVP → verify/JSON |

Tüm sürüm notları: [release-notes/README](../release-notes/README.md). Tarihsel notlar
o sürümde geçerli olan etiketi korur.

## Tarihsel notlar

- Tarihsel araştırma ve doğrulama kayıtları: [docs/research](research/README.md).
- Depoda artık `lab/` dizini yoktur. Deneysel SL-128 araştırması
  [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab) deposundadır ve
  Sable'a bağlı değildir.
- v1.8 ölçümleri ve bellek/soğuk önbellek kontrolleri için [BENCHMARK](BENCHMARK.md),
  işlevsel smoke kapsamı için [TEST_ME](TEST_ME.md) belgelerine bakın.
