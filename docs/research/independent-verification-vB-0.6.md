# Sable vB-0.6 Beta (Bloo) — Bağımsız Doğrulama Raporu

> **Türkçe** | [English](independent-verification-vB-0.6.en.md)

- **Tarih:** 2026-12-21, 00:30–00:35 (+03:00)
- **Ana depo:** `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = ba7292659b158981144e0f92f6c45ccefed8bdcf` (`release prep: Sable vB-0.6 Beta (Bloo) - SBOM validation, release packaging/checksums, audit fixes`); çalışma ağacı commit anında temizdi. Commit henüz push/tag edilmedi.
- **Lab deposu:** `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = c2a45588019ebc9cff26ce2869e4818b7a07ffed` (`vB-0.6 Beta (Bloo) - reduced-round limit regression test and beta notes`); GitHub'a push edilmiş.
- **Kapsam:** Yalnızca bu yeni rapor dosyası oluşturuldu; başka dosya değiştirilmedi. Uzun fuzz/SMT/yan kanal kampanyası yapılmadı; CI koşuları burada gözlemlenemedi. Paketleme çıktıları `target/` altındadır.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Baseline ve çalışma ağacı | PASS | Ana `ba72926`, temiz; Lab `c2a4558`, temiz; vB-0.6 tag/release henüz yok |
| 2 | Kök testleri (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 12 birim + 5 ACVP + 4 CLI + 1 known_answer + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **37/37**, exit 0 |
| 3 | Doküman testleri | **PASS** | `cargo test --doc --offline --locked --quiet`: 1/1, exit 0 |
| 4 | Clippy + fmt | **PASS** | `clippy --all-targets -DenyWarnings` exit 0; `cargo fmt --check` exit 0 |
| 5 | Linux hedefine derleme | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 6 | `cargo deny check` | **PASS** | advisories/bans/licenses/sources ok; yalnız 12 duplicate uyarısı |
| 7 | Test Me smoke | **PASS** | `sable 0.6.0-beta.1` release binary ile **PASS: 43 checks in 0.1s**, exit 0; geçici klasör kalmadı |
| 8 | Reprodüksiyon | **PASS (kontrollü ortam)** | `check_reproducible.py --offline` exit 0; iki build de `a339c26c2fd82369ccaf2ff416f20dbb00066e7949b0e4152ce324984a2207b7`, **1.375.232 bayt** |
| 9 | SBOM deterministik üretim ve sürüm | **PASS** | Commit'li + iki yeni üretim bayt-özdeş SHA-256 `dd31809fcbb032cbdfdadedb312e8430cec5ad483a8d30dc4f90df28e4ad2b85`; kök `sable@0.6.0-beta.1`; 139 bileşen / 140 dependency node; serial `urn:uuid:8e090a4f-a200-5df7-8ca7-d57ee2cb4fb3` |
| 10 | `validate_sbom.py` yapısal + resmi şema | **PASS** | `validate_sbom.py --sbom sbom.cdx.json` exit 0; `--schema target/bom-1.5.schema.json` (jsonschema, CycloneDX 1.5) **0 hata**; kök ad/versiyon, benzersiz bom-ref, tüm node kapsamı, bilinmeyen hedef yok |
| 11 | Metadata / lock / script derleme | **PASS** | Cargo.toml + kök Cargo.lock + fuzz/Cargo.lock → `0.6.0-beta.1`; kök + fuzz `cargo metadata --offline --locked` exit 0; fuzz altı bin (`decrypt, identity, inspect, public_keys, valid_mutations, verify`); `py_compile` beş script exit 0 |
| 12 | `package_release.py` smoke | **PASS** | `--tag ci --binary target/release/sable.exe --target-label windows-x86_64-gnu --output-dir target/release-artifacts-verify`: exit 0; ZIP `sable-ci-windows-x86_64-gnu.zip` 664.524 B, SHA-256 `11e599fbd90ca3a70eb60dd8f1b25ab835e215c578ec7f5f749c8308ad57488e`; ikinci üretim aynı hash |
| 13 | ZIP / manifest / checksum tutarlılığı | **PASS** | `ZipFile.testzip()` → `None`; tüm girdi zamanları `(1980,1,1,0,0,0)`; iki üretim aynı; içerikte `sable.exe`, `sbom.cdx.json`, `RELEASE_MANIFEST.json`, README/SECURITY dosyaları var; manifest binary SHA-256 `e787f12c77d058600649cbc93ab899f4ff589c30fa4d50d955c8dbf610a81a8b`, 1.375.232 B, SBOM `dd3180…`; `SHA256SUMS` üç satırı da Python + PowerShell hash ile doğrulandı (Windows'ta `sha256sum` yok; CI Linux satırı §3.2) |
| 14 | CI YAML ve SBOM/schema adımları | **PASS (statik)** | `ci.yml` geçerli YAML, 5 job; SBOM generate/diff + `validate_sbom.py` yapısal + `jsonschema==4.23.0` + resmi şema fetch + validate + paketleme smoke + `sha256sum -c` var; şema URL'si (tag `1.5`) HTTP 200 döndü; CI koşusu gözlemlenmedi |
| 15 | Windows CI job'ı | **PASS (statik; hedef notu var)** | `windows-test` job'ı `windows-latest`: `cargo test --all-targets --locked`, `cargo test --doc --locked`, release build + `python scripts/test_me.py --binary target/release/sable.exe`; YAML geçerli; hedef/araç zinciri ayrıntısı §4.4 |
| 16 | `--force` düzeltmesi | **PASS (rezidüel notla)** | `src/main.rs:391-448`: yeni çıktı yoksa `persist_noclobber`; `--force` varsa eski çıktı aynı dizinde backup'a `rename`, `tmp.persist(out)`, başarısızlıkta backup'ı geri `rename`. Eski `remove_file(out)` persist öncesi silme yolu kalkmış. `tests/cli.rs:269-303` force'suz koruma + force ile yazma testleri 4 CLI testi içinde geçti |
| 17 | Ana link/dil kontrolü (rapor öncesi) | **PASS/FAIL (beklenen)** | **68 `.md`**, 34 tam çift, 68/68 switcher, **730 göreli bağlantı**, **8 eksik** — hepsi henüz yazılmamış vB-0.6 doğrulama raporu: README EN/TR (2) + vB-0.6 TR/EN notları (6) |
| 18 | Bu rapor sonrası ana linkler | **FAIL (düşük-orta, yayın öncesi)** | **69 `.md`**, 34 tam çift + 1 karşılıksız TR raporu; 730 göreli bağlantı, kalan **4 eksik**: `README.md:184` EN rapor, `release-notes/RELEASE_NOTES_vB-0.6-beta.en.md:46,83,135` EN rapor |
| 19 | Release-notes ve indeksler | **PASS** | Ana `release-notes/` **32 dosya** = 30 not (15 sürüm × TR/EN) + 2 indeks; indeks **15 satır**; Lab `release-notes/` **14 dosya** = 12 not (6 beta × TR/EN) + 2 indeks; indeks **6 satır**; taşınmış eski notların link bütünlüğü korunmuş |
| 20 | Sürüm/adlandırma/belge tutarlılığı | **PASS (küçük belge bulguları §4.3, §4.5)** | **Bloo** (*Foster's Home for Imaginary Friends*) gerçek/popüler CN karakteri; README(.tr) vB-0.6, 17 Lab testi, release-notes linki, release process linki, release names; CHANGELOG `[vB-0.6 Beta] (Bloo)`; SECURITY/ARCHITECTURE/THREAT_MODEL güncel; ROADMAP vB-0.6 satırı + Tamamlananlar + Ongoing; v0.1–v0.9 + vB-0.1–vB-0.5 adları korunmuş; 37/38 Rust, 12 birim, 43 Test Me, 17 Lab tutarlı |
| 21 | Görseller | **PASS (bir düşük notla §4.6)** | `docs/assets/test-summary-vB-0.6.{en,tr}.png`, `fuzz-targets-vB-0.6.{en,tr}.png` var ve README'de bağlı; test özeti görseli **17/17 Lab**, 37/38, 43, 115, **1.375.232 B** gösteriyor (ölçümle uyumlu); `sable-container-v2` vB-0.6 için güncel |
| 22 | GitHub release gövdeleri | **PASS (yayın henüz yok)** | Ana repoda **14 release** (v0.1–v0.9 + vB-0.1–vB-0.5), 14 gövde güncel TR notlarla birebir; vB-0.6 release'i yok, asset yok; Lab'da vB-0.1–vB-0.5 beş beta yayını var |
| 23 | Lab vB-0.6 | **PASS** | `sl128` **0.2.2**; **7 kütüphane + 10 entegrasyon = 17/17**; Python **9/9**; fmt/clippy exit 0; link **70 md / 244 göreli link / 0 eksik**; `reduced_decrypt_rejects_more_than_rounds` `#[should_panic]` ile `rounds > ROUNDS` sınırını sınıyor; README(.en) vB-0.6 (Bloo), 17 test, release-notes linki doğru; commit public/pushed |
| 24 | Yeni kod `--force` CLI davranışı | **PASS** | 37/37 testinin 4 CLI testi; `tests/cli.rs:269-303` force'suz mevcut çıktı korunması, `--force` ile yazma; mevcut normal akış etkilenmemiş. Backup restore başarısızlık yolu için otomatik hata enjeksiyonu testi yok |

## 2. Tedarik zinciri ve paketleme incelemesi

### 2.1 `validate_sbom.py`

`validate_sbom.py` bağımsız olarak `Cargo.toml`'daki `version` alanını okuyup SBOM kökünün adı/versiyonu/purl'ü ile karşılaştırıyor; `bomFormat=CycloneDX`, `specVersion=1.5`, root type=application, root bom-ref/components ayrımı, benzersiz bom-ref, her bileşen için dependency düğümü, dependency hedeflerinin bilinen ref olması ve tüm düğümlerin kapsanmasını denetliyor. `--schema` verilince `jsonschema.Draft7Validator` ile resmi şemayı uyguluyor. Yerel:

- `python scripts/validate_sbom.py --sbom sbom.cdx.json` → `SBOM validation OK: sable@0.6.0-beta.1, 139 components, 140 dependency nodes`, exit 0.
- `python scripts/validate_sbom.py --sbom sbom.cdx.json --schema target/bom-1.5.schema.json` → aynı + şema **0 hata**, exit 0.

Bu yapısal kontrollerin doğru olduğunu ve mevcut SBOM'un şemaya uyduğunu doğruladım. Script, `--schema` verilmediği zaman yalnız yapısal kontrolleri yapar (dokümanı doğru); CI her ikisini de çalıştırıyor. `validate_sbom.py` Cargo.lock dependency grafiğini bağımsız yeniden türetmiyor; ancak CI'daki `generate_sbom.py` çıktısının commit'li dosyayla diff'i bu boşluğu kapatıyor. Bunu bir hata değil, tasarım sınırı olarak not ediyorum.

### 2.2 `package_release.py` ve checksum doğruluğu

Smoke komutunu çalıştırdım:

```text
python scripts/package_release.py --tag ci --binary target/release/sable.exe --target-label windows-x86_64-gnu --output-dir target/release-artifacts-verify
```

Sonuç: exit 0; `sable-ci-windows-x86_64-gnu.zip`, `RELEASE_MANIFEST.json`, `sbom.cdx.json`, `SHA256SUMS` üretildi. ZIP `testzip()` → `None`; içerikler `README.md`, `README.tr.md`, `RELEASE_MANIFEST.json`, `SECURITY.en.md`, `SECURITY.md`, `sable.exe`, `sbom.cdx.json` (sıralı); tüm ZIP girdileri sabit `(1980,1,1,0,0,0)` tarihinde. İkinci üretim aynı SHA-256'yı verdi: arşiv `11e599fbd90ca3a70eb60dd8f1b25ab835e215c578ec7f5f749c8308ad57488e`, manifest `791ce7433729021759255b89439dc3e702dd2cf781f5fbd49fa65fd47ffcf689`, SBOM `dd31809f…`; ZIP içindeki binary/SBOM/manifest hash'leri hedef girdilerle eşleşti. Manifest: `tag=ci`, `cargo_version=0.6.0-beta.1`, `git_commit=ba72926…`, `tag_commit_verified=false`, binary `e787f12c…` / **1.375.232 B**, SBOM `dd3180…`, rustc `1.100.0 (0ef1bc386 2026-11-09)`. `SHA256SUMS`'daki arşiv/SBOM/manifest satırlarının tamamı Python `hashlib` ve PowerShell `Get-FileHash` ile doğrulandı (Windows'ta `sha256sum` yok; CI Linux job'unda `sha256sum -c SHA256SUMS` var). **Paketleme/checksum mekaniği doğru çalışıyor.**

### 2.3 CI ve SBOM şema doğrulaması

`.github/workflows/ci.yml` geçerli YAML, 5 job (`test`, `audit`, `windows-test`, `deny`, `reproducible`). `test` job'unda SBOM üretimi → commit diff → `validate_sbom.py --sbom sbom.cdx.json` → `pip install jsonschema==4.23.0` → resmi CycloneDX tag `1.5` şemasını `/tmp/bom-1.5.schema.json`'a fetch → `--schema` validate → `package_release.py --tag ci ...` → `sha256sum -c SHA256SUMS` sırası var. Şema URL'si `https://raw.githubusercontent.com/CycloneDX/specification/1.5/schema/bom-1.5.schema.json` HTTP **200** döndü. `windows-test` job'ı `windows-latest` üzerinde `cargo test --all-targets --locked`, `cargo test --doc --locked`, release build + Test Me smoke çalıştırıyor. CI koşuları commit henüz push edilmediği için burada gözlemlenmedi; statik olarak YAML/komutlar geçerli.

**Not:** `windows-test` job'ı varsayılan `windows-latest` MSVC araç zincirini kullanıyor (`dtolnay/rust-toolchain@stable` hedef pinlemiyor); yerel doğrulama ve release artefaktı `windows-x86_64-gnu`/`build.ps1` ile. Bu job Windows testlerini MSVC'de kapsar, fakat GNU release binary'sinin Windows CI'da tam eşdeğerini çalıştırmaz. Hedefi `x86_64-pc-windows-gnu` olarak pinlemek veya MSVC/GNU kapsamını açıkça yazmak gerekir.

### 2.4 `docs/RELEASE_PROCESS.md/.en.md`

İki dilde aynı yapı: sürüm kimliği/tag/Cargo eşlemesi, temiz ağaç ve tag-commit zorunluluğu, doğrulama komutları, SBOM yapısal/şema doğrulaması, paketleme çıktıları, GitHub release'e ekleme adımları, `SHA256SUMS`'ın imzalı olmadığı, yalnız Windows GNU artefaktı kapsamı ve kod imzası/SLSA/build provenance/bağımsız yeniden derleme/dış denetim **yoktur** sınırı doğru yazılıyor. Bu belge, gerçek scriptlerin kapsamıyla temel olarak uyumlu; tek fark, aşağıdaki §4.1 belge metninin vB-0.6 GitHub varlıklarını "eklenmiş" gibi anlatmasıdır.

## 3. Denetim kapanışları (`project-audit-pre-vB-0.6`)

| Önceki bulgu | vB-0.6 durumu | Kanıt / not |
|---|---|---|
| **#16 ORTA — release artefaktı/checksum/provenance/imza yok** | **Kısmi — hazırlık tamam, asset yayını bekliyor** | `package_release.py` çalışıyor; CI paketleme + sha256sum smoke var; `RELEASE_PROCESS` var. Ancak GitHub'da vB-0.6 release'i/asset'i henüz yok, ana 14 eski release'in assetleri de 0. Kod imzası/SLSA yok (belgeler doğru söylüyor). |
| **#17 ORTA — CI'da SBOM şema doğrulaması yok** | **Kapandı (statik)** | `ci.yml:50-64`: `validate_sbom.py` yapısal + `jsonschema==4.23.0` + resmi şema fetch/validate; yerel şema doğrulaması 0 hata. CI koşusu gözlemlenmedi. |
| **#18 DÜŞÜK-ORTA — Windows CI yok** | **Kapandı (hedef notuyla)** | `ci.yml:93-113` `windows-test` job'ı eklendi; komutlar geçerli YAML. Job'un varsayılan MSVC olması, Windows GNU release hedefiyle birebir aynı değil (§4.4). |
| **#20 DÜŞÜK — README fuzz linki `ci.yml`'ye gidiyor** | **Kapandı** | `README.md:151-154` ve `README.tr.md:151-155` artık `.github/workflows/fuzz.yml`'ye bağlanıyor. |
| **#21 DÜŞÜK — ROADMAP eski "Devam eden vB-0.5" ve eksik `valid_mutations`** | **Kısmen kapandı** | Başlık/sürüm vB-0.6'ya güncellendi, fakat `docs/ROADMAP.md:268-282` / `.en.md:274-288` Ongoing 3. madde hâlâ yalnız `inspect, decrypt, public_keys, identity, verify` diyor; `valid_mutations` eksik. |
| **#22 DÜŞÜK-ORTA — `--force` delete-before-persist veri kaybı** | **Kapandı (rezidüel notla)** | `src/main.rs:391-448`: `persist_noclobber`, aynı dizinde backup `rename`, hata halinde restore; eski `remove_file(out)` yolu kalkmış. `tests/cli.rs` 4 CLI testi (force'suz/force'lu) geçti. `Ok` sonrası `let _ = fs::remove_file(&backup)` temizlik hatasını yutuyor; ayrıca kalıcı hata enjeksiyonu testi yok (§4.5). |
| **#19 DÜŞÜK — action'lar commit SHA'sına pinli değil; cargo-fuzz sürümü sabit değil** | **Açık / bilinen risk** | `ci.yml`, `fuzz.yml` hâlâ `@v4`, `@stable`, `@v2`, `@v2.1.5` gibi tag'lerle; `fuzz.yml:29` `cargo install cargo-fuzz --locked` sürüm pinlemiyor. Kapatılmadı; vB-0.6 kapsamında kabul edilen açık risk. |
| **#26 DÜŞÜK — lisans seçilmemiş** | **Açık / bilinen risk** | `README.md` “No license has been selected yet / all rights reserved”; `Cargo.toml`'da `license` yok; `LICENSE` dosyası yok. Kapatılmadı; v1.0 öncesi karar. |

## 4. Bulgular (önem sırasıyla)

### 4.1 DÜŞÜK-ORTA — `package_release.py` temiz ağaç/tag doğrulaması fail-open

- `scripts/package_release.py:72` `git status --porcelain --untracked-files=no` kullanıyor: **untracked** dosyalar tümüyle görmezden geliniyor. Oysa RELEASE_PROCESS “çalışma ağacı temiz olmalı” diyor; untracked bir `build.rs`/kaynak dosyası build'i etkileyebilir ve manifest yine `git_commit` alanıyla o commit'i göstermiş olur. `--allow-dirty` da manifestte bir `dirty`/`allow_dirty` alanı bırakmıyor.
- `scripts/package_release.py:76-78`: tag yoksa hata verilmiyor; `tag_commit` boş kalıyor ve paketleme devam edip manifestte yalnızca `"tag_commit_verified": false` yazılıyor (`:106`). Gerçek sürüm adıyla denedim: `--tag vB-0.6-beta` (bu commit'te böyle bir tag yokken) komut **exit 0** verdi, `tag=vB-0.6-beta`, `tag_commit_verified=False` oldu. `--tag ci` smoke'u için bu bilinçli tolere edilebilir; fakat final release paketleme adımı tag yokken durdurulmalı (ayrı `--allow-untagged`/`--smoke` modu veya release komutunda tag zorunluluğu).
- `scripts/package_release.py:81-84`: tag/version eşlemesi yalnız `vB-0\.(\d+)-beta` deseninde uygulanıyor; `ci` veya başka serbest etiketler sürümden bağımsız kabul ediliyor; `archive_name` (`:93`) tag/target-label'ı sanitize etmiyor. CLI-yerel bir araç için önemli bir güvenlik açığı değil, ama otomasyonda tag/hedef beyaz listesi ve dosya adı doğrulaması eklenmeli.

**Etki:** paketleme/checksum mekaniği doğru; açık, manifestin iddia ettiği commit/tag güvencesiyle ilgilidir (tedarik zinciri provenance). **Öneri:** final release modunda tag varlığını ve `tag_commit==HEAD`'i zorunlu kıl; `git status --porcelain` (untracked dahil) veya en azından `--untracked-files=all` kullan; manifeste `dirty` ve `allow_dirty` alanı ekleyerek dirty build'i açıkça işaretle. `--tag ci` istisnası ayrı ve açık bir `--smoke` bayrağına bağlanmalı.

### 4.2 DÜŞÜK-ORTA — vB-0.6 GitHub assetleri "eklendi" diye anlatılıyor, henüz yok

`docs/ROADMAP.md:254-256` “**GitHub varlıkları:** vB-0.6 sürümüne ... eklendi” diyor; `.en.md:261-263` “the vB-0.6 release includes ...”; `release-notes/RELEASE_NOTES_vB-0.6-beta.md:31-35` “vB-0.6 GitHub sürümüne eklenen varlıklar” ve `.en.md:32-36` “Assets attached to the vB-0.6 GitHub release” diyor. Bu denetim anında GitHub'da vB-0.6 release'i **yok**; ana repodaki 14 release'in (v0.1–vB-0.5) hiçbirinde asset yok. Paketleme altyapısı hazırdır; gerçek yayın adımı bu doğrulamadan sonra yapılacak. Metinler yayın anında eklenecek şekilde “hazır/paketlendi” veya koşullu “yayınlandığında eklenecek” olmalı; asset'ler gerçekten yüklendikten sonra doğrulanıp “eklendi”ye çevrilmeli. Bu, #16'nın kapanışının belge tarafında sloganlaşmaması için önemli bir yayın sırası düzeltmesidir.

### 4.3 DÜŞÜK — #21 tam kapanmadı: Ongoing ROADMAP hâlâ `valid_mutations`'ı saymıyor

`docs/ROADMAP.md:268-282` (EN `:274-288`) başlık vB-0.6'ya güncellenmiş, ancak 3. madde fuzz hedeflerini hâlâ `inspect, decrypt, public_keys, identity, verify` olarak sayıyor. vB-0.5'te eklenen ve vB-0.6'da altı hedef olarak belgelenen `valid_mutations` bu güncel “Devam eden” listesinde yok. README/ARCHITECTURE/TEST_ME ve release notları altı hedefi doğru sayıyor; yalnız ROADMAP Ongoing listesi eksik. `valid_mutations` eklenmeli veya bu bölüm “tamamlananlar”a taşınmalıdır.

### 4.4 DÜŞÜK — Windows CI job'ı MSVC, release artefaktı Windows GNU

`ci.yml:93-113` `windows-latest` üzerinde varsayılan `dtolnay/rust-toolchain@stable` kullanıyor; GitHub `windows-latest` varsayılan host hedefi `x86_64-pc-windows-msvc`'tir. Yerel doğrulama ve `package_release.py` artefaktı `windows-x86_64-gnu` (MinGW, `build.ps1`) hedefidir. Job komutları Windows testlerini MSVC'de koşturacaksa değerlidir, ama GNU binary'sinin aynı Windows CI ortamında doğrulandığını göstermez. Hedefi `x86_64-pc-windows-gnu` ile pinlemek veya iki hedefi ayrı job/açık matrisle belirtmek önerilir. CI koşusu burada gözlemlenmediği için bu statik bir kapsam notudur.

### 4.5 DÜŞÜK — `--force` yedeği: temel veri kaybı yolu kapandı, temizlik hatası yutuluyor

`src/main.rs:391-448` artık `persist_noclobber` + `rename(out, backup)` + `tmp.persist(out)` + hata halinde `rename(backup, out)` kullanıyor; eski çıktı persist başarısız olmadan silinmiyor, bu nedenle önceki bulgunun ana veri kaybı penceresi kapanmıştır. `tests/cli.rs:269-303` force'suz korumayı ve `--force` ile başarılı yazmayı test ediyor; 37/37 testi geçti. Kalan düşük notlar:

- Başarılı persist sonrası `let _ = fs::remove_file(&backup)` (`main.rs:434`) backup silme hatasını yutuyor; silme başarısız olursa eski çıktı (ör. decrypt'te eski düz metin) `.ad.sable-backup-<pid>-0` gizli dosyasında kalabilir. Bu, `--force` ile eski içeriği kaybetmeyi bekleyen kullanıcı için artık bir yedek sızıntısıdır; hata raporlanmalı veya en azından uyarı verilmeli.
- Restore başarısız olursa hata mesajı backup yolunu bildiriyor (`main.rs:442-447`), bu iyi; ancak persist/restore hata yollarını gerçekten tetikleyen otomatik test yok. PowerShell/Windows'ta dosya kilidi altında `--force` davranışı ayrıca test edilmeli.

Temel `--force` bulgusu **kapandı**; bu maddeler düşük önemli rezidüel dayanıklılık notudur.

### 4.6 DÜŞÜK — Test özeti görseli beklenen sonucu “CI results / 0 broken links” olarak gösteriyor

`docs/assets/test-summary-vB-0.6.en.png` (ve TR karşılığı) “RELEASE GATES / vB-0.6 · CI results” başlığı altında `links — 0 broken relative links` ve birçok `PASS` gösteriyor. Ancak commit `ba72926` anında GitHub'da CI koşusu yok/commit push edilmemiş; doğrulama raporları henüz olmadığı için ana link taraması **8 eksik** veriyordu (README EN/TR + vB-0.6 TR/EN release notları; `README.md:184` ve `README.tr.md:186`). Bu rapor eklendikten sonra bile EN raporu olmadığı için 4 eksik kalıyor. Görsel bir “hedef/snapshot” ise de şu an gerçek durumla birebir değil; yayın öncesi CI yeşil ve her iki rapor eklendikten sonra güncellenmeli veya “expected CI gates” olarak etiketlenmeli. Görseldeki test/binary sayıları (17/17, 37/38, 43, 115, 1.375.232 B) ise ölçümlerle doğru.

## 5. Diğer gözlemler ve doğrulananlar

- `validate_sbom.py` yapısal kontrollerine ek olarak resmi şemayı da `--schema` ile uyguluyor; CI'daki jsonschema sürümü `4.23.0` makul bir sürümdür ve yerel kurulu jsonschema ile aynı SBOM 0 hata verdi. CI'nın ağdan çektiği şema URL'si HTTP 200; CI'da aşamayı ayrıca koşturmak yine de gereklidir.
- `package_release.py` `--tag ci` smoke'unda ZIP/manifest/SHA256SUMS tutarlı; sabit zaman damgalı iki üretim aynı hash'i verdi. Linux CI'daki `sha256sum -c SHA256SUMS` komutu, `SHA256SUMS` satır biçimiyle uyumlu. Windows'ta `sha256sum` bulunmadığından hash'ler Python + PowerShell ile doğrulandı.
- `src/main.rs` `--force` düzeltmesi dışında Rust kütüphane/CLI kodu, Lab, SBOM, bağımlılıklar değişmedi; vB-0.5 doğrulamasındaki 37/38 test sayıları, Test Me 43, LockedKey/secret hijyeni ve diğer bilinen sınırlar geçerlidir.
- `cargo deny check` yalnız duplicate uyarıları verdi; `deny.toml` wildcard/unknown-registry politikası korunuyor. Yeni normal/dev bağımlılığı yok; metadata --offline --locked geçti.
- Lab vB-0.6: `reduced_decrypt_rejects_more_than_rounds` `#[should_panic(expected = "rounds en fazla ROUNDS olabilir")]` ile `ROUNDS + 1` çağrısını denetliyor; 64 blok × 10 tur eşdeğerlik testi önceki haliyle duruyor. 17/17 test, Python 9/9, fmt/clippy ve link kontrolü geçti; README(.en) vB-0.6 (Bloo), 17 test ve release-notes linki doğru. Lab `sl128` hâlâ deneysel araştırma kodu, güvenlik iddiası yok.
- GitHub API: ana repo 14 release (v0.1–v0.9 + vB-0.1–vB-0.5), tüm gövdeler güncel TR notlarıyla birebir; vB-0.6 release/tag yok; tüm eski release asset sayıları 0. Lab'da vB-0.1–vB-0.5 beş beta yayını var. Bu, vB-0.6'nın henüz yayınlanmadığı sınırıyla tutarlıdır; ancak §4.2'deki “eklendi” metinleriyle çelişir.

## 6. Kalan riskler ve yayın öncesi notlar

- **Kod imzası, imzalı checksum, SLSA/build provenance yoktur.** `SHA256SUMS` yalnız bütünlük kontrolüdür; güvenilir kanaldan alınmalıdır. `RELEASE_MANIFEST.json` Ortam/rustc/commit/hash kaydeder, güvenilir yayıncı kanıtı değildir. Belgeler bunu doğru söylüyor.
- **Gerçek GitHub assetleri henüz yoktur.** Bu doğrulama ve paketleme smoke'u yayın öncesi hazırlığı doğrular; vB-0.6 tag'i push edilip asset'ler yüklendikten sonra asset listesi/checksum'lar ayrıca doğrulanmalıdır.
- **CI koşuları gözlemlenemedi.** YAML, komutlar, şema URL'si ve yerel karşılıkları doğrulandı; Windows job'ı varsayılan MSVC olduğundan Windows GNU release artefaktıyla birebir aynı hedef değildir. CI yeşil olmadan yayın yapılmamalıdır.
- **Bilinen BETA sınırları:** bağımsız dış denetim yok; uzun/coverage-guided fuzz, SMT, yan kanal ve farklı platform matrisi yok; uzun ömürlü `Identity`/signing anahtarları kilitli değil; Argon2id belleği/OS kopyaları/Windows ACL/DPAPI/TPM/HSM kapsam dışı; `LockedKey` yalnız usable payload'ı sıfırlar; `verify` yalnız imza transkriptini doğrular; Lab `sl128` üretim dışıdır.
- **Kapanmayan seçilmiş riskler:** CI action'ları commit SHA'sına pinli değil, `cargo-fuzz` sürümü sabit değil (#19); lisans seçilmedi / `LICENSE` yok (#26). Bunlar vB-0.6'da kapatılmadı; belgelenmiş açık risklerdir.

**Sonuç:** vB-0.6 olumlu doğrulama sonuçları: 37/37 Windows + 1/1 doc, clippy/fmt/Linux check/deny, 43 Test Me, iki build `a339c26c…` / 1.375.232 B, SBOM deterministik `dd3180…` ve 139/140 + şema 0 hata, `validate_sbom.py --schema` exit 0, `package_release.py` smoke arşivi `11e599…` + tüm hash'ler tutarlı, Lab 17/17 + Python 9/9. Denetim kapanışlarından #17 ve #20 kapandı; #16 hazırlık tamam fakat asset yayını bekliyor; #18 eklendi (MSVC hedef notu); #22 temel veri kaybı yolu kapandı (temizlik rezidüel notu); #21 kısmen (ROADMAP Ongoing hâlâ valid_mutations'ı saymıyor); #19/#26 açık. Yayın öncesi en önemli düzeltmeler: **§4.1 package tag/untracked provenance fail-open**, **§4.2 assetlerin gerçekten yüklenmeden “eklendi” denmesi**, **EN vB-0.6 raporunun eklenmesi** ve **§4.3–4.6 düşük belge/CI notlarıdır**. Kritik veya yüksek önemli yeni bir kriptografik/üretim kodu hatası bulmadım.

---

## Addendum — düzeltme doğrulaması (2026-12-21, 00:36 +03:00)

**Durum:** Ana depo `main` hâlâ `HEAD = ba72926`; düzeltmeler commit edilmemiş çalışma ağacında. Lab `c2a4558` değişmedi. Bu addendum'da yalnızca bu rapor dosyası değiştirildi. EN vB-0.6 raporu bu sırada geldi ve TR rapora EN switcher eklendi. Yukarıdaki ilk-tur bölümleri ilk inceleme anını kaydeder; güncel durum aşağıdaki gibidir.

| Önceki bulgu | Son hâlin doğrulaması | Sonuç |
|---|---|---|
| §4.1 — `package_release.py` untracked/tag/dirty fail-open | `scripts/package_release.py:73-80`: `git status --porcelain` artık untracked dâhil; dirty + `--allow-dirty` yoksa hata; tag yoksa `--allow-untagged` olmadan hata; tag varsa HEAD'e eşitliği korunuyor. Manifestte `tag_commit_verified` ve yeni `working_tree_dirty` alanı var. Testler: `--tag ci` (bayraksız) → **exit 1**, "working tree has uncommitted changes"; `--tag ci --allow-dirty` (allow-untagged yok) → **exit 1**, "tag ci does not exist"; `--tag ci --allow-untagged --allow-dirty ...` → **exit 0**, manifest `tag=ci`, `tag_commit_verified=false`, `working_tree_dirty=true`; ZIP `testzip()` temiz, `SHA256SUMS` üç satırı doğru (arşiv `c8e643be…`, manifest `5cfc14c0…`, SBOM `dd3180…`). CI smoke `--allow-untagged` kullanıyor. | **PASS** |
| §4.2 — vB-0.6 assetleri "eklendi" deniyordu | `docs/ROADMAP.md:254-256` / `.en.md:261-263`: "vB-0.6 sürümüyle birlikte ... yüklenecek" / "will include ... when published"; `release-notes/RELEASE_NOTES_vB-0.6-beta.md:31` / `.en.md:32`: "yayınıyla yüklenecek" / "to be attached"; `CHANGELOG.md#turkce:25-26` / `.en.md:24-25`: "yayınla birlikte yüklenecek / when published". Artık gelecek/yayınla birlikte deniyor; GitHub'da vB-0.6 release/asset henüz yok (doğrulama anı: 14 eski release, asset 0). | **PASS (yayın adımı bekliyor)** |
| §4.3 — ROADMAP Ongoing fuzz listesinde `valid_mutations` yoktu | `docs/ROADMAP.md:279-280`: "`inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations`"; `.en.md:285-286` aynı altı hedef. | **PASS** |
| §4.4 — Windows CI hedefi MSVC / artefakt GNU | `ci.yml:93-94`: Windows job'ının MSVC test kapsamı olduğu ve yayın artefaktının ayrı olarak `x86_64-pc-windows-gnu` üretildiği yorumu eklendi; `docs/RELEASE_PROCESS.md:44-47` / `.en.md:45-47` aynı kapsam notu var. CI koşusu hâlâ burada gözlemlenmedi; hedef farkı açıkça belgelendi. | **PASS (belge/CI kapsam notu)** |
| §4.5 — `--force` başarı sonrası backup silme hatası yutuluyordu | `src/main.rs:434-439`: `fs::remove_file(&backup)` hatası artık `eprintln!("UYARI: önceki çıktının geçici yedeği silinemedi ...")` ile stderr'e yazılıyor; işlem başarılı sayılıyor ve kullanıcı dosyayı güvenli silmeye yönlendiriliyor. `build.ps1 test` yeniden **37/37**, clippy `-DenyWarnings` ve fmt exit 0; `tests/cli.rs` force'suz/force'lu testleri geçti. Backup kalmış olabilir; bu artık sessiz değil, açık bir uyarı. | **PASS (rezidüel uyarı davranışı)** |
| §4.1/§2.4 — RELEASE_PROCESS tag/temiz ağaç kuralı eksikti | `docs/RELEASE_PROCESS.md:59-62` / `.en.md:60-63`: tag'in var olup HEAD'i göstermesi ve temiz ağaç varsayılan zorunluluk; CI smoke'unun bilinçli `--allow-untagged` kullandığı; `--allow-dirty`'nin yalnız yerel deneme olduğu ve manifestte `working_tree_dirty: true` görüneceği yazılı. | **PASS** |

**Bağlantı durumu:** `docs/research/independent-verification-vB-0.6.en.md` geldi (00:36); TR raporda EN switcher var. Güncel tarama: **70 `.md`, 35 tam çift, 70/70 switcher, 732 göreli bağlantı, 0 eksik**. Önceki 4 EN rapor eksiği kapandı; yeni kırık bağlantı yok.

**Kalan durum:** İlk turdaki düşük/orta belge ve CI kapsam notları açıklandığı gibi düzeltildi; paketleme provenance kapıları artık fail-closed. Gerçek vB-0.6 tag'i, GitHub release'i ve asset yüklemesi yayın adımında yapılacak; CI koşuları burada gözlemlenmedi. #19 (action commit-SHA pinleme / cargo-fuzz sürümü) ve #26 (lisans) bilinçli açık riskler olarak devam ediyor. Kod imzası/SLSA yok; uzun fuzz/SMT/yan kanal ve diğer BETA sınırları değişmedi.
