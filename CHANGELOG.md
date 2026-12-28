# Değişiklik Günlüğü

> **Türkçe** | [English](CHANGELOG.en.md)

## [v2.3.0] Beta / Experimental (Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü) — özellik — 2026-12-28

- **`sable passwd`:** kimliğin parolasını aynı anahtarlar ve açık parmak izleri
  korunarak yerinde değiştirir; yeni salt/Argon2id parametreleriyle yeniden mühürler,
  özel geçici dosyayla atomik yazar, yanlış eski parolada dosyayı değiştirmez;
  entegrasyon testleri eklendi. Mevcut `encrypt`/`decrypt` araçlarıyla escrow/kurtarma
  runbook'u eklendi; parola kurtarma veya KMS/HSM yok.
- **age v1 köprüsü genişletildi:** yerel **scrypt parola** (`--passphrase`,
  `--passphrase-file`, `--work-factor` varsayılan 18 / kabul 10–22) ve **OpenSSH
  `ssh-ed25519`** (`--ssh-key`) alıcıları, karışık alıcılı dosyalar için tekrarlanabilir
  `--age-identity` (parolasız OpenSSH Ed25519 gizli anahtarları dahil) ve **sıkı ASCII
  armor** (`age-encrypt --armor`; `age-decrypt` armorlu girdiyi otomatik algılar). Başlık
  ayrıştırıcısı artık genel ve sıkı: büyük/küçük harf duyarlı stanza türleri, kanonik
  padsiz Base64 argümanları, tam 64 sütunluk gövde satırları, çok satırlı gövdeler,
  scrypt yalnız tek stanza olmalı, work factor >22 reddedilir, düşük mertebeli X25519
  iptal eder. age 1.4.0 ile iki yönde 0/1/65535/65536/65537/131077 bayt ve karışık
  alıcılar ve armorlu dosyalarla doğrulandı; C2SP/CCTV age testkit desteklenen
  kapsamı **128 geçti, 0 başarısız** (19 hibrit PQ vektörü atlandı); isteğe bağlı
  `scripts/check_age_testkit.py`. Hâlâ `age1pq1`, `ssh-rsa`, plugin veya RFC 9980
  kuantum sonrası OpenPGP yok. Yeni bağımlılık: `scrypt` 0.12.0.
- **Yerel OpenPGP köprüsü (klasik açık anahtarlı şifreleme):** rpgp (`pgp` 0.23.1)
  kullanan `sable openpgp-encrypt` ve `sable openpgp-decrypt`: AES-256 ile SEIPD v1,
  anahtar bayraklarıyla seçilen bir veya daha fazla sertifika, ikili veya `--armor`
  çıktı, akış, parola korumalı OpenPGP gizli anahtarları, tekrarlanabilir
  `--recipient`/`--key`, ZIP/ZLIB/BZIP2 açma ve gömülü imza doğrulanmadıysa açık uyarı.
  Yerelde GnuPG 2.4.9 ile iki yönde doğrulandı (sınır boyutları, RSA-2048
  ve Ed25519+cv25519 anahtarları, çoklu alıcı/anahtar, sıkıştırma, armor,
  imzalı+şifreli, kurcalama/yanlış anahtar reddi); isteğe bağlı
  `scripts/check_openpgp_interop.py` CI'da koşar. OpenPGP imzalama, yalnız
  simetrik mesajlar, akıllı kart/gpg-agent, RFC 9980 PQC ve güven motoru yoktur.
  İlan edilen MSRV **Rust 1.91**'e yükseltildi (zaten gereken bağımlılıklarla uyumlu);
  `cargo deny` izin listesine yeni bağımlılık ağacı için izin verici `Zlib` ve
  `bzip2-1.0.6` eklendi.
- **TPM 2.0 mühürlü parola (isteğe bağlı, Windows/Linux):** `sable tpm-seal`, bir
  kimlik parolasını `hardwareseal` 0.1.1 ile yerel TPM'e mühürler ve
  `--passphrase-file` kabul edilen her yerde kullanılabilen sürümlü, özel bir metin
  dosyası yazar (yalnız donanım varlığı; PIN/biyometrik/PCR politikası yok; en fazla
  64 baytlık parola; etiket alıcı kimliğinden türetilir; sıkı biçim ayrıştırma ve
  başarısız olursa açmayan unseal). Windows TPM 2.0 makinesinde yerelde doğrulandı:
  `scripts/check_tpm.py` 12/12 (mühürle/çöz, kurcalama, yanlış kimlik, `passwd`
  rotasyonu, yeniden mühürleme); bloklayan CI'da değil (barındırılan runner'larda
  genellikle TPM yok). Donanım destekli Sable anahtarları değil; KMS/HSM/ssh-agent yok.
  `hardwareseal` eski bir RustCrypto nesli getirir (belgelenmiş `cargo deny` yinelenen
  sürüm istisnaları); ilan edilen MSRV bu nedenle **Rust 1.91**'dir.
- **OpenPGP gömülü imza doğrulaması:** `sable openpgp-decrypt --verify-key <CERT>`
  (tekrarlanabilir) artık gömülü imzanın verilen sertifikalardan en az birinin birincil
  anahtarı veya imzalama alt anahtarıyla doğrulanmasını zorunlu kılar; imzasız veya
  yanlış anahtarlı mesajlar çıktısız başarısız olur, seçenek verilmezse önceki
  uyararak-çözme davranışı korunur. GnuPG 2.4.9 imzalı+şifreli mesajlarla doğrulandı
  (doğru, yanlış ve imzasız). OpenPGP imzalama, güven ağı/iptal politikası ve RFC 9980
  PQ hâlâ desteklenmez.
- **OpenPGP bağımsız doğrulama:** yeni `sable openpgp-verify`, yalnız imzalı OpenPGP
  mesajlarını (ikili veya armorlu; `-o` gömülü düz metni yazar), clearsigned mesajları
  (yalnız doğrulama) ve ayrık imzaları (`--signature <SIG>`, girdi veri dosyasıdır)
  açık `--key` sertifikalarına karşı doğrular; birincil anahtarlar ve imzalama alt
  anahtarları denenir. Yanlış sertifikalar, kurcalanmış veri, şifreli girdiler ve
  clearsigned `--output` reddedilir. GnuPG 2.4.9 ayrık/yalnız-imzalı/clearsigned
  mesajlarla doğrulandı. İmzalama, güven ağı veya RFC 9980 PQ yoktur.

Bu proje [Semantic Versioning](https://semver.org/) yaklaşımını izlemeyi hedefler;
1.0.0 öncesi biçim ve API'lerde geriye uyumluluk garantisi verilmez.

## [v2.2.0] Beta / Experimental (Nightwing — Paralel Akış ve age Köprüsü Sürümü) — özellik — 2026-12-28

- **Paralel sınırlı parça akışı** (`rayon`): aynı 64 KiB tel biçimi, nonce/AAD sırası;
  en fazla 8 worker, parti başına worker başına bir parça; `SABLE_THREADS` ve
  `SABLE_BATCH_CHUNKS` ayar kolları; parti hâlinde çıktı yazımı. Testler/known-answer
  geçti; 32 MiB Job Object bellek testi geçti (tepe 7.4 / 24.2 MiB).
- **`sable rekey`:** konteyneri çözüp doğrular ve yeni Sable veya SSH alıcıları için taze
  CEK/dosya kimliği/nonce önekiyle yeniden şifreler. İmzalı v2 girdi `--sign` ister
  (veya açık `--allow-unsigned`); `--from`/`--trusted` eski göndereni sabitler;
  `--sign-passphrase-file`, `--armor`, `--force` desteklenir; geçici düz metin hem
  başarıda hem hatada silinir. Entegrasyon testleri eklendi.
- **Sürüm provenance'ı:** `.github/workflows/attest-release.yml` sürüm dosyaları için
  GitHub/Sigstore SLSA v1 build-provenance attestation'ı üretir; run `52189017031`
  v2.1.1'in 16 varlığını onayladı ve `gh attestation verify` geçti. Bu kod imzalama,
  notarization veya binary'lerin build-time attestation'ı değildir (bkz.
  docs/PROVENANCE.md).
- **Yerel age v1 klasik X25519 köprüsü:** `sable age-encrypt` ve `sable age-decrypt`,
  `age1…` / `AGE-SECRET-KEY-1…` alıcıları için sıradan age v1 dosyalarını okuyup yazar
  (X25519 + ChaCha20-Poly1305 STREAM). age 1.4.0 ile iki yönde 0/1/65535/65536/65537/
  131077 bayt ve çoklu alıcı için karşılaştırıldı. `age1pq1` PQ alıcıları, scrypt, SSH
  alıcıları, plugin'ler, armor ve OpenPGP açıkça desteklenmez; age dosyalarında Sable
  gönderen imzası yoktur. Bkz. docs/AGE_INTEROP.md.

## [v2.1.1] Beta / Experimental (Bumblebee — Windows ARM64 ve bağımlılık tazeleme) — yama — 2026-12-28

- `field-offset 0.3.7` crates.io'da yanked oldu; kilit artık `field-offset 0.3.8`
  (`windows-acl` üzerinden). CI'daki `cargo-deny` yeniden geçiyor. Güvenlik duyurusu
  yok; bu bir yanked-sürüm bağımlılık tazelemesidir.
- Windows ARM64 (`aarch64-pc-windows-msvc`) native ZIP'i eklendi; `windows-11-arm`
  üzerinde derlendi (run `52183280964`, Test Me v11). `install.ps1` x64/ARM64 otomatik
  seçer; installer CI'sı Windows x64 ve ARM64'ü kapsar.
- `[package.metadata.binstall]` altı hedef için eklendi; `cargo binstall sable-cli`
  derlemek yerine release ZIP'ini kullanabilir.
- Homebrew tap'in macOS 15 Apple Silicon kurulumu geçti (run `52183004600`);
  `install.sh` smoke Linux x86_64/ARM64 ve macOS Apple Silicon/Intel'i kapsar.
- Cargo `2.1.1`; Test Me v11 `2.1.1` bekler; kontrollü binary `9e36cce3…` (1.922.560 B);
  SBOM 142/143. Tel veya CLI seçeneği değişmedi.

## [v2.1.0] Beta / Experimental (Bumblebee — SSH Klasik Alıcı Sürümü) — özellik — 2026-12-27

- SSH Ed25519 alıcıları eklendi: `encrypt -R/--ssh-recipient <ssh-ed25519.pub>` ve
  `decrypt --ssh-key <OpenSSH gizli anahtarı>` (şifreli anahtarlar parolayla).
- Yeni suite 2 (`X25519-SSH`) **classical-only: X25519, ML-KEM yok, ileri gizlilik yok**;
  CLI, README, FORMAT §3.2 ve SSH_KEYS belgeleri bunu açıkça yazar. Gönderen `--sign`
  hibrit Ed25519 + ML-DSA-65 kalır. Sable ve SSH alıcıları tek konteynerde
  karıştırılamaz; RSA/ECDSA/sertifika anahtarları reddedilir.
- `ssh-key 0.7.1` (`ed25519` + `encryption`) eklendi; SBOM 142 bileşen / 143 düğüm.
- Aynı v2.1.0 sürümüne cross derlenmiş Linux ARM64 (`aarch64-unknown-linux-gnu`) ZIP'i
  eklendi; Test Me v11 QEMU altında koşar, `install.sh` aarch64'te onu seçer.
- `macos-15` üzerinde cross derlenip Rosetta altında duman/Test Me testinden geçen macOS
  Intel (`x86_64-apple-darwin`) ZIP'i eklendi; `install.sh` `Darwin:x86_64` seçer.
- v2.1.0 fuzz kampanyası: 120 sn/hedef × 7 hedef Ubuntu + Windows (run `52119427857`) ve
  macOS-15'te (run `52123744570`) geçti; macos-latest kuyruğu iptal edildi.
- **`sable-cli` 2.1.0 crates.io'ya yayınlandı** (run `52182405473`, e-posta
  doğrulamasından sonra); crates.io'dan `cargo install sable-cli --version 2.1.0`
  kurulumu `sable 2.1.0 (Beta / Experimental)` verdi. `cargo install sable` başka bir
  crate'tir; `cargo binstall sable-cli` ayrıca denenmedi.
- `scripts/bench_v21.py` ve BENCHMARK §1b eklendi: hibrit vs SSH klasik, imzasız vs
  imzalı, 64/128 MiB medyanları (tek makine; age karşılaştırması veya primitif benchmark değil).
- BENCHMARK §1c: taze v2.1.0 vs age 1.4.0 ölçümü (64/128/1024 MiB, 3 koşu medyanı);
  Sable şifrelemede age'in %73–79'u, çözmede %61–77'si; %80 hedefi hâlâ karşılanmıyor.
- Cargo `2.1.0`; Test Me v11 `2.1.0` bekler; kontrollü binary `f505ad50…`
  (1.922.560 B); 71 Windows / 73 Unix Rust testi (2 SSH birim testi eklenir).

## [v2.0.1] Beta / Experimental (Terra — ASCII Armor düzeltmesi) — yama — 2026-12-27

- Süreç TEMP dizini kullanılamayan/yazılamayan sistemlerde ASCII armor okuyucuları için
  düzeltme: çözülen geçici konteyner armor girdisinin dizininde oluşturulur (bu
  başarısız olursa sistem temp dizinine düşer).
- Cargo sürümü `2.0.1`; Test Me v11 `2.0.1` bekler; kontrollü binary `15a6646d…`
  (1.636.864 B). v2.0.0'a göre tel, CLI seçeneği veya JSON alanı değişmedi.

## [v2.0.0] Beta / Experimental (Terra — Dağıtım ve ASCII Armor Sürümü) — dağıtım — 2026-12-27

- Odak ve dağıtım sürümü. Güncel belgeler ve binary'de **Format-Frozen, Unaudited**
  etiketi **Beta / Experimental** lehine kaldırıldı; v2.x'te biçimler değişebilir. Bu
  sürümde tel v1/v2 konteynerleri ve mevcut JSON alan kümeleri değişmez. Cargo paketi
  `sable-cli` (binary `sable`) sürüm `2.0.0`; Test Me v11 `2.0.0` bekler; kontrollü
  binary `55af2ed3…` (1.636.352 B). v1.0–v1.9 sürüm notları tarihsel Format-Frozen
  etiketini korur.
- ASCII armor eklendi: `encrypt --armor` PEM benzeri Base64 blok yazar
  (`-----BEGIN SABLE MESSAGE-----` … `-----END SABLE MESSAGE-----`); `decrypt`,
  `verify` ve `inspect` armor'u otomatik algılar. İki armor birim testi; 69 Windows /
  71 Unix Rust testi.
- README, Sable'ın ne olduğu, hangi sorunu çözdüğü ve 30 saniyelik kurulum/hızlı
  başlangıç etrafında yeniden yazıldı; test/ACVP/sürüm geçmişi `docs/STATUS(.en).md`
  altına taşındı. `WHY_SABLE`, `STORY`, `INSTALL`, `SSH_KEYS` ve 15 saniyelik demo
  GIF/cast eklendi; tüm katkıda bulunan takma adları README ana sayfasında görünür.
- `publish = false` kaldırıldı; paket `sable-cli` olarak adlandırıldı (crates.io
  `sable` ilgisiz bir oyun motoru; `[[bin]] name = "sable"` değişmedi). crates.io
  yayını hazırlandı ancak tamamlanmadı — registry token'ı yok. `install.sh` ve
  `install.ps1` eklendi; Homebrew/winget şablonları henüz yayınlanmadı.
- Sable Lab/SL-128 bu depoda değildir ve README/test görsellerinde artık gösterilmez;
  yalnız standart primitifler kullanılır (X25519, ML-KEM-768, AES-256-GCM, Argon2id,
  Ed25519, ML-DSA-65).
- Doğrudan SSH alıcı desteği (`-R ~/.ssh/id_ed25519.pub`) uygulanmadı: Ed25519 yalnız
  klasik X25519 verebilir, ML-KEM gizli yarısı veremez. Dürüst tasarım seçenekleri
  `docs/SSH_KEYS(.en).md` içindedir.
- SBOM: kök `sable-cli@2.0.0`, 131 bileşen / 132 düğüm. Fuzz kampanyası
  `52090590125` v1.8 bağımlılıklarında koştu; bu sürüm için yeni fuzz koşusu yok.

## [v1.9.0] Format-Frozen, Unaudited (Speedy — Doğrulama ve Prototip Sürümü) — doğrulama — 2026-12-27

- v1.8 sonrası doğrulama/prototip sürümü: tel, kimlik, CLI veya JSON değişikliği yok;
  Cargo `1.9.0`; Test Me v10 `1.9.0` bekler; kontrollü binary `f648236a…`
  (1.605.632 B). CI run `52096025710` artık bloklayıcı Windows reproducibility işiyle
  yeşil; çoklu platform varlıkları sürümle yayınlanır.

- `scripts/bench_memory.py` eklendi: Windows Job Object (32 MiB) ve Linux
  RLIMIT_AS (96 MiB) sınırlı bellek koşuları 256/512 MiB dosyada geçti; tepe
  çalışma kümeleri 6,8/24,7 MiB (Windows), 3,6/22,2 MiB (Linux). 8 MiB sınırı
  çözmeyi beklenen 19 MiB Argon2id tahsisinde durdurdu. Linux en iyi çaba soğuk
  önbellek (`posix_fadvise DONTNEED`) 256,4/197,2 MiB/s ölçüldü; Windows soğuk
  önbellek koşulmadı.
- `scripts/bench_pqfe.py` eklendi; pqfe 1.7.1 parola konteyneri (Argon2id)
  64/128/1024 MiB'ta 318,2/446,5/772,0 MiB/s şifreleme, 305,5/443,6/745,2 MiB/s
  çözme; tek 10 GiB koşu 1.085,7/1.108,7 MiB/s. Bu genel anahtarlı alıcı zarfı
  değil, parola yoludur.
- Tkinter GUI prototipi eklendi (`scripts/sable_gui.py`,
  `docs/GUI_PROTOTYPE(.en).md`): anahtar üret, şifrele, çöz, doğrula; parola özel
  geçici dosyayla (POSIX 0600 / Windows kullanıcı ACL'si); denetlenmedi ve
  paketlenmiyor. Ekran dışı anahtar→şifrele→çöz duman testi geçti.
- 180 sn/hedef × 7 hedef × 3 OS fuzz kampanyası geçiş yapılmış bağımlılıklarla
  yeniden koşuldu; `52090590125` Ubuntu, Windows ve macOS'ta geçti.
- Hosted Windows reproducibility farkının kök nedeni: 24 farklı bayt (PE
  TimeDateStamp, üç tekrarlanan zaman damgası, RSDS PDB GUID) varsayılan MSVC-host
  toolchain'in windows-gnu hedeflemesinden geliyordu. GNU-host Rust 1.100.0 sabitlemek
  iki hosted derlemeyi bayt-özdeş yaptı (`6d62866a…`, run `52094140380`); iş artık
  bloklayıcı. Hosted ve yerel hash'lerin eşitliği iddia edilmez.

## [v1.8.0] Format-Frozen, Unaudited (Kid Flash — Bağımlılık Geçişi) — bağımlılıklar — 2026-12-27

- v1.7 sonrası bağımlılık geçişi sürümü: tel, kimlik, CLI veya JSON değişikliği yok;
  v3 ertelenmiş kalır. Cargo sürümü `1.8.0`; Test Me v9 `1.8.0` bekler; kontrollü
  binary hash'i `d6fe3df8…` (1.605.632 B). Çoklu platform varlıkları sürümle yayınlanır.
- Kripto/RNG bağımlılıkları güncellendi: `rand 0.10.5`, `aes 0.9.4`, `aes-gcm 0.11.1`,
  `argon2 0.6.0`, `ghash 0.6.0`, `polyval 0.7.3`; `Rng`/`TryRng` + `TryCryptoRng`,
  `UnwrapErr` üzerinden `SysRng`, `AeadInOut`/`InOutBuf` ve `From`/`TryFrom`
  nonce/tag dönüşümlerine geçildi.
- Deterministik KAT'ler değişmedi; 66 Rust testi + doküman testi + 115 ACVP + 7 SMT
  geçer; clippy `-D warnings` ve `cargo deny check` atlama uyarısı olmadan geçer.
- SBOM 140 bileşen / 141 düğüm'den **130 bileşen / 131 düğüm**'e küçüldü; eski çift
  sürüm muafiyetleri `deny.toml` ve `fuzz/deny.toml`'dan çıkarıldı.
- Benchmark yenilendi (v1.8, 64/128/1024 MiB ×3 medyan): Sable şifreleme
  908,1/978,0/991,3 MiB/s, çözme 752,3/867,1/1017,0 MiB/s; age şifrelemenin
  %77,7/%77,4/%74,9'u, çözmenin %62,9/%66,0/%74,5'i. Tek koşu 10 GiB
  önbellekli/seyrek: 1.390,4/1.556,3 MiB/s. 1 GiB için %80 hedefi karşılanmadı.
- Bu bağımlılık güncellemesi için yeni fuzz kampanyası koşulmadı; v1.7'deki
  180 sn/hedef × 7 hedef × 3 OS koşusu bundan öncedir.

## [v1.7.0] Format-Frozen, Unaudited (Aqualad — Bakım Sürümü) — bakım — 2026-12-27

- v1.6 sonrası bakım sürümü: tel, kimlik, CLI veya JSON değişikliği yok; v3 ertelenmiş
  kalır. Cargo sürümü `1.7.0`; Test Me v8 `1.7.0` bekler; kontrollü binary hash’i
  `98aaab70…` (1.550.336 B). Çoklu platform varlıkları sürümle birlikte yayınlanır.
- CI: `osv-scan`, geliştirme bağımlılığı `dudect-bencher -> clap 2 -> atty/ansi_term`
  zinciri için gerekçeli ve süreli istisnalarla geçiyor (`osv-scanner.toml`).
- CI: Windows GNU reproducibility işi artık runner'ın LLVM `llvm-dlltool` aracını
  kullanıyor; hem bu hem MSYS2 GNU dlltool hosted runner'da farklı hash üretti, bu
  yüzden iş non-blocking/tanılama olarak kaldı. Yerel kontrollü derleme bayt-özdeş.
- `.github/workflows/platform-build.yml` Linux x86_64, macOS native ve Windows MSVC
  paketlerini üretiyor; v1.7 üç platform paketini Windows GNU arşiviyle birlikte
  yayınlıyor.
- Fuzz: `fuzz/deny.toml` düzeltildi (cargo-deny geçiyor); 180 sn/hedef × 7 hedef ×
  3 OS run `52032046784` başarılı.
- Benchmark: age 1.4.0, fcrypt 0.3.8 ve pqcrypt 0.2.0 (64/128/1024 MiB) ile uçtan
  uca karşılaştırma; Sable age'in ~%39–47'si, %80 hedefi karşılanmadı. Tek
  koşu 10 GiB dört araç ölçeği. Bkz. `docs/BENCHMARK`.
- `CONTRIBUTING.md` / `.tr.md`, issue ve PR şablonları eklendi.
- Yerel bağlantılar, Cargo/SBOM/Test Me sürümleri, Test Me sayı ifadeleri, destek
  tablosu yineleneleri, eski durum ifadeleri ve README hash iddiaları için
  `scripts/check_docs.py` eklendi (CI'da çalışır).
- `docs/KEY_MANAGEMENT.md` / `.en.md` eklendi: anahtar dosyaları, parmak izleri, yerel
  güven deposu, rotasyon, iptal, kurtarma ve sağlanmayanlar (KMS/HSM/TPM/PKI).
- `docs/RELEASE_PROCESS.md` / `.en.md` v1.1'den v1.7'ye getirildi: güncel doğrulama
  adımları, v1.7 varlıkları (imza paketi yok), çoklu platform paketleri, LLVM dlltool
  reproducibility işi.
- Kök Cargo workspace, fuzz workspace ve GitHub Actions için aylık Dependabot
  yapılandırması eklendi; `Cargo.toml` içine depo URL'si eklendi.
- Güven deposu doğrulama, dışa aktarma ve birleştirme/değiştirme içe aktarma için
  `scripts/trust_store.py` eklendi (CI self-test); anahtar yönetimi rehberine işlendi.
- Dependabot GitHub Actions güncellemesi birleştirildi (checkout v7.0.1,
  upload-artifact v7.0.2, osv-scanner v2.8.1). Büyük Cargo güncellemeleri ayrı
  geçişe bırakıldı; gruplu rand 0.10/aes 0.9 PR'ı derlenemedi ve notla kapatıldı.
- CI aynı ref'te eski koşuları iptal eder; fuzz koşuları çalışan kampanyayı iptal
  etmeden sıraya girer. Formal README v1.7 geçerliliğini belirtir.
- `scripts/interop_age.py` eklendi: Sable ile age 1.4 arasında özel geçici düz metin
  üzerinden tek dosya dönüşümü (yerel biçim uyumluluğu değil; OpenPGP/RFC 9980 kapsam
  dışı). INTEROP ve ROADMAP_NEXT belgelerine işlendi.
- CI tüm Python yardımcılarını derler ve interop yardımcısının help yolunu denetler.
- Sable vs age 1.4 CLI karşılaştırmasını tek kullanımlık anahtarlar, rastgele dosyalar
  ve tur doğrulamasıyla yeniden çalıştırmak için `scripts/bench_age.py` eklendi;
  BENCHMARK belgesine işlendi.
- `GetProcessMemoryInfo` ile işletim sistemi bildirimli tepe çalışma kümesi belgelendi:
  1 ve 10 GiB'ta Sable şifreleme 7,1 MiB, çözme 24,8 MiB; age 8,7 MiB. Bellek limiti
  veya soğuk önbellek testi yok.
- Dört CLI aracının tamamı için tek koşu 10 GiB ölçümü tamamlandı (aynı seyrek dosya;
  Sable 663/684 MiB/s, age 1.286/1.382, fcrypt 1.437/1.100, pqcrypt 1.344/1.303).
- Hosted Windows reproducibility işi için hem MSYS2 GNU dlltool hem runner LLVM
  llvm-dlltool denendi; ikisi de farklı hash üretti. İş non-blocking kaldı.
- Ek benchmark satırı için jfcrypt 1.0.0 denendi; mevcut kaynağı Unix fd API'leri
  kullandığından Windows'ta derlenmedi; pqfe gibi ölçülmemiş kaldı.
- GitHub özel güvenlik açığı bildirimi etkinleştirildi ve SECURITY.md/.en.md içinden
  bağlantı verildi.
- Doğrulama, güven deposu, interop, benchmark, SBOM ve sürüm yardımcı betiklerinin
  dizini eklendi: `scripts/README.md` / `.tr.md`.
- `SUPPORT.md` / `.tr.md` ve issue şablonu iletişim bağlantıları eklendi (özel güvenlik
  bildirimi, Test Me, destek kapsamı).
- Katkı rehberleri SUPPORT ve betik dizinine bağlandı.
- v1.2 Buttercup adı notlar, dizin, README ve GitHub sürümünde geri getirildi.
- v1.7 sürüm notları, görseller, Test Me v8 ve çoklu platform sürüm varlıkları eklendi;
  sürüm ifadeleri ve `Cargo.toml` açıklaması `Format-Frozen, Unaudited` olarak güncellendi.

## [v1.6.0] Format-Frozen, Unaudited (Beast Boy — Karar Sürümü) — karar ve kapanış — 2026-12-27

**Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.6 Format-Frozen, Unaudited (Beast Boy — Karar Sürümü)`; git etiketi `v1.6.0`;
Cargo sürümü `1.6.0`. Ayrıntılı notlar: [release-notes/RELEASE_NOTES_v1.6.md](release-notes/RELEASE_NOTES_v1.6.md).

- **v3 kararı kaydedildi** — [docs/V3_DECISION.md](docs/V3_DECISION.md) / [English](docs/V3_DECISION.en.md):
  bu ufukta v3 biçimi yok (metadata gizliliği, key commitment, çok faktörlü alıcı, geri
  oynatma/tazelik, algoritma çevikliği, age/OpenPGP köprüsü); v1/v2 dondurulmuş kalır.
  Yalnızca bağımsız değerlendirme, somut dış talep, zorunlu entegrasyon, yeni standart veya
  kabul edilemez v1/v2 bulgusunda yeniden açılır. Sonraki ufuk: bakım modu.
- **Görseller v1.6 için yenilendi**: `test-summary-v1.6.{en,tr}.png` (67 Windows / 69 Unix,
  Test Me 86, ACVP 115, Lab 19/19, SBOM 140/141, 7 SMT, 7 fuzz hedefi, 1.550.336 B),
  `fuzz-targets-v1.6.{en,tr}.png` (7 hedef) ve `sable-container-v2.{en,tr}.{svg,png}`
  (v1.6 / Beast Boy / 27 Aralık 2026). README v1.6 görsellerine bağlandı.
- **Credits:** [CREDITS.md](CREDITS.md) / [English](CREDITS.en.md): Takım Lideri Edipcm
  (Edipcm-hash); 20 İngilizce ad açıkça kurgusal “sürüm adı ilhamı” olarak etiketlendi,
  proje geliştiricisi değildir.
- Test Me v7: 86 kontrol (yalnız sürüm beklentisi); testler değişmedi (67 Windows / 69 Unix).
  SBOM kök `sable@1.6.0`, 140/141. Tekrarlanabilir binary (bu ortam):
  `01d2f1709fd86a25640de791e8fd0b812d29397d05ae484877b45ef0a09142c3` — 1.550.336 B.
- Paket arşivine `CREDITS.md` ve `CREDITS.en.md` de eklendi.

## [v1.5.0] Format-Frozen, Unaudited (Cyborg) — birlikte çalışabilirlik ve karar hazırlığı — 2026-12-27

**Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.5 Format-Frozen, Unaudited (Cyborg)`; git etiketi `v1.5.0`; Cargo sürümü `1.5.0`.
Ayrıntılı notlar: [release-notes/RELEASE_NOTES_v1.5.md](release-notes/RELEASE_NOTES_v1.5.md).

- Yeni [docs/INTEROP.md](docs/INTEROP.md) / [English](docs/INTEROP.en.md): RFC 9980 ve age 1.4
  eşlemesi; v1.5'te **doğrudan age/OpenPGP uyumluluğu yok**; tam köprü ertelendi; SAFE
  taslağı izlenir, uygulanmaz.
- Yeni [docs/BENCHMARK.md](docs/BENCHMARK.md) / [English](docs/BENCHMARK.en.md): bellek içi
  `transform_bench` göstergesi (4 MiB: 876,9/873,2 MiB/s; 32 MiB: 895,0/886,4 MiB/s);
  uçtan uca değil, rakip karşılaştırması değil.
- Yeni CLI özelliği veya tel değişikliği yok; `doctor`, `quickstart`, `trust`, `--trusted`
  v1.3/v1.4'ten devam eder. KMS/HSM, donanım anahtarı, GUI, paralel akış ve tam benchmark
  karşılaştırması v1.6 karar girdilerine/ertelenen işlere aittir.
- Test Me v6: **86 kontrol** (yalnız sürüm beklentisi). Testler: **67 Windows / 69 Unix**.
  SBOM kök `sable@1.5.0`, 140 bileşen / 141 düğüm. Tekrarlanabilir binary (bu ortam):
  `0cb459808d36900bd4ee7b1531b71e0bbf1f13cfa29de50d705c38c7900171e0` — **1.550.336 B**.

## [v1.4.0] Format-Frozen, Unaudited (Starfire) — güven ve birlikte çalışabilirlik hazırlığı — 2026-12-27

**Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.4 Format-Frozen, Unaudited (Starfire)`; git etiketi `v1.4.0`; Cargo sürümü `1.4.0`.
Ayrıntılı notlar: [release-notes/RELEASE_NOTES_v1.4.md](release-notes/RELEASE_NOTES_v1.4.md).

### CLI

- Yeni yerel imzalayan güven deposu: `sable trust add <sigpub> [--label ETIKET]`,
  `sable trust list [--json]`, `sable trust check <sigpub> [--json]`,
  `sable trust remove <parmak-izi>`.
- Depo yolu: `SABLE_TRUST_STORE` ile geçersiz kılınabilir; aksi hâlde Windows'ta
  `%APPDATA%\sable\trusted_signers.tsv`, Unix'te `$XDG_CONFIG_HOME/sable/trusted_signers.tsv`
  veya `~/.config/sable/trusted_signers.tsv`. Sekmeyle ayrılmış parmak izi/etiket satırları;
  bozuk satırlar fail-closed; Unix'te 0600, Windows'ta sahip-only ACL best-effort.
- `verify` ve `decrypt` için yeni `--trusted`: imza doğrulanır ve imzalayan parmak izi yerel
  güven deposunda olmalıdır. Çözmede kontrol çıktı yayımlanmadan önce yapılır. `--from`
  açık anahtar pinleme olarak kalır; ikisi birlikte kullanılabilir. `signer_pinned`,
  `--from` veya `--trusted` kullanıldığında `true` olur (diğer JSON alanları değişmez).
- v1.3'teki `doctor` ve `quickstart` korunur.

### Testler

- Test Me v5: **86 kontrol** (önce 70); trust add/list/check/remove, bilinmeyen imzalayan reddi,
  trusted verify/decrypt ve roundtrip.
- Yeni `tests/trust.rs`: 2 test (trust yaşam döngüsü + `--trusted` akışları; bozuk depo
  fail-closed). Toplam: **67 Windows / 69 Unix**.
- SBOM kök `sable@1.4.0`, **140 bileşen / 141 düğüm**; tekrarlanabilir binary (bu ortam):
  `9c32cb06ca2fdf3907e9562394b9022a0304f60f11726d5e40f89938de58a8c6` — **1.550.336 B**.

## [v1.3.0] Format-Frozen, Unaudited (Raven) — teslim — 2026-12-27

**Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.3 Format-Frozen, Unaudited (Raven)`; git etiketi `v1.3.0`; Cargo sürümü `1.3.0`.
Ayrıntılı notlar: [release-notes/RELEASE_NOTES_v1.3.md](release-notes/RELEASE_NOTES_v1.3.md).

### CLI

- Yeni `sable doctor [--json] [--passphrase-file DOSYA]`: sürüm/durum, platform, yazılabilir
  geçici dizin ve verilmişse parola dosyasının izin/DACL durumunu içerik yazdırmadan denetler.
  Başarısızlıkta sıfır dışı çıkış kodu ve `--json` modunda makine okunur rapor üretir.
- Yeni `sable quickstart`: geçici bir klasörde tek kullanımlık imzalı uçtan uca tur
  (keygen → encrypt+sign → verify → `--require-signature` ile decrypt → bayt karşılaştırma)
  çalıştırır; klasör sonunda silinir. Yalnızca demo verisi.
- `sable --version` ve yardım metni sürümü Cargo paket sürümünden türetir; görünen biçim
  `sable 1.3.0 (Format-Frozen, Unaudited)` değişmedi.

### Testler ve belgeler

- Test Me v4: **70 kontrol** (önce 55); doctor JSON/insan/parola dosyası/sürüm/durum,
  quickstart tam akışı ve yardımda komut görünürlüğü eklendi.
- Yeni `tests/delivery.rs`: 3 test (sağlıklı doctor JSON, Unix'te eksik/yanlış izinli parola
  dosyası, quickstart tam imzalı akış). Toplam: **65 Windows / 67 Unix**.
- Yeni [ROADMAP_NEXT.md](docs/ROADMAP_NEXT.md) / [English](docs/ROADMAP_NEXT.en.md)
  (bağımsız test dışı büyüme ve rekabet yol haritası); 7 fuzz seed README bağlantısı
  düzeltildi; göreli bağlantı taraması 0 eksik.
- SBOM kök `sable@1.3.0`, **140 bileşen / 141 düğüm**. Tekrarlanabilir binary (bu ortam):
  `fa4ba87bdd623b9d0067b4f7e7ee7cd31450fdca131e424b512c2438397c6ee7` — **1.497.600 B**.

## [v1.2.0] Format-Frozen, Unaudited (Buttercup — Güvenlik Güncellemesi) — güvenlik sertleştirmesi — 2026-12-22

**Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.2 Format-Frozen, Unaudited`; git etiketi `v1.2.0`; Cargo sürümü `1.2.0`. Ayrıntılı
notlar: [release-notes/RELEASE_NOTES_v1.2.md](release-notes/RELEASE_NOTES_v1.2.md).

### CLI

- `--passphrase-file` `keygen`, `decrypt` ve `encrypt --sign` komutlarında kabul
  edilir; sondaki satır sonları ve UTF-8 BOM kırpılır. Unix'te dosya izinleri
  denetlenir ve grup/diğer erişimi reddedilir; Windows'ta DACL denetimi
  Everyone/Authenticated Users/Users/Guests erişimini reddeder. `.sdrk` yazımı ve
  encrypt/decrypt geçici dosyaları Windows'ta owner+SYSTEM'e kısıtlanır (en iyi çaba;
  hatalarda uyarı). `windows-acl 0.3.0` bağımlılığı eklendi.
- `--sign`'sız `encrypt` stderr'e "imzasız konteyner" uyarısı yazar.
- `decrypt --json`: yalnızca başarıda stdout'a JSON (`format_version`,
  `signature_verified`, `signer_fingerprint_hex` (null olabilir), `signer_pinned`);
  `decrypt --require-signature` imzasız v1 konteynerleri reddeder.
- `inspect --json` artık `signature_verified`'ı `false` yerine `null` (kontrol
  edilmedi) raporlar; alan kümesi değişmedi ve boolean `true` yalnızca
  `verify --json` / `decrypt --json` başarı çıktısında görünür.
- Sabit zamanlı karşılaştırmalar: parola teyidi ve `decrypt --from` (`subtle`);
  `--from` uyuşmazlık hatası artık parmak izi basmıyor.
- `--force` yedek dosya adları artık rastgele (`OsRng`, PID tabanlı değil); mevcut
  çıktı yedek ada taşınır ve yayın başarısız olursa geri yüklenir.
- `decrypt` artık düz metni ara `BufWriter` üzerinden kopyalamıyor.
- `keygen` Argon2id parametreleri OWASP asgarisinin altındaysa uyarı veriyor.

### Kütüphane

- Yeni `decrypt_checked` API'si: v2 konteynerlerde düz metin yazılmadan önce imza
  doğrulanır; seekable girdi ister. Decrypt CLI artık bunu kullanıyor.
- ML-DSA-65 imzalama artık hedged (rastgeleleştirilmiş) — FIPS 204 varsayılanı.

### Testler

- Yeni `tests/primitive_vectors.rs` (RFC 5869 HKDF-SHA-256, RFC 7748 X25519, RFC 8032
  Ed25519, RFC 9106 Argon2id ve NIST AES-256-GCM vektörleri), `tests/truncation_matrix.rs`
  ve `tests/guards.rs` (Argon2 parametre sınırları ve `MAX_RECIPIENTS` guard'ları);
  `tests/cli.rs` ve `tests/json_contract.rs` genişletildi. Test sayıları sürüm
  notlarında kayıtlıdır.
- Yeni fuzz hedefi `valid_structural` (uzunluk değiştiren yapısal mutasyonlar) ve
  commit'li seed corpus (`fuzz/corpus_seed/`); fuzz CI artık yedi hedef çalıştırıyor
  ve corpus'tan besleniyor.

### Tedarik zinciri

- `deny.toml`: `yanked = "deny"`; `unmaintained`/`unsound` açık;
  `multiple-versions = "deny"` (meşru ikilemeler skip listesinde); macOS hedefi
  eklendi.
- SBOM bileşenlerine SHA-256 hash'leri eklendi (`scripts/generate_sbom.py`).
- CI build/test adımları `--locked` kullanıyor; fuzz workspace'i için yeni
  `fuzz/deny.toml`.
- Yeni CI işleri: `timing-probes` (altı dudect probu, ubuntu, her biri 300 sn,
  continue-on-error — yalnızca göstergesel), `reproducible-windows` (windows-latest,
  GNU hedefi, msys2 binutils dlltool) ve `osv-scan` (google/osv-scanner-action, depo
  kökü taraması).
- Release artefaktları artık SSH anahtarıyla imzalanıyor; açık anahtar
  `release-keys/sable-release.pub` olarak depoda ve `SHA256SUMS.sig` + `<zip>.sig`
  her sürümle birlikte yükleniyor.
- `ml-kem` 0.3.8'e yükseltildi (stable `kem` 0.3.0; pre-release bağımlılık kaldırıldı);
  advisory'ler kilitli sürümü etkilemiyordu; bağımsız denetim hâlâ yok.
- Release profili: `overflow-checks = true`.

### Belgeler

- `docs/FORMAT(.en).md`: durum bloğu artık v1.2 dondurulmuş; §5 kayıtlı deterministik
  konteyner KAT'ını, NIST ACVP internal-projection vektörlerini ve v1.2 bağımsız
  primitif vektörlerini listeler; konteyner biçiminin kendisi değişmedi.
- README: bellek hijyeni "derleme zamanı kontrollü" kapsamı netleştirildi (yalnızca
  AES/SHA-2 çekirdekleri), `--passphrase-file` kapsamı genişletildi, "no *guaranteed*
  memory locking" düzeltildi, altı DudeCT probu, `decrypt --json` eklendi.
- `docs/ARCHITECTURE(.en).md`: bağımlılık sürümleri düzeltildi (hkdf 0.13.0,
  sha2 0.11.3), `--force` betimi düzeltildi, Test Me 55 kontrol.
- `docs/JSON_CONTRACT(.en).md`: `decrypt --json` sözleşmesi eklendi.
- `docs/THREAT_MODEL(.en).md`: A7 aktörü, toptan anahtar dosyası ikamesi, altı prob
  ifadesi; `docs/SIDE_CHANNEL(.en).md`: x25519 Left/Right tablosu düzeltildi, v1.2
  sabit zamanlılık notları.
- Yeni `release-notes/RELEASE_NOTES_v1.2(.en).md`.

## [v1.1.0] Stable Untested — 2026-12-21

**Stable Untested — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.1 Stable Untested (Blossom)`; git etiketi `v1.1.0`; Cargo sürümü `1.1.0`. Ayrıntılı
notlar: [release-notes/RELEASE_NOTES_v1.1.md](release-notes/RELEASE_NOTES_v1.1.md).

- **Lisans:** MIT OR Apache-2.0 seçildi; `LICENSE-MIT` ve `LICENSE-APACHE` eklendi;
  `Cargo.toml` `license = "MIT OR Apache-2.0"` (`publish = false` kalmaya devam ediyor).
- **Genişletilmiş bellek kilidi:** `shared_x`, `shared_ml`, HKDF IKM artık `LockedKey`;
  Argon2id blokları çağıran sahipliğinde sıfırlanır.
- **Zeroize kapsamı:** `aes`/`aes-gcm`/`argon2`/`ghash`/`polyval` zeroize özellikleri;
  `sha2` 0.11.3, `hmac` 0.13, `hkdf` 0.13'e yükseltme; AES/SHA-2 için derleme zamanı
  `ZeroizeOnDrop` assert'leri. x86/x86_64 GHASH/Polyval drop'ta sıfırlanır; upstream
  aarch64 PMULL eksikliği ve OS/allocator/derleyici/bağımlılık kopyaları açıkça garanti
  dışı. **Maskeleme/DPA dayanıklılığı yoktur.**
- **SMT/biçimsel kontroller:** `scripts/check_formal.py` Z3 ile yedi çerçeveleme
  yükümlülüğünü doğrular; `formal/README(.tr).md`, CI `formal` işi.
- **Fuzz:** `fuzz.yml` Ubuntu/macOS/Windows matrisi; altı hedef, varsayılan 180 s/hedef
  haftalık; 60 s/hedef doğrulama koşusu tetiklendi; corpus/artefakt yükleme.
- **Yan kanal:** yeni AES anahtar-biti ve HKDF IKM-biti DudeCT probları (toplam 6);
  `docs/SIDE_CHANNEL(.en).md` güncel; maskeleme yok, kapsamlı iddia yok.
- **Test Me v3:** 55 kontrol; yardım/sürüm, pinsiz verify, v1 inspect, eksik girdi hata
  biçimi, `--force` dizin çıktısı reddi. Testler 38/39; ACVP 115; Lab 19/19; SBOM 138/139,
  kök `1.1.0`; tekrarlanabilir binary `002f5404…` / 1.371.648 B.

## [v1.0.0] Stable Untested — 2026-12-21

**Stable Untested — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**
Görünen ad `v1.0 Stable Untested`; git etiketi `v1.0.0`; Cargo sürümü `1.0.0`. Ayrıntılı
notlar: [release-notes/RELEASE_NOTES_v1.0.md](release-notes/RELEASE_NOTES_v1.0.md).

### Dondurma

- Tel v1/v2, kimlik v1/v2, CLI komutları ve `inspect/verify/identity --json` alan
  kümeleri v1.0'da donduruldu; yeni komut, biçim, primitif veya JSON alanı eklenmedi.
- `docs/COMPATIBILITY.md`/`.en.md` ve `docs/JSON_CONTRACT.md`/`.en.md` dondurma
  adayından dondurulmuş sözleşmeye güncellendi.
- Yeni `docs/V1_RELEASE_CHECKLIST.md`/`.en.md`: giriş kapısı kanıtları, kalan riskler
  ve sürüm günü adımları.

### Performans ve bellek

- Encrypt/decrypt kilitli tampon kullanımını yeniden düzenlendi: tek `LockedBuffer`
  yeniden kullanılıyor; AES-256-GCM parçaları kilitli tamponda yerinde işleniyor;
  şifreli/düz metin kopyası ve parça başına kilitli tampon ayırma kaldırıldı; AAD
  tamponu yeniden kullanılıyor; `verify_signature` alım tamponu bir kez ayrılıyor.
- Kontrollü A/B (Windows 11, Intel Core Ultra 7 265F, rustc 1.100.0, in-memory, 7
  dönüşümlü proses çifti, 1–32 MiB): encrypt **+3,5–10,1%**, decrypt **+33,3–135,3%**.
  Ayrıntı/ham veri: `docs/research/v1.0-performance-notes.md`/`.en.md`.
- Argon2id çalışma blokları çağıranın sahipliğinde sıfırlanıyor; `aes`/`aes-gcm`
  `zeroize` özellikleri etkin ve AES `ZeroizeOnDrop` derleme zamanı assert'i var.
  GHASH/Polyval, HKDF/HMAC iç durumu ve bağımlılık kopyaları garanti dışı.

### Sağlamlaştırma/düzeltmeler

- `--force` mevcut dizin/bağlantı çıktısını artık reddediyor (baştan + commit'te);
  dizin içeriği korunuyor.
- `write_identity_file`, `write_public_key_file`, `write_signer_public_file` artık
  mevcut dosyanın üzerine yazmıyor (`persist_noclobber`).
- `package_release.py`: binary tek okumadan arşiv/manifest/checksum; arşiv bellekte;
  `SHA256SUMS` LF; `v1.0.0` final tag/version eşlemesi; manifest uyarısı Stable Untested.
- `check_reproducible.py --bundle-dir`: LF checksum, manifest binary hash/boyut ve arşiv
  içi binary/SBOM/manifest eşitliğini doğrular.
- `validate_sbom.py`: tip hataları kontrollü hata; boş bileşen listesi ve kökten
  ulaşılamayan bileşen reddi.
- Testler: güvenlik/performans regresyonları mevcut testlerin içine eklendi; test sayısı
  Windows'ta **38**, Unix'te **39** (değişmedi). Test Me v2 **43 kontrol**; ACVP 115;
  Lab **19/19**. SBOM 139/140, kök `1.0.0`.

### Sınırlar

- Lisans seçilmedi (`publish = false`, `LICENSE` yok); tüm haklar saklıdır.
- Dış bağımsız test/denetim, kod imzası/SLSA, yalnız Windows x86_64 GNU artefaktı,
  uzun fuzz/SMT, kapsamlı yan kanal/maskeleme, Windows ACL/DPAPI/TPM/HSM yok.
- v1.0 Stable Untested bir güvenlik onayı veya üretime hazırlık iddiası değildir.

## [vB-0.9 Beta] (Johnny Bravo) — 2026-12-21

**BETA / sürüm adayı — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad
`vB-0.9 Beta`; git etiketi `vB-0.9-beta`; Cargo sürümü `0.9.0-beta.1`. Ayrıntılı
notlar: [release-notes/RELEASE_NOTES_vB-0.9-beta.md](release-notes/RELEASE_NOTES_vB-0.9-beta.md).

### Son beta / sürüm adayı

- **Yeni özellik yok:** tel biçimi, kimlik biçimi, kriptografik yapı, CLI davranışı,
  JSON sözleşmesi ve Test Me v2 (43 kontrol) vB-0.8 ile aynıdır.
- **Tedarik zinciri sağlamlaştırması:** tüm GitHub Actions `uses:` satırları 40
  karakterli commit SHA'sına sabitlendi (v4/v2.1.5 vb. sürümler yorumda);
  `fuzz.yml` `cargo-fuzz 0.13.2` sürümüne pinlendi (`--locked`).
- **Sürüm adayı kontrol listesi:** yeni `docs/RELEASE_CHECKLIST.md`/`.en.md`; dondurma
  kapsamı, yerel doğrulamalar, yayın günü adımları, dondurulan bilinen sınırlar ve
  v1.0'a kalan açık kapılar.
- **v1.0 otomatik değil:** vB-0.9 son betadır; `v1.0 Stable Untested` ayrı sürüm ve
  giriş kapısı hâlâ açıktır (lisans, dış değerlendirme/denetim, uzun fuzz/yan kanal vb.).

### Sable Lab

- vB-0.9 Beta (Johnny Bravo); yeni özellik yok. Lab test sayısı **19** (7 kütüphane +
  12 entegrasyon), Python referansı 9/9; `sl128` sürümü 0.2.2 ve SL-128 v0.2 tasarımı
  değişmez.

### Sürüm adı

- vB-0.9 Beta → **Johnny Bravo**. Eski adlar ve etiketler korunur.

### Testler

- Sable Rust testleri değişmedi: Windows'ta **38**, Unix'te **39**; Test Me v2
  **43 kontrol**; Lab **19/19**; ACVP **115 vaka**. SBOM kökü `0.9.0-beta.1`.

## [vB-0.8 Beta] (Edd) — 2026-12-21

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.8 Beta`;
git etiketi `vB-0.8-beta`; Cargo sürümü `0.8.0-beta.1`. Ayrıntılı notlar:
[release-notes/RELEASE_NOTES_vB-0.8-beta.md](release-notes/RELEASE_NOTES_vB-0.8-beta.md).

### API/biçim dondurma adayı

- Yeni `docs/JSON_CONTRACT.md`/`.en.md`: `inspect --json`, `verify --json`,
  `identity --json` için tam alan kümeleri, tipleri, hex uzunlukları ve hata davranışı.
- Yeni `docs/COMPATIBILITY.md`/`.en.md`: konteyner v1/v2, kimlik v1/v2, açık anahtar
  metinleri, CLI JSON sözleşmesi ve sürümleme için dondurma adayı matrisi.
- Yeni `tests/json_contract.rs`: tam anahtar kümesi, tip, hex uzunluğu ve hata
  çıktısında stdout boşluğu testi. Test sayısı **Windows'ta 38, Unix'te 39** oldu
  (12 birim + 1 KAT + 1 JSON sözleşme + diğerleri).
- `scripts/test_me.py` **Test Me v2**: 43 kontrol aynı kaldı; JSON tam anahtar
  kümeleri, tipler, hex uzunlukları ve başarısız komutlarda stdout boş/stderr dolu
  sözleşmesi eklendi.

### Sable Lab

- `sl128/tests/sl128.rs`: `key_schedule_is_deterministic_and_has_round_keys` testi.
  Lab test sayısı **19** (7 kütüphane + 12 entegrasyon); `sl128` sürümü 0.2.2 ve
  SL-128 v0.2 tasarımı değişmez.

### Sürüm adı

- vB-0.8 Beta → **Edd** ("Double D", Ed, Edd n Eddy). Eski adlar ve etiketler korunur.

### Testler

- Sable Rust testleri: Windows'ta **38**, Unix'te **39**; Test Me v2 **43 kontrol**;
  Lab **19/19**; ACVP **115 vaka**. SBOM kökü `0.8.0-beta.1`.

## [vB-0.7 Beta] (Ed) — 2026-12-21

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.7 Beta`;
git etiketi `vB-0.7-beta`; Cargo sürümü `0.7.0-beta.1`. Ayrıntılı notlar:
[release-notes/RELEASE_NOTES_vB-0.7-beta.md](release-notes/RELEASE_NOTES_vB-0.7-beta.md).

### Yan kanal ölçüm kapsamı

- `examples/timing_probe.rs`: iki yeni keşifsel DudeCT probu —
  `aes256gcm_tag_valid_vs_invalid` ve `ed25519_verify_valid_vs_invalid`.
- Toplam dört prob; yeni `docs/SIDE_CHANNEL.md`/`.en.md` probları, çalıştırma
  komutlarını, vB-0.7 yerel gözlemlerini (üçer çalıştırma) ve belirsizlik/kanıt
  olmama sınırlarını belgeler. Ed25519 probundaki fark açık imza doğrulama yoluyla
  ilgilidir, gizli anahtar kanıtı değildir; hiçbir prob sabit zamanlılık kanıtı olarak
  kullanılamaz.
- Bellek kapsamı değişmedi: kısa ömürlü CEK/KEK `LockedKey`; bilinen kilitli olmayan
  alanlar ve en iyi çaba kilitleme sınırı korunuyor.

### Sable Lab

- `sl128/tests/sl128.rs`: `byte_codecs_roundtrip_and_use_little_endian_words` testi
  (blok ve anahtar kodeklerinin küçük-endian düzeni ve gidiş-dönüşü).
- Lab test sayısı **18** (7 kütüphane + 11 entegrasyon); `sl128` sürümü 0.2.2 ve
  SL-128 v0.2 tasarımı değişmez.

### Sürüm adı

- vB-0.7 Beta → **Ed** (Ed, Edd n Eddy). Eski adlar ve etiketler korunur.

### Testler

- Sable Rust testleri değişmedi: Windows'ta **37**, Unix'te **38**. Test Me smoke
  **43 kontrol**; Lab **18/18**; ACVP **115 vaka**.

## [vB-0.6 Beta] (Bloo) — 2026-12-21

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.6 Beta`;
git etiketi `vB-0.6-beta`; Cargo sürümü `0.6.0-beta.1`. Ayrıntılı notlar:
[release-notes/RELEASE_NOTES_vB-0.6-beta.md](release-notes/RELEASE_NOTES_vB-0.6-beta.md).

### Tedarik zinciri ve sürüm

- Yeni `scripts/validate_sbom.py`: CycloneDX 1.5 yapısal tutarlılığı (kök Cargo
  sürümü, benzersiz bom-ref'ler, her bileşen için dependency düğümü, bilinmeyen hedef
  yok); isteğe bağlı `--schema` ile resmi JSON Schema doğrulaması.
- Yeni `scripts/package_release.py`: sabit zaman damgalı ZIP, `RELEASE_MANIFEST.json`
  ve `sha256sum -c` uyumlu `SHA256SUMS` üretir. Manifest; tag, commit, hedef, rustc,
  binary/SBOM hash'lerini kaydeder.
- CI: SBOM tutarlılık doğrulaması, paketleme smoke'u ve `sha256sum -c` adımları
  eklendi.
- Yeni `docs/RELEASE_PROCESS.md` / `.en.md`: sürüm öncesi kontroller, paketleme,
  GitHub sürümüne artefakt ekleme, doğrulama ve sınırlar. vB-0.6 GitHub sürümüne
  Windows x86_64 GNU arşivi, SBOM, manifest ve SHA256SUMS yayınla birlikte yüklenecek. **Kod imzası,
  imzalı checksum veya SLSA provenance yoktur.**

### Denetim düzeltmeleri

- `src/main.rs`: `--force` ile mevcut çıktı artık geçici yedek adına taşınır; yeni
  dosya yazılamazsa eski çıktı geri yüklenmeye çalışılır. `--force` yoksa
  `persist_noclobber` kullanılır.
- CI: SBOM'un resmi CycloneDX 1.5 şemasına karşı doğrulanması, SBOM tutarlılık
  doğrulaması, paketleme smoke'u, `sha256sum -c` ve Windows test/Test Me işi eklendi.
- README fuzz workflow bağlantısı `fuzz.yml` olarak düzeltildi; roadmap güncel sürüme
  göre yenilendi.

### Sable Lab

- `sl128`: `reduced_decrypt_rejects_more_than_rounds` regresyon testi (tur sınırı
  `#[should_panic]` ile belgelendi). Lab test sayısı **17** (7 kütüphane + 10
  entegrasyon); crate sürümü 0.2.2 ve SL-128 v0.2 tasarımı değişmez.

### Sürüm adı

- vB-0.6 Beta → **Bloo** (Foster's Home for Imaginary Friends). Eski adlar ve
  etiketler korunur.

### Testler

- Sable Rust testleri değişmedi: Windows'ta **37**, Unix'te **38** (12 birim + 1 KAT).
  Test Me smoke **43 kontrol**; Lab **17/17**. ACVP **115 vaka**.

## [vB-0.5 Beta] (Courage) — 2026-12-21

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.5 Beta`;
git etiketi `vB-0.5-beta`; Cargo sürümü `0.5.0-beta.1`. Ayrıntılı notlar:
[release-notes/RELEASE_NOTES_vB-0.5-beta.md](release-notes/RELEASE_NOTES_vB-0.5-beta.md).

### Dayanıklılık ve fuzz derinliği

- Yeni fuzz hedefi `fuzz/fuzz_targets/valid_mutations.rs`: sabit, geçerli imzalı v2
  konteyner üzerine fuzz girdisini XOR mutasyonu olarak uygular ve `inspect`,
  `verify_signature`, `decrypt_with_info` yollarını çalıştırır. Böylece tamamen rastgele
  girdinin nadiren ulaştığı başlık/KEM/AEAD sonrası yollara erişim hedeflenir.
- Fuzz smoke workflow'u artık altı hedefi çalıştırır:
  `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations`.
- `tests/robustness.rs` mutasyon/rastgele girdi döngülerine `verify_signature` da
  eklendi; deterministik regresyon ağı imza ayrıştırma yolunu da tarar.
- Test sayısı değişmedi: Windows'ta **37**, Unix'te **38**. Test Me smoke **43 kontrol**.

### Sable Lab

- `sl128`: `decrypt_block_reduced_with_schedule(cipher, &schedule, rounds)` API'si
  eklendi; `decrypt_block_reduced` bunu kullanır. 64 rastgele blok × 10 tur değeri için
  planlı/tek-atışlık eşdeğerlik regresyon testi eklendi.
- Lab test sayısı **16** (7 kütüphane + 9 entegrasyon); `sl128` crate sürümü 0.2.2.
  SL-128 v0.2 tasarımı ve KAT vektörleri değişmez.

### Sürüm adı

- vB-0.5 Beta → **Courage** (Courage the Cowardly Dog). Eski adlar ve etiketler korunur.

### Görseller

- `docs/assets/sable-container-v2.{en,tr}.svg` güncel vB-0.5 Beta rozeti ve alt bilgiyle
  güncellendi; biçim v2 değişmedi.
- Yeni iki dilli test özeti ve fuzz haritası: `docs/assets/test-summary-vB-0.5.*.png`,
  `docs/assets/fuzz-targets-vB-0.5.*.png`; README bunları `Test snapshot/Test özeti`
  bölümünde gömüyor.

## [vB-0.4 Beta] (Benson) — 2026-12-20

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.4 Beta`;
git etiketi `vB-0.4-beta`; Cargo sürümü `0.4.0-beta.1`. Ayrıntılı notlar:
[release-notes/RELEASE_NOTES_vB-0.4-beta.md](release-notes/RELEASE_NOTES_vB-0.4-beta.md).

### Test Me ve yol haritaları

- `docs/TEST_ME.md` / `.en.md`: dış değerlendiriciler için L0–L7 test ve değerlendirme
  yol haritası; `scripts/test_me.py`: yalnız standart kütüphaneyle 43 kontrollük
  black-box smoke.
- `docs/ROADMAP_v1.0_STABLE_UNTESTED.md` / `.en.md`: vB-0.9 Beta sonrası için
  **v1.0 Stable Untested** yol haritası. "Stable" biçim/API disiplini hedefi; "Untested"
  dışarıdan bağımsız test/denetim olmadığını belirtir; güvenlik iddiası değildir.
- Sürüm notları `release-notes/` klasöründe toplandı; iki dilli indeks eklendi. Kök ve
  belgelerdeki bağlantılar yeni yola göre güncellendi.

### Sable Lab

- `sl128/tests/sl128.rs`: 256 rastgele blokta planlı çözme API'sinin tek-atışlık API
  ile eşdeğerliğini doğrulayan regresyon testi. Lab test sayısı **15**; crate sürümü
  0.2.1 ve SL-128 v0.2 tasarımı değişmez. Lab sürüm notları da `release-notes/`e taşındı.

### Sürüm adı

- vB-0.4 Beta → **Benson** (Regular Show). Eski adlar ve etiketler korunur.

### Testler

- Sable Rust testleri değişmedi: Windows'ta **37**, Unix'te **38** (12 birim + 1 KAT).
  Yeni Test Me smoke: **43 kontrol**. Lab: **15/15**.

## [vB-0.3 Beta] (Darwin Watterson) — 2026-12-20

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.3 Beta`;
git etiketi `vB-0.3-beta`; Cargo sürümü `0.3.0-beta.1`. Ayrıntılı notlar:
[RELEASE_NOTES_vB-0.3-beta.md](release-notes/RELEASE_NOTES_vB-0.3-beta.md). Tel biçimi ve
kriptografik yapı değişmez.

### Bellek sertleştirmesi

- `src/mem.rs`: `LockedBytes<N>` generic kilitli bellek türü; 64 KiB `LockedBuffer`
  ve 4 KiB kullanılabilir alanlı `LockedKey` (16 KiB hizalı ayırma) türleri.
- Geçici içerik anahtarı (CEK) ve anahtar sarma anahtarı (KEK) artık `LockedKey`
  içinde tutuluyor; drop önce `zeroize`, sonra kilidi bırakıyor. Kilit başarısız olsa
  da sıfırlama geçerli.
- Yeni birim testi ile `LockedKey` kullanımı doğrulandı.

### Sable Lab

- `sl128::decrypt_block_with_schedule` API'si eklendi; `decrypt_block` bunu kullanır.
  Throughput örneği one-shot ve önceden hesaplanan planı karşılaştırır.
- `sl128` crate sürümü 0.2.1; SL-128 v0.2 tasarımı ve KAT dosyaları değişmez.

### Sürüm adı

- vB-0.3 Beta → **Darwin Watterson** (The Amazing World of Gumball). Eski adlar ve
  etiketler korunur.

### Testler

- Test sayısı: Windows'ta **37**, Unix'te **38** (12 birim + 1 deterministik KAT testi).

## [vB-0.2 Beta] (Rigby) — 2026-12-20

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Görünen ad `vB-0.2 Beta`;
git etiketi `vB-0.2-beta`; Cargo sürümü `0.2.0-beta.1`. Ayrıntılı notlar:
[RELEASE_NOTES_vB-0.2-beta.md](release-notes/RELEASE_NOTES_vB-0.2-beta.md). Tel biçimi ve
kriptografik yapı değişmez.

### Doğrulama

- `tests/known_answer.rs`: sabit SplitMix64 ile üretilen deterministik kimlik/konteyner
  için üç SHA-256 altın özeti (unsigned küçük, unsigned 64 KiB+1 sınır, signed küçük).
  Yeni bağımlılık yok.
- Test sayısı: Windows'ta **36**, Unix'te **37** (11 birim + 1 deterministik KAT testi).

### Sable Lab

- Bağımsız `sable-lab` deposunda `sl128/examples/throughput.rs` blok throughput
  smoke örneği, yeni README ve `RELEASE_NOTES_vB-0.2-beta` notları eklendi.

### Sürüm adı

- vB-0.2 Beta → **Rigby** (Regular Show). Eski beta/alpha adları ve etiketleri korunur.

## [vB-0.1 Beta] (Mordecai) — 2026-12-20

**BETA — bağımsız denetim yok, üretimde kullanmayın.** Beta serisinin ilk sürümü:
görünen ad `vB-0.1 Beta`; git etiketi `vB-0.1-beta`; Cargo sürümü `0.1.0-beta.1`.
Ayrıntılı notlar: [RELEASE_NOTES_vB-0.1-beta.md](release-notes/RELEASE_NOTES_vB-0.1-beta.md).
Tel biçimi ve kriptografik yapı değişmez.

### Performans

- Parça şifreleme `encrypt_in_place_detached`, çözme `decrypt_in_place_detached`
  kullanır; ciphertext tamponu parça başına yeniden kullanılır. `verify_signature`
  da ciphertext tamponunu yeniden kullanır.
- `examples/transform_bench.rs`: bellek içi encrypt/decrypt throughput probu.
- Aynı makinede yaklaşık smoke: 32 MiB encrypt ~1.63→~1.72 MiB/s, decrypt
  ~0.80→~1.08 MiB/s (gürültülü, tek makine; ayrıntı ve çekinceler sürüm notlarında).

### Sable Lab ayrılığı

- `lab/` ana depodan kaldırıldı; bağımsız
  [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab) deposuna
  geçmişiyle taşındı. Lab kendi CI'ı, README'si ve `vB-0.1-beta` sürüm notlarına
  sahiptir; Sable ana CI'ı Lab testlerini çalıştırmaz.

### Sürüm adı

- vB-0.1 Beta → **Mordecai** (Regular Show). Eski alpha adları ve etiketleri korunur.

### Testler

- Test sayısı değişmedi: Windows'ta **35**, Unix'te **36** (11 birim); optimize
  edilen yollar mevcut testlerle doğrulandı.

## [0.9.0-alpha.1] (Bubbles) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.9.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.9.0-alpha.1.md). Tel biçimi ve
mevcut insan okunur çıktılar değişmez; otomasyon JSON'ları ve fuzz kapsamı eklenir.

### Otomasyon

- `sable verify <dosya> --json`: başarıda `format_version`, `signature_verified: true`,
  `signer_fingerprint_hex`, `signer_pinned` alanlarını yazar. Hatalarda stdout'a başarı
  JSON'u basılmaz; stderr + sıfır dışı çıkış kodu kullanılır.
- `sable identity <anahtar> --json`: `kind` (`recipient`/`signer`), `fingerprint_hex`,
  `size_bytes`; alıcı anahtarlarında ayrıca `recipient_id_hex`.
- `inspect --json` ve insan okunur çıktılar değişmedi; yeni çalışma zamanı
  bağımlılığı yok.

### Fuzzing

- Yeni `fuzz/fuzz_targets/verify.rs`; fuzz smoke artık `inspect`, `decrypt`,
  `public_keys`, `identity`, `verify` hedeflerini çalıştırır.
- `fuzz/README.md` ve `fuzz/README.tr.md` güncellendi.

### Sürüm adı

- v0.9.0-alpha.1 → **Bubbles** (The Powerpuff Girls). Eski adlar/etiketler korunur.

### Testler

- Test sayısı değişmedi: Windows'ta **35**, Unix'te **36** (11 birim); JSON
  doğrulamaları mevcut CLI testlerine eklendi.

## [0.8.0-alpha.1] (Jake the Dog) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.8.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.8.0-alpha.1.md). Tel biçimi ve
mevcut komutların davranışı değişmez; şifre çözmeden imza doğrulama eklenir.

### CLI ve kütüphane

- `sable verify <dosya> [--from <sigpub>]`: v2 konteynerin Ed25519 + ML-DSA-65
  imzasını parola veya alıcı anahtarı olmadan doğrular. Başlık, parça çerçeveleri
  ve imza footer'ı doğrulanır; parmak izi yazdırılır. `--from` beklenen imzalayanı
  sabitler; v1 imzasız, bozuk, kesik ve fazladan veri içeren konteynerler reddedilir.
- Yeni kütüphane API'si: `sable::container::verify_signature<R: Read>(&mut R) ->
  Result<SignerPublic>`.
- `inspect --json` ve insan okunur çıktılar değişmedi; yeni çalışma zamanı
  bağımlılığı yok.

### Sürüm adları

- v0.8.0-alpha.1 için yeni takma ad: **Jake the Dog** (Adventure Time). Eski
  sürümlerin adları ve etiketleri korundu.

### Testler

- Test sayısı değişmedi: Windows'ta **35**, Unix'te **36** (11 birim); verify
  kontrolleri mevcut CLI ve imza testlerine eklendi.

## [0.7.0-alpha.1] (Steven Universe) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.7.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.7.0-alpha.1.md). Tel biçimi,
şifreleme yapısı ve mevcut CLI komutları değişmez.

### CLI

- `sable inspect <dosya> --json`: başlık özetini kararlı JSON alanlarıyla yazar:
  `version`, `suite`, `chunk_size`, `file_id_hex`, `recipients` (`recipient_id_hex`),
  `signature_present`, `signature_verified` (her zaman `false`; inspect imza doğrulamaz).
- İnsan okunur `inspect` çıktısı korunur; yeni çalışma zamanı bağımlılığı yoktur.

### Sürüm adları

- v0.1.0-alpha.1 (Finn the Human), v0.2.0-alpha.1 (Samurai Jack), v0.3.0-alpha.1 (Dexter),
  v0.4.0-alpha.1 (Gumball Watterson), v0.5.0-alpha.1 (Garnet), v0.6.0-alpha.1
  (Ben Tennyson), v0.7.0-alpha.1 (Steven Universe). Tüm sürüm başlıkları, sürüm notları,
  değişiklik günlüğü başlıkları ve yol haritası tabloları buna göre güncellendi.

### Testler

- Test sayısı değişmedi: Windows'ta **35**, Unix'te **36** (11 birim); JSON alan
  doğrulamaları mevcut CLI testlerine eklendi.

## [0.6.0-alpha.1] (Ben Tennyson) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.6.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.6.0-alpha.1.md). Bu sürüm tel
biçimini veya CLI'yi değiştirmez; kontrollü tekrarlanabilir derleme doğrulaması ve
kimlik başlığı fuzz kapsamı ekler.

### Tekrarlanabilirlik

- `scripts/check_reproducible.py`: release ikilisini iki ayrı hedef dizininde
  `--remap-path-prefix` ve `SOURCE_DATE_EPOCH=0` ile derleyip SHA-256 karşılaştırır.
- CI'da ayrı `reproducible` işi; bu kontrollü bir ortam kontrolüdür, ortamlar arası
  tekrarlanabilirlik garantisi değildir.

### Fuzzing

- `sable::identity::inspect_identity_header(&[u8])` public başlık ayrıştırıcısı;
  `inspect_identity_file` bunu kullanır.
- Yeni `fuzz/fuzz_targets/identity.rs` hedefi; fuzz smoke işi artık `inspect`,
  `decrypt`, `public_keys`, `identity` hedeflerini çalıştırır.

### Testler

- Test sayısı: Windows'ta **35**, Unix'te **36** (11 birim; yeni doğrudan başlık
  parser testi dahil).

## [0.5.0-alpha.1] (Garnet) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.5.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.5.0-alpha.1.md). Bu sürüm
kriptografik biçimi veya CLI'yi değiştirmez; bellek, tedarik zinciri ve yan kanal
ölçümü başlangıcına odaklanır.

### Bellek

- `src/mem.rs`: sayfa hizalı 64 KiB `LockedBuffer`; kısa ömürlü parça düz metni ve
  kimlik sırrı serileştirmesinde `mlock`/`VirtualLock` (en iyi çaba). Kilit reddedilirse
  tampon yine `zeroize` edilir; 3 yeni birim testi vardır.
- Kapsam sınırı: uzun ömürlü anahtar nesneleri, Argon2id belleği, çekirdek dump'ları,
  hibernation ve soğuk bellek saldırıları kapsanmaz.

### Tedarik zinciri

- `deny.toml` + `cargo deny check`: RustSec advisory'leri, lisans izin listesi, banlar ve
  kaynak politikası. CI'da ayrı `deny` işi (`cargo-deny-action@v2.1.5`).
- `dudect-bencher` dev bağımlılığı eklendi; `sbom.cdx.json` yeniden üretildi.

### Yan kanal

- `examples/timing_probe.rs`: X25519 skaler-bit ve ML-KEM-768 geçerli/geçersiz
  şifreli metin sınıfları için keşifsel DudeCT probu. Tek yerel çalıştırma; sabit
  zamanlılık kanıtı değildir.
- Test sayısı: Windows'ta **34**, Unix'te **35**.

## [0.4.0-alpha.1] (Gumball Watterson) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.4.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.4.0-alpha.1.md). Bu sürüm
kriptografik biçimi, kimlik biçimini veya CLI'yi değiştirmez; belge, SBOM ve dosya izni
regresyonuna odaklanır.

### Belgeler

- Tüm Türkçe belgelerin İngilizce karşılıkları eklendi (`*.en.md`) ve her belge
  çiftine dil değiştirici eklendi. README, güvenlik, tehdit modeli, mimari, biçim,
  yol haritası, sürüm notları, Sable Lab, araştırma ve doğrulama notları kapsandı.
- Çeviri bağlantıları İngilizce belgelerde İngilizce karşılıklara yönlendirildi;
  README (İngilizce) ve README.tr.md zaten mevcut çiftti.
- README'lerde iki dilli bir v2 konteyner şeması eklendi:
  `docs/assets/sable-container-v2.en.svg` ve `docs/assets/sable-container-v2.tr.svg`.

### Tedarik zinciri

- `scripts/generate_sbom.py`: Cargo metadata'sından CycloneDX 1.5 SBOM üretir.
- `sbom.cdx.json`: v0.4 için üretilen SBOM anlık görüntüsü.
- CI, SBOM'u üretip artifact olarak yükler; test/audit adımları korunur.
- `cargo deny`, imzalı sürüm ve tekrarlanabilir derleme hâlâ yoktur.

### Testler

- Unix'te `.sdrk` dosyasının `0600` kalmasını doğrulayan teste eklendi
  (`tests/roundtrip.rs`, `#[cfg(unix)]`); Windows'ta ACL sertleştirmesi yoktur.
- Test sayısı Windows'ta **31**, Unix'te **32** (bir Unix'e özel izin testi).

## [0.3.0-alpha.1] (Dexter) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.3.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.3.0-alpha.1.md). Bu sürüm yeni bir
kullanıcı özelliği getirmez; test, doğrulama, sağlamlık ve CI altyapısını güçlendirir.

### Doğrulama

- **NIST ACVP vektör testleri:** `tests/acvp.rs`, resmi `usnistgov/ACVP-Server` commit
  `c719d09ba78c58c8a2083f0967c23fafb2e088bc` internal projection verilerinden
  filtrelenmiş **115 vaka**: ML-KEM-768 keyGen/encapsulation/decapsulation (60) ve
  ML-DSA-65 keyGen/deterministic sigGen/sigVer (55).
- Vektör dosyaları: `tests/vectors/ml_kem_768_acvp.json` ve
  `tests/vectors/ml_dsa_65_acvp.json`; kaynak, filtre ve SHA-256 özetleri
  `tests/vectors/README.md` içinde.
- `ml-kem` için `deterministic` özelliği (KAT API'si; çalışma zamanı RNG davranışı
  değişmez) ve test amaçlı `serde_json` dev bağımlılığı eklendi.

### Sağlamlık ve fuzzing

- `tests/robustness.rs`: 1500 mutasyona uğramış imzalı konteyner, 600 rastgele
  bayt girdisi ve 2000 bozuk açık anahtar metniyle panik olmama testleri.
- `fuzz/`: libFuzzer/cargo-fuzz hedefleri `inspect`, `decrypt`, `public_keys`;
  `.github/workflows/fuzz.yml` manuel smoke workflow'u.
- Not: Bu Windows GNU geliştirme ortamında `cargo-fuzz`/libfuzzer-sys bağlama
  sınırı nedeniyle uzun bir yerel fuzz kampanyası çalıştırılmadı; deterministik
  sağlamlık testleri ve hedef derleme/CI yolu eklendi.

### Güvenlik / bağımlılık

- RustSec `RUSTSEC-2026-0620` (curve25519-dalek AVX-512 backend skaler çarpma hatası)
  nedeniyle `ed25519-dalek 2.2.0 → 3.0.0`, `x25519-dalek 2.0.1 → 3.0.0` ve
  `curve25519-dalek 4.1.3 → 5.1.0` yükseltildi. X25519 x-only çarpımı etkilenmese
  de bağımlılık ağacı tamamen yamalı sürüme alındı.

### CI / tedarik zinciri

- `.github/workflows/ci.yml`: fmt, clippy, üretim + lab testleri, doküman testleri,
  release build ve RustSec `audit-check`.
- `.github/workflows/fuzz.yml`: nightly + cargo-fuzz smoke workflow'u.
- Test sayısı **31**: 7 birim + 5 ACVP + 4 CLI + 2 sağlamlık + 9 uçtan uca +
  3 imzalı konteyner + 1 doküman.

### Belgeler

- README (İngilizce/Türkçe), ARCHITECTURE, ROADMAP, SECURITY, THREAT_MODEL ve
  yeni `RELEASE_NOTES_v0.3.0-alpha.1.md` güncellendi.
- `fuzz/README.md`, `tests/vectors/README.md` eklendi.

## [0.2.0-alpha.1] (Samurai Jack) — 2026-12-20

**ALPHA — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm notları:
[RELEASE_NOTES_v0.2.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.2.0-alpha.1.md). Bu sürüm
üretim tarafına hibrit gönderen imzası, laboratuvar tarafına SL-128 v0.2 tur sabiti
düzeltmesini getirir.

### Güvenlik / kriptografi

- **v2 imzalı konteyner:** Ed25519 (RFC 8032) + ML-DSA-65 (FIPS 204) hibrit gönderen
  imzası. Son parçadan sonra 5365 baytlık imza footer'ı (`SBSL`); SHA-512 transcript'i
  başlık, tüm parça çerçeveleri ve imza açık anahtarlarını kapsar. İki imza da
  doğrulanmadan başarı dönmez (`Error::Signature`).
- **v2 kimlik / `.sigpub`:** `keygen` artık Ed25519 + ML-DSA-65 anahtarları da üretir.
  Gizli kimlik dosyası v2'de 2562 bayt (Ed25519 + ML-DSA tohumları); açık imza anahtarı
  `.sigpub` 1984 bayt (`sable-sign-pub-v1:`). v1 kimlik dosyaları okunabilir ancak
  imza anahtarı içermez; v1 konteynerler okunmaya devam eder.
- **CLI:** `encrypt --sign <sdrk>` imzalı v2 üretir; `decrypt --from <sigpub>` imzayı
  ve beklenen göndereni zorunlu kılar; `identity <sigpub>` imza parmak izini gösterir.
- **Bağımlılıklar:** `ml-dsa 0.1.3` (RustCrypto; bağımsız denetlenmedi), `ed25519-dalek
  2.2.0`. `ml-dsa` README'si denetim olmadığını belirtir.
- **Testler:** 7 birim + 9 entegrasyon + 3 imzalı konteyner + 4 CLI + 1 doküman =
  **24 test**. İmza, footer, kısmi/yanlış anahtar, kesme ve v1 uyumu kapsanır.

### Sable Lab — SL-128 v0.2

- v0.1'de bulunan **RC(4)=RC(39)=0x0747f649** tur sabiti tekrarı giderildi. Yeni
  SplitMix64 tabanlı RC üreticisi 68/68 sabit için benzersiz ve sıfırsızdır; diğer
  tasarım öğeleri (32 tur, GFN, F, key_mix_pass) değişmedi.
- Yeni KAT dosyası `lab/vectors/sl128_v0.2.txt` (9 vektör; Rust + bağımsız Python
  9/9). v0.1 KAT dosyası arşivde kalır; v0.2 referansı eski değerleri doğrulamaz.
- v0.2'de yeniden ölçülenler: survey (düz metin çığ 64.232/128, etki matrisi ort
  0.4999), F probe, CASCADA 2-tur adayı (ağırlık tahmini 7, ampirik 705/100000),
  doğrusal (2–8 tur |corr| ≤0.01296), integral (yalnız 1–4 turda denge), RX ve
  anahtar programı probe'ları. v0.2 notu: `lab/docs/ANALYSIS_v0.2.md`; v0.1
  `ANALYSIS.md` tarihsel kayıt olarak işaretlendi. v0.2 için 3+ tur aramaları ve
  diğer ileri analizler yapılmadı.
- Rust lab testleri **14/14**; `cargo clippy -D warnings` ve fmt temiz.

### Belgeler

- `docs/FORMAT.md` v1/v2, `ARCHITECTURE.md`, `THREAT_MODEL.md`, `ROADMAP.md`,
  `README.md`, `SECURITY.md`, `lab/docs/DESIGN.md` ve `lab/README.md` güncellendi.
- Yeni: `lab/docs/ANALYSIS_v0.2.md`, `RELEASE_NOTES_v0.2.0-alpha.1.md`,
  `src/signing.rs`, `tests/signing.rs`, `lab/vectors/sl128_v0.2.txt`.
- README sadeleştirildi ve iki dilli yapıldı: `README.md` (İngilizce) ve
  `README.tr.md` (Türkçe). Adlandırma, eski plan ve süreç ayrıntılarını taşıyan
  meta belgeler kaldırıldı.

## [0.1.0-alpha.1] (Finn the Human) — 2026-12-20

**İlk ALPHA yayını — bağımsız denetim yok, üretimde kullanmayın.** Ayrıntılı sürüm
notları: [RELEASE_NOTES_v0.1.0-alpha.1.md](release-notes/RELEASE_NOTES_v0.1.0-alpha.1.md).
Bu yayın Sable çekirdeğini (hibrit PQC dosya şifreleme MVP'si) ve Sable Lab
araştırma hattını (SL-128 v0.1) birlikte içerir.

### Eklendi

- [lab/docs/LITERATURE.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/LITERATURE.md): kaynaklı literatür sentezi,
  saldırı/savunma tablosu ve SL-128 değerlendirmesi.
- [lab/docs/research/](https://github.com/Edipcm-hash/sable-lab/tree/main/docs/research/): dört odaklı kaynaklı not (GFN, ARX
  kriptanalizi, anahtar programı/tasarım, ileri saldırılar).
- `sl128 survey`: çok örnekli çığ, tur ortalaması ve 128×128 bit etki matrisi.
- `lab/analysis/`: `f_probe.py`, `verify_trail.py`, `rx_empirical.py`,
  `cascada_sl128.py`, `cascada_targeted.py`, `cascada_rx_probe.py` ve kurulum notları.
- Yeni entegrasyon testi: bit etki matrisinin dengeli olduğunu kontrol eder (toplam 13 test).

### Bulgular (araştırma; güvenlik iddiası değil)

- 32 rastgele anahtar/blokta düz metin çığ ortalaması 63.893/128; bit etki matrisi
  ortalaması 0.5000 (rastgele Binom(64, 0.5) ile uyumlu).
- F için `Δx=0x80000000 → 0x80c488c0` diferansiyeli p≈0.006–0.009 (9 anahtarda aynı);
  F non-injektiftir (çakışma örnekleri bulundu).
- CASCADA ile 2 turda ağırlık **tahmini** 7 olan aday: `(80000000,0,0,0) → (0,0,80000000,80c488c0)`;
  ampirik p≈0.00777 ile doğrulandı. 32 tur için saldırı değildir.
- Ampirik RX taraması (sabit anahtar, α=0, 1–3 tur) bu örneklemde sinyal vermedi.
- 3-tur adayı (ağırlık tahmini 26.313) daha sonra 2^32 örnekte 0 eşleşme verdi →
  doğrulanamadı. Ayrıntılar aşağıdaki "Alpha hazırlığı / ikinci aşama" bölümünde ve
  [lab/docs/ANALYSIS.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/ANALYSIS.md) §7–§8'dedir.
- `scripts/build.ps1` testler için TEMP/TMP'yi `target\tmp` altına alır (bu makinede
  D:\Temp erişim hatasına karşı ortam düzeltmesi).

### Alpha hazırlığı / ikinci aşama

- Paket sürümü `0.1.0-alpha.1`; CLI uyarısı sürümü `CARGO_PKG_VERSION`'dan alır.
- Lab ikinci dalga: `linear_probe.py`, `key_schedule_probe.py`,
  `sl128/examples/integral_probe.rs`, `sl128/examples/trail_verify.rs`.
- Yeni araştırma notları: `linear-cryptanalysis.md`, `integral-algebraic.md`,
  `related-key-followup.md`, `independent-verification.md`.
- Ampirik doğrusal tarama: 2–8 turda tek-bit korelasyonlar 100k örnekte gürültü
  düzeyinde; 1 turda 64 yapısal korelasyon.
- Ampirik integral: 16-bit/20-bit alt uzaylarla sabit olmayan dengeli kelimeler
  yalnız 4 tura kadar; 5–10 turda yok.
- Anahtar programı: `key_mix_pass` tersinir (2000/2000); **RC(4)=RC(39)=0x0747f649**
  sabit tekrarı bulundu (v0.2 adayı düzeltme; bu sürümde bilinen kusur).
- 3-tur CASCADA adayı (ağırlık tahmini 26.313) `trail_verify` ile 2^32 örnekte
  0 eşleşme verdi → doğrulanamadı. 2-tur adayı p≈0.00777 ile doğrulanmıştı.
- CASCADA "optimal" yorumu düzeltildi (model hatası ≈7.94>0): ağırlıklar "bulunan
  aday" olarak raporlanıyor; girdi farkı ayrıştırmasına tam 8 hex hane doğrulaması.
- Üretim: şifreleme/çözme hata yollarında düz metin tamponları için `Zeroizing`;
  `--force` çıktı değiştirme ve başlık hata türü belgeleri düzeltildi;
  `scripts/build.ps1` `-DenyWarnings` switch kazandı.
- Bağımsız doğrulama raporu: `lab/docs/research/independent-verification.md`.

## [0.1.0] (Finn the Human) — 2026-12-19

İlk MVP. **Bağımsız denetim yok; üretimde kullanmayın.**

### Eklendi

- Ürün adı **Sable** ve v0.1.0 MVP kapsamı belirlendi.
- Hibrit anahtar kapsülleme: X25519 + ML-KEM-768 (FIPS 203), HKDF-SHA-256 birleştirici.
- AES-256-GCM ile 64 KiB parçalı akış şifreleme; başlık, parça sayacı ve son-parça
  bayrağı AAD'de; sıralama/tekrar/kesme/ekleme reddi.
- Çok alıcılı konteyner: alıcı başına taze geçici X25519 anahtarı ve ML-KEM kapsüllemesi;
  CEK 32 B rastgele ve her alıcı için AES-256-GCM ile sarılır.
- Parola korumalı kimlik dosyası `.sdrk`: Argon2id (varsayılan 19 MiB, t=2, p=1) +
  AES-256-GCM; taşınabilir açık anahtar metni `.sdrpub` (`sable-pub-v1:<hex>`).
- Rust kütüphanesi `sable` ve CLI: `keygen`, `identity`, `encrypt`, `decrypt`, `inspect`.
- Geçici dosyayla çıktı; hatalı çözümde çıktı yayımlanmaz; varsayılan olarak mevcut
  çıktının üzerine yazılmaz (`--force` gerekir). `--force` yolunda eski çıktı önce
  kaldırılır; bu yol tam atomik değildir.
- Gizli malzeme için `zeroize`; kütüphanede `#![forbid(unsafe_code)]`.
- Belgeler: README, ARCHITECTURE, FORMAT, THREAT_MODEL, ROADMAP, SECURITY, ADR'ler.
- Testler: 18 test (5 birim, 9 entegrasyon, 3 CLI, 1 doküman testi).

### Bilinen sınırlar

- Gönderen imzası (ML-DSA) yoktur.
- Metadata gizliliği, ileriye dönük gizlilik, HSM/TPM, Windows ACL sertleştirmesi yoktur.
- Resmi KAT/ACVP, fuzzing, yan kanal ölçümü ve bağımsız denetim yoktur.
- Biçim v1 deneyseldir.
