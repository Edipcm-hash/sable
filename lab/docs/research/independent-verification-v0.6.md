# Sable v0.6.0-alpha.1 — Bağımsız Doğrulama Raporu (v0.6 turu)

> **Türkçe** | [English](independent-verification-v0.6.en.md)

- **Tarih:** 2026-12-20, 14:33–14:38 (+03:00)
- **Dal / commit:** `main`; `HEAD = 89f30c93b01c88f6c681dfda541ab224b57fd1ff` (`release: Sable v0.5.0-alpha.1 - locked buffers, cargo-deny and timing probes`). v0.6 değişiklikleri commit edilmemiş çalışma ağacında.
- **Durum:** 22 izlenen dosya değişmiş; yeni: `scripts/check_reproducible.py`, `fuzz/fuzz_targets/identity.rs`, `RELEASE_NOTES_v0.6.0-alpha.1.{md,en.md}`. `src/identity.rs` yeni public parser'ı ekliyor; `Cargo.toml`/`Cargo.lock`/`fuzz/Cargo.lock` yalnız sürüm değiştirmiş; belgeler, `sbom.cdx.json`, `.github/workflows/{ci,fuzz}.yml` ve `fuzz/` güncellenmiş.
- **Yöntem:** Salt okuma, ayrıntılı kod incelemesi, test/lint, `cargo check` (Linux hedefi ve fuzz), gerçek iki release derlemesi, SBOM'un iki kez geçici dosyaya üretimi. Yalnızca bu rapor oluşturuldu; test/derleme çıktıları `target/` altındadır (gitignored). Geçici SBOM dosyaları silindi. Testlerin geçmesi güvenlik kanıtı değildir.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Dal/commit ve çalışma ağacı tespiti | PASS | `main`, `89f30c9`, v0.6 değişiklikleri commit'siz |
| 2 | Kök testleri (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 10 birim + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **34/34**, exit 0 |
| 3 | Kök clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Lab testleri + clippy + fmt | **PASS** | 7 kütüphane + 7 entegrasyon = **14/14**; clippy `-D warnings` exit 0; fmt exit 0 |
| 5 | Linux hedefine derleme | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 6 | `cargo deny check` | **PASS** | cargo-deny 0.22.3: `advisories ok, bans ok, licenses ok, sources ok`, exit 0; yalnız 12 `duplicate` uyarısı |
| 7 | `inspect_identity_header` davranışı | **PASS** | Uzunluk/sihir/sürüm/KDF/AEAD/parametre mantığı doğru; ≥50 baytta `inspect_identity_file` ile aynı kod; fazla bayt yok sayılıyor (§2) |
| 8 | Yeni public API dokümantasyonu | PASS (test kapsamı notu var) | `src/identity.rs:708-712` doc yeterli; `src/lib.rs`'ta `pub mod identity` erişimi var; doğrudan birim testi yok (§2.4) |
| 9 | Fuzz `identity` hedefi + binary tanımı | **PASS** | `fuzz/fuzz_targets/identity.rs` `inspect_identity_header(data)` çağırıyor; `fuzz/Cargo.toml` `[[bin]] name="identity"`, `test/doc/bench=false` |
| 10 | Fuzz hedeflerinin derlenmesi | **PASS** | `TEMP/TMP=target\tmp`, `PATH`'e `C:\msys64\mingw64\bin` eklenince `cargo check --manifest-path fuzz/Cargo.toml --offline --bins` exit 0 (6,9 s, g++ 16.2.0) |
| 11 | Fuzz workflow/README tutarlılığı | **PASS** | `fuzz.yml` döngüsü `inspect decrypt public_keys identity`; EN/TR README dört hedefi ve komutları listeliyor |
| 12 | Reproducible script kod incelemesi | **PASS** | Ayrı iki temiz `target/repro-a,b` dizini; RUSTFLAGS'e remap ekleme; SOURCE_DATE_EPOCH=0; `--locked`; `--offline` seamı; doğru binary adı; hash karşılaştırması ve exit 1 (§3) |
| 13 | Reprodüksiyon çalıştırması | **PASS** | Ortam hazırlandıktan sonra exit 0; iki build de `daf93e73301c5a5972dec98c230880c32737c4ed1ba539b3813318832df63ac8`, **1.347.072 bayt** — verilen hash/boyutla birebir |
| 14 | Reprodüksiyon komutunun Windows GNU önkoşulu | **FAIL (düşük, araç/belge)** | Düz `python scripts/check_reproducible.py --offline` bu kabukta `dlltool.exe: program not found` ile exit 1; `build.ps1`'in PATH/TEMP hazırlığıyla geçti (§3.1) |
| 15 | CI `reproducible` işi | PASS (statik) | `ci.yml:84-96`: checkout, stable Rust, rust-cache, `python3 scripts/check_reproducible.py`; CI'da henüz koşulmadı |
| 16 | CI 4 işi (test, audit, deny, reproducible) | PASS (statik) | Dört job tanımlı; `deny`'e `rust-version: "1.87"` eklenmiş; izinler üst düzey `contents: read` |
| 17 | SBOM biçim/şema | **PASS** | CycloneDX 1.5, resmi `bom-1.5.schema.json` + jsonschema 4.26.0 → 0 hata |
| 18 | SBOM sayıları/determinizm | **PASS** | Kök `sable@0.6.0-alpha.1`; 139 bileşen, 140 node, 263 kenar, 0 sarkan, 140/140 erişilebilir, 139/139 lisans. İki üretim + commit'li dosya bayt-özdeş: SHA-256 `f5fe81ff4d0030caf8ca5cb1a2a8b9559a4dd6dd6fbfbd8573fcf8d3f517d726`; yeni bağımlılık yok |
| 19 | Sürüm/lock tutarlılığı | **PASS** | `Cargo.toml:3`, kök `Cargo.lock`, `fuzz/Cargo.lock` → `0.6.0-alpha.1`; kök+fuzz `cargo metadata --offline --locked` exit 0; Cargo.lock farkı yalnız sürüm |
| 20 | Belge tutarlılığı | **PASS** | Belgeler 0.6.0-alpha.1, 34/35 test, 115 ACVP, 14 lab, 139/140 SBOM, 4 fuzz hedefi ve reproducible işinde hemfikir; v0.5 notları/raporları değiştirilmemiş |
| 21 | Dil değiştiricileri (rapor öncesi) | **PASS** | 68 `.md` = **34 tam çift**; 68/68 switcher doğru; yanlış dile giden gerçek link yok (adaylar sürüm notlarındaki kasıtlı çift listeler) |
| 22 | Bu rapor eklendikten sonra bağlantılar | **FAIL (düşük-orta, yayın öncesi)** | 69 `.md`, 34 tam çift + 1 karşılıksız TR raporu; 416 göreli bağlantı, kalan 2 eksik: `RELEASE_NOTES_v0.6.0-alpha.1.en.md:54,96` → `lab/docs/research/independent-verification-v0.6.en.md` (§4.2) |

**Genel:** Testler, Linux derlemesi, `cargo deny`, yeni parser'ın davranışı, fuzz hedeflerinin derlenmesi, reproducible scriptin mantığı ve gerçek iki build sonucu ve SBOM determinizmi doğrulandı. Kritik veya orta-yüksek önemli kod hatası bulmadım. Kalan işler: EN v0.6 raporunun eklenmesi, reproducible komutunun Windows GNU önkoşulunun belgelenmesi/otomatikleştirilmesi ve yeni API için doğrudan test eklenmesi.

## 2. Kimlik başlığı parser'ı ve fuzz hedefi

### 2.1 Kod ve davranış

`src/identity.rs:700-706` `inspect_identity_file`: dosyayı açar, tam 50 baytı `read_exact` ile okur ve yeni `inspect_identity_header(&head)` çağırır. Kısa dosyalarda hata hâlâ `read_exact` aşamasında `Error::Io` olarak oluşur (davranış korunmuş).

`src/identity.rs:708-741` `pub fn inspect_identity_header(head: &[u8]) -> Result<IdentityFileSummary>`:

- `head.len() < 50` → `Error::Format("kimlik dosyası başlığı 50 bayttan kısa")`; 50 ve üzeri uzunlukta `&head[..50]` alınıp **fazladan baytlar yok sayılıyor** (doc'ta açıkça yazılı).
- Sihir `SBLK` değilse `Format`; sürüm 1/2 değilse `Unsupported`; KDF 1 / AEAD 1 değilse `Unsupported`; `IdentityFileParams` little-endian okunup `params.validate()` çağrılıyor (`m_cost` 8 MiB–256 MiB, `t_cost` 1–16, `p_cost` 1–8, `m_cost >= 8*p_cost`; ihlal `Format`).
- Dönüş: `IdentityFileSummary { version, m_cost_kib, t_cost, p_cost }`; salt/nonce döndürülmüyor, şifreli sır/AEAD etiketi doğrulanmıyor — doc bunu açıkça söylüyor.
- 50 bayttan sonrasına hiçbir koşulda erişilmiyor; indeksler derleme zamanı sabitleri; panic yolu yok. `inspect_identity_file` ile ≥50 bayt tüm girdilerde aynı kodu çalıştırdığı için davranış eşdeğer; tek fark, ham API'nin <50 baytta `Io` yerine `Format` dönmesidir ve bu, fonksiyonun sözleşmesine uygundur.

Public API `sable::identity::inspect_identity_header` olarak erişilebilir (`pub mod identity`); kök `pub use identity::{...}` listesine (`src/lib.rs:52-54`) eklenmemiş, ancak release notes modül yolunu doğru veriyor. Doc yorumu kısa ama doğru; güvenlik iddiası içermiyor.

### 2.2 Test kapsamı (düşük bulgu)

Yeni API için **doğrudan birim/entegrasyon testi yok**: `tests/` ve `src/identity.rs` testlerinde `inspect_identity_header` yalnız `inspect_identity_file` üzerinden dolaylı çağrılıyor; doğrudan çağıran tek yer fuzz hedefi ve o da sonucu yok sayıyor (`let _ = ...`). Yani kısa (<50) girdi, fazladan baytların yok sayılması, geçersiz sihir/sürüm/KDF/AEAD ve parametre aralığı hataları, dönüş alanları ve dosya fonksiyonuyla eşdeğerlik otomatik testlerle sabitlenmemiş; bunları kod incelemesiyle doğruladım, çalıştırarak değil. Öneri: bu senaryolar için 4–6 küçük birim testi. Fuzz hedefi panik olmamasını arar, doğru hata türünü assert etmez. Ayrıca yeni API'yi kök re-export'a eklemek tutarlılık açısından düşünülebilir (işlevsel eksik değil).

### 2.3 Fuzz hedefi, derleme ve README

`fuzz/fuzz_targets/identity.rs`: `#![no_main]`, `libfuzzer_sys::fuzz_target!(|data: &[u8]| { let _ = sable::identity::inspect_identity_header(data); });`. `fuzz/Cargo.toml` sonuna `[[bin]] name="identity"`, `path="fuzz_targets/identity.rs"`, `test=false`, `doc=false`, `bench=false` eklenmiş. `fuzz/Cargo.lock` yalnız `sable` sürümünü `0.6.0-alpha.1` yapmış. `.github/workflows/fuzz.yml` başlığı ve döngüsü artık `for target in inspect decrypt public_keys identity;`; EN/TR README'ler dört hedefi, `cargo +nightly fuzz run identity` komutunu ve yerel Windows-GNU libFuzzer sınırını anlatıyor.

**Doğrulama:** `PATH`'e `C:\msys64\mingw64\bin` (g++ 16.2.0), `TEMP=TMP=target\tmp` ve `CARGO_TARGET_DIR=target\fuzz-check` ile `cargo check --manifest-path fuzz/Cargo.toml --offline --bins` **exit 0** (6,9 s; dört fuzz bin'i `sable-fuzz` paketiyle derlendi). Bu yalnız `cargo check`'tir; libFuzzer runtime bağlama/çalıştırma Windows GNU'da denenmedi (bilinen sınır), GitHub fuzz smoke bu ortamda çalıştırılmadı. README'lerdeki `--offline` gerekli değil; CI online çalışıyor.

## 3. Tekrarlanabilir derleme

### 3.1 `scripts/check_reproducible.py`

Kod incelemesi (`:23-43, 46-74`):

- `TARGET_DIRS = target/repro-a, target/repro-b`; döngüde her hedef için önce `shutil.rmtree` (varsa), sonra ayrı ve temiz target dizininde `cargo build --release --locked --target-dir <dir>` (+ `--offline` verilmişse) çalıştırılıyor. İki build aynı artifact dizinini paylaşmıyor; gerçekten iki kez baştan derleme yapılıyor. Aynı `CARGO_HOME`, toolchain, kaynak ve ortamı paylaştıkları için "bağımsız ortam reprodüksiyonu" değil, kontrollü aynı-ortam kontrolü; docstring ve release notes bunu doğru söylüyor.
- `env = os.environ.copy()`; `remap = "--remap-path-prefix=<ROOT>=/sable"`; mevcut `RUSTFLAGS` varsa boşlukla birleştiriliyor (`prefix + remap`), `SOURCE_DATE_EPOCH=0` ayarlanıyor. Bu, checkout yolunun binary'ye gömülmesini engelliyor; tek ortamda anlamlı. (Ortamda `CARGO_ENCODED_RUSTFLAGS` varsa Cargo'nun bunu RUSTFLAGS'e tercih edebileceği; RUSTFLAGS içinde boşluklu yol olması gibi genel Rust sınırları geçerli — bu ortamda yok.)
- Binary adı `os.name == "nt"` ise `sable.exe`, değilse `sable`; `target_dir/release/<ad>` yolu doğru. Dosya yoksa `SystemExit`; SHA-256'lar farklıysa stderr'e "FAILED" yazıp `return 1`; eşitse "OK" ve `return 0`. Alt süreç hatası `check=True` ile `CalledProcessError` → nonzero çıkış. Hata dönüşü doğru.
- `target/repro-a` ve `target/repro-b` için `git check-ignore -v` → `.gitignore:1:/target/`; kapsam içinde.

**Çalıştırma.** İlk düz çağrı `python scripts/check_reproducible.py --offline` bu kabukta **exit 1** verdi: `error calling dlltool 'dlltool.exe': program not found` (getrandom/windows-sys derlenirken). Bu, `build.ps1`'in yaptığı ortam hazırlığının script'te olmamasından kaynaklanıyor. `scripts/build.ps1`'deki gibi `PATH`'e `.tools\bin` ve Android NDK LLVM bin'i (`llvm-dlltool.exe`), `TEMP/TMP=target\tmp` eklendiğinde script **exit 0** verdi (25,9 s). Sonuç:

```text
target\repro-a\release\sable.exe  sha256=daf93e73301c5a5972dec98c230880c32737c4ed1ba539b3813318832df63ac8  bytes=1347072
target\repro-b\release\sable.exe  sha256=daf93e73301c5a5972dec98c230880c32737c4ed1ba539b3813318832df63ac8  bytes=1347072
reproducibility check OK: two release builds are byte-identical
```

Hash ve boyut, verilen yerel sonuçla birebir aynı. **Düşük önemli araç/belge bulgusu:** README `:129` ve release notes `:20-23` komutu doğrudan `python scripts/check_reproducible.py` olarak veriyor; bu Windows GNU ortamında dlltool/NDK PATH'i ve TEMP ayarı olmadan komut çalışmıyor. Script'in bu ortam için kendi PATH/TEMP hazırlığını yapması (build.ps1 mantığını devralması) ya da README/release notes'a önkoşulun açıkça yazılması gerekir. CI Ubuntu olduğundan bu sorundan etkilenmez.

### 3.2 CI işleri

`ci.yml:84-96` `reproducible` job'ı: `actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2`, `python3 scripts/check_reproducible.py` — doğru; script `--offline` olmadan çalışır (CI'da ağ var), `--locked` içeride. CI'da henüz koşulmadı; bu ortamda GitHub Actions gözlemlenmedi. Cache, script'in sildiği `target/repro-*` dışındaki cargo/target parçalarını hızlandırabilir; iki build yine ayrı temiz dizinlerde.

Toplam **4 CI job'ı** var: `test` (fmt, clippy, üretim testleri, doküman, lab, release build, SBOM üret/diff/upload), `audit` (`rustsec/audit-check@v2.0.0`, yalnız bu job'da `checks: write`), `deny` (`EmbarkStudios/cargo-deny-action@v2.1.5`, `command: check`, **`rust-version: "1.87"`** eklenmiş — v0.5'teki MSRV riski giderilmiş) ve `reproducible`. Üst düzey izin `contents: read`; yeterli. `deny.toml` bu yeni işlerle çatışmıyor: `cargo deny check` exit 0, yalnız 12 `duplicate` uyarısı (block-buffer, cpufeatures, crypto-common, digest, getrandom, hybrid-array, keccak, rand_core, sha2, syn, windows-link, windows-sys). Önceki `license-not-encountered` uyarısı kalkmış (Unlicense allow-list'ten çıkarılmış).

## 4. SBOM, sürüm ve belgeler

### 4.1 SBOM ve lock

`Cargo.toml:3`, kök `Cargo.lock`, `fuzz/Cargo.lock` → `sable 0.6.0-alpha.1`; lock farkları yalnız sürüm satırı (`--locked` metadata kök ve fuzz için exit 0). Yeni normal/dev bağımlılık yok; release notes `:66-67` doğru. `sbom.cdx.json`: `bomFormat=CycloneDX`, `specVersion=1.5`, kök `pkg:cargo/sable@0.6.0-alpha.1`, **139 bileşen / 140 node**, 263 kenar, 0 sarkan, 140/140 erişilebilir, 139/139 lisans ifadesi; `region 4.0.2`, `mach2 0.7.0`, `dudect-bencher 0.7.0` yerinde; `serialNumber=urn:uuid:88c61655-e42d-502a-884e-39e30e281eb6`, `metadata.timestamp` yok. Resmi CycloneDX 1.5 şeması + jsonschema 4.26.0 → **0 hata**. Script iki kez geçici dosyaya üretildi; commit'li dosyayla üçü bayt-özdeş: SHA-256 `f5fe81ff4d0030caf8ca5cb1a2a8b9559a4dd6dd6fbfbd8573fcf8d3f517d726`. CI'daki SBOM üretim/diff/upload adımları korunmuş.

### 4.2 Belgeler, sayılar ve bağlantılar

README(.tr), SECURITY(.en), ARCHITECTURE(.en), THREAT_MODEL(.en), ROADMAP(.en), CHANGELOG(.en) ve v0.6 sürüm notları(.en): sürüm **0.6.0-alpha.1**, test **34 Windows / 35 Unix (değişmedi)**, **115 ACVP**, **14 lab**, **139/140 SBOM**, dört fuzz hedefi (`inspect`, `decrypt`, `public_keys`, `identity`) ve `reproducible` işi tutarlı. Release notes'taki "1.347.072 bayt", "iki release derlemesi bayt-özdeş", "yeni normal/dev bağımlılık yok", "test sayısı değişmedi" iddialarının tamamı doğrulandı. v0.5 sürüm notları ve v0.5 doğrulama raporları bu turda değiştirilmemiş (git status temiz).

**İnceleme başında:** 68 `.md` = **34 tam çift**, 68/68 dil değiştirici doğru; 416 göreli bağlantıda 4 eksik vardı: v0.6 sürüm notlarından TR rapora 2 (`RELEASE_NOTES_v0.6.0-alpha.1.md:57,99`) ve EN rapora 2 (`RELEASE_NOTES_v0.6.0-alpha.1.en.md:54,96`). Bu TR raporu oluşturulunca TR hedefleri çözüldü. **Son durum: 69 `.md`, 34 tam çift + 1 karşılıksız TR raporu, 416 göreli bağlantı, 2 eksik** — `RELEASE_NOTES_v0.6.0-alpha.1.en.md:54,96` içindeki `lab/docs/research/independent-verification-v0.6.en.md` hedefi yok. Yalnızca TR dosyası oluşturma kısıtı nedeniyle EN rapor eklenmedi; yayından önce EN karşılık (dil değiştiricisiyle) eklenmeli, ardından bu TR rapora da İngilizce dil değiştiricisi konmalıdır (o zaman 70 `.md`/35 çift olur). Bu rapor öncesi 68 `.md`/34 çift sayısı, beklenen "68 md/416 link" ile uyumluydu; rapor sonrası 2 yerine yalnız EN raporunun iki bağlantısı eksik kaldı. Yanlış dile giden link taramasında kalan adaylar yalnız sürüm notlarındaki kasıtlı iki dilli bağlantı listeleri (ör. README.md / README.tr.md birlikte); gerçek bir yanlış-dil bağlantısı yok.

## 5. Bulgular (önem sırasıyla)

1. **[Düşük-orta — yayın öncesi] EN v0.6 doğrulama raporu eksik.** `RELEASE_NOTES_v0.6.0-alpha.1.en.md:54,96` → `lab/docs/research/independent-verification-v0.6.en.md` kırık; son durum 69 md, 34 tam çift + 1 karşılıksız TR raporu, 416 göreli bağlantıda 2 eksik. EN rapor switcher'la eklenmeli, sonra TR rapora EN dil değiştiricisi konmalı.
2. **[Düşük — araç/belge] `check_reproducible.py` Windows GNU ortam önkoşulunu kendi kurmuyor.** Düz `python scripts/check_reproducible.py --offline` bu kabukta `dlltool.exe: program not found` ile exit 1 verdi; `build.ps1` benzeri PATH (`.tools\bin` + NDK LLVM) ve `TEMP/TMP=target\tmp` ile exit 0 ve beklenen hash alındı. README `:129-131` ve release notes `:20-23` komutu doğrudan veriyor; önkoşul notu eklenmeli veya script `build.ps1`'in ortam hazırlığını yapmalı. CI Ubuntu etkilenmez.
3. **[Düşük — test kapsamı] Yeni `inspect_identity_header` için doğrudan test yok.** Davranışı kod incelemesiyle doğruladım; kısa başlık, fazla bayt, geçersiz sihir/sürüm/KDF/AEAD, parametre sınırları ve `inspect_identity_file` eşdeğerliği için birim/entegrasyon testi eklenmeli. Fuzz hedefi yalnız panik olmamasını sınar, doğru hata/dönüşü assert etmez. İsteğe bağlı: yeni API'yi `src/lib.rs:52-54` kök re-export listesine eklemek.
4. **[Düşük — kapsam notu] Reprodüksiyon kontrolü aynı ortamla sınırlı:** iki build aynı toolchain, `CARGO_HOME`, ortam değişkenleri ve kaynak ağacıyla; farklı makine/OS/derleyici arasında garanti yok. Belgeler bunu doğru söylüyor; yine de "tekrarlanabilir derleme yok" cümlesi ROADMAP'ın eski v0.3 bölümünde tarihsel kalmış, güncel bölüm kontrollü kontrolü anlatıyor. CI `reproducible` işi bu ortamda henüz koşulmadı.

**Kalan riskler:** ALPHA ve bağımsız denetim yok; reproducible kontrolü kontrollü/aynı ortam, imzalı sürüm yok; fuzz hedefleri yalnız `cargo check` ile derlendi, libFuzzer smoke burada çalıştırılmadı, kapsamlı fuzzing kampanyası yok; yeni parser header-only'dir, dosyanın toplam uzunluğunu/AEAD'ini doğrulamaz (tasarım gereği; adı ve doc'u bunu söylüyor); `inspect_identity_file` davranışı değişmedi; cargo-deny yalnız duplicate'leri uyarır; bellek kilitleme/timing yan kanal sınırları v0.5'teki gibidir; Unix'e özel izin testi bu Windows makinede koşulmadı (Linux hedefi `cargo check` ile doğrulandı); SL-128 laboratuvarı deneyseldir.

**Sonuç:** v0.6'nın iki odağı da doğrulandı: `inspect_identity_header` doğru ve güvenli bir header-only parser; reproducible script gerçekten iki ayrı temiz hedef dizininde iki release build yapıp bayt-özdeş sonuç (`daf93e73…`, 1.347.072 bayt) veriyor; fuzz `identity` hedefi dâhil dört hedef `cargo check` ile derleniyor; SBOM/şema/determinizm ve sürüm belgeleri tutarlı. Kritik/orta-yüksek kod hatası yok. Kalan önemli iş EN v0.6 raporunun eklenmesidir; diğerleri düşük önemli araç/belge/test kapsamı iyileştirmeleridir.

---

## Addendum — düzeltme doğrulaması (2026-12-20, 14:38–14:40 +03:00)

**Durum:** `main`, `HEAD = 89f30c9`; düzeltmeler commit edilmemiş çalışma ağacında. Bu addendum'da yalnızca bu rapor dosyası değiştirildi. Yukarıdaki ilk-tur bölümleri ilk inceleme anını kaydeder; güncel durum aşağıdaki gibidir.

| Önceki bulgu | Son hâlin doğrulaması | Sonuç |
|---|---|---|
| §3.1 Reprodüksiyon komutu Windows GNU'da dlltool/TEMP önkoşulu istiyordu | `scripts/check_reproducible.py:43-49` Windows'ta (`os.name == "nt"`) `pwsh`/`powershell -NoProfile -File scripts/build.ps1` üzerinden `cargo build --release --locked --target-dir ... [--offline]` çalıştırıyor; build.ps1 dlltool/NDK PATH'ini ve TEMP'i kendi hazırlıyor. `dlltool` varsayılan PATH'te yokken ve `TEMP=D:\Temp` iken düz `python scripts/check_reproducible.py --offline` **exit 0** (27,8 s); iki çıktı da `daf93e73301c5a5972dec98c230880c32737c4ed1ba539b3813318832df63ac8` hash'i ve **1.347.072 bayt** ile bayt-özdeş. Linux CI yolu (`os.name != "nt"`) doğrudan cargo olarak kalmış; RUSTFLAGS/SOURCE_DATE_EPOCH env'i alt sürece aktarılıyor. | **PASS** |
| §5.3 Yeni parser için doğrudan test yoktu | `src/identity.rs` testlerine `inspect_identity_header_validates_structure_without_decrypting` eklendi: geçerli v2 başlık ve dönüş alanları, 123 fazla baytın yok sayılması, 49 baytlık kısa girdi (`Format`), bozuk sihir (`Format`), sürüm 99 / bozuk KDF / bozuk AEAD (`Unsupported`), `m_cost=0` (`Format`). Yalnız bu test çalıştırıldı: **1 passed, 0 failed**, 10 test filtrelendi → toplam birim testi **11**. | **PASS** |
| §4.2 Test sayısı/ belge tutarlılığı | README.md/README.tr.md, docs/ARCHITECTURE(.en), CHANGELOG(.en), RELEASE_NOTES v0.6(.en) ve ROADMAP'ın yeni v0.6 bölümü artık **Windows 35, Unix 36, 11 birim** diyor; eski v0.5 bölümlerindeki 34/35 tarihsel olarak kaldı. Testlerin tamamı yeniden koşulmadı (talep üzerine); önceki 34/34 + yeni birim testinin geçmesi 35/36 sayısıyla uyumlu. | **PASS** |
| §5.1 EN v0.6 raporu ve dil değiştiricisi eksikti | TR rapora İngilizce rapora giden dil değiştiricisi eklenmiş; `independent-verification-v0.6.en.md` bu inceleme sırasında (14:39:15) oluştu ve TR rapora geri bağlanıyor. Son link taraması: **70 `.md`, 35 tam çift, 70/70 dil değiştirici, 418 göreli bağlantı, 0 eksik**. EN release notes'un rapor bağlantıları çözülüyor. | **PASS** |

**Kalan durum:** İlk turdaki düşük bulguların tamamı kapatıldı; yeni sorun bulunmadı. İsteğe bağlı küçük not: `inspect_identity_header` hâlâ `src/lib.rs:52-54` kök re-export listesinde değil (modül yoluyla erişilebilir; işlevsel eksik değil). Değişmeyen sınırlar: reproduksiyon kontrollü/aynı ortam kontrolüdür, CI `reproducible` işi burada gözlemlenmedi; fuzz hedefleri yalnız `cargo check` ile derlendi, libFuzzer smoke burada çalıştırılmadı; testlerin/ACVP'nin/SBOM'un varlığı güvenlik kanıtı değildir ve alpha üretimde kullanılmamalıdır.
