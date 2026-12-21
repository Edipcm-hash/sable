# Sable vB-0.9 Beta (Johnny Bravo) — Bağımsız Doğrulama Raporu

> **Türkçe** | [English](independent-verification-vB-0.9.en.md)

- **Tarih:** 2026-12-21, 15:28–15:38 (+03:00)
- **Ana depo:** `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = bd8310470db0f25f3de823fd517274b97b49e271` (`release prep: Sable vB-0.9 Beta (Johnny Bravo) - final beta, action SHA pins and release candidate checklist`); çalışma ağacı temiz, commit henüz push/tag edilmedi.
- **Lab deposu:** `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = 048cbac998633f67bfbec1d85072e4ee4f9fb992`; GitHub `main` aynı SHA, public/pushed.
- **Kapsam:** Yalnızca bu yeni rapor dosyası oluşturuldu; başka dosya değiştirilmedi. Uzun fuzz/SMT/yan kanal kampanyası yapılmadı; CI koşuları burada gözlemlenemedi. vB-0.9 tag/release/assetleri henüz yoktur.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Baseline ve depolar | PASS | Ana `bd83104`, temiz, push/tag yok; Lab `048cbac`, temiz, GitHub `main` aynı; vB-0.9 release yok |
| 2 | vB-0.8 sonrası kapsam (`fdfa8e9..bd83104`) | **PASS** | 32 dosya değişmiş: yalnız CI workflow'ları, CHANGELOG/README/SECURITY/ARCHITECTURE/THREAT_MODEL/ROADMAP/release-notes/RELEASE_CHECKLIST, Cargo sürümü, SBOM, görseller ve `fuzz/Cargo.lock` sürümü. `src/`, `tests/`, `examples/`, `scripts/`, fuzz target kaynakları ve bağımlılık grafiği değişmemiş; “yeni özellik yok” iddiasıyla tutarlı |
| 3 | Kök testleri (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 12 birim + 5 ACVP + 4 CLI + 1 known_answer + 1 json_contract + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **38/38**, exit 0 |
| 4 | Doküman testleri | **PASS** | `cargo test --doc --offline --locked --quiet`: 1/1, exit 0 |
| 5 | Clippy + fmt | **PASS** | `clippy --all-targets -DenyWarnings` exit 0; `cargo fmt --check` exit 0 |
| 6 | Linux hedefi + cargo deny | **PASS** | Linux `cargo check --all-targets --offline` exit 0; `cargo deny check`: advisories/bans/licenses/sources ok, yalnız **12 duplicate** uyarısı |
| 7 | Test Me v2 | **PASS** | `sable 0.9.0-beta.1` release binary ile `Sable Test Me v2 smoke`: **PASS: 43 checks in 0.1s**, exit 0; geçici klasör kalmadı |
| 8 | Reprodüksiyon | **PASS (kontrollü ortam)** | `check_reproducible.py --offline` exit 0; iki build de `cbfbd61ef0005ce957b1f736f742cd3b6b2fd89bee290cd06762397fbc844642`, **1.375.744 bayt** |
| 9 | Sürüm / lock / metadata / bağımlılık | **PASS** | Cargo.toml + kök Cargo.lock + fuzz/Cargo.lock → `0.9.0-beta.1`; kök + fuzz metadata `--offline --locked` exit 0; fuzz altı bin (`decrypt, identity, inspect, public_keys, valid_mutations, verify`); yeni normal/dev bağımlılığı yok |
| 10 | SBOM üretimi ve şeması | **PASS** | Commit'li + yeni üretim bayt-özdeş SHA-256 `a24efe19ba803f8d8dc7359e13d3b2e7b36b627d31ff0780d44d1b56a127b98c`; kök `sable@0.9.0-beta.1`, **139 bileşen / 140 node**; `validate_sbom.py` yapısal + `--schema target/bom-1.5.schema.json` exit 0, 0 hata |
| 11 | Python scriptleri | **PASS** | `python -m py_compile scripts/check_reproducible.py scripts/generate_sbom.py scripts/test_me.py scripts/validate_sbom.py scripts/package_release.py` exit 0 |
| 12 | CI pinleri — kapsam | **PASS** | `ci.yml` 14 + `fuzz.yml` 3 = **17 `uses:` satırı**; tümü 40 hex commit SHA'sına pinli, kalan tag/branch pin yok; YAML'lar geçerli (`test, audit, windows-test, deny, reproducible` / `fuzz`) |
| 13 | CI pinleri — SHA doğruluğu | **PASS** | `git ls-remote` ile doğrulandı: actions/checkout `11d5960a…` = v4; dtolnay/rust-toolchain stable `e3de266d…` ve nightly `433b3478…`; actions/upload-artifact `ea165f8d…` = v4; rustsec/audit-check `69366f33…` = v2.0.0. Swatinem/rust-cache v2 annotated tag obj `e9d7b9f1…` → peeled commit **`d1527c8f…`**; EmbarkStudios/cargo-deny-action v2.1.5 tag obj `bf6969bd…` → peeled commit **`bb119f76…`**; workflow'lardaki pinler bu commit'lerle eşleşiyor |
| 14 | cargo-fuzz sürüm pini | **PASS** | `fuzz.yml:29` `cargo install cargo-fuzz --version 0.13.2 --locked`; crates.io API: **0.13.2 mevcut, yank edilmemiş** (yayın 2026-06-09); altı hedef döngüsü ve `cargo +nightly fuzz run "$target"` komutları eski haliyle korunmuş; uzun kampanya iddiası yok |
| 15 | RELEASE_CHECKLIST sayıları/iddiaları | **FAIL (düşük-orta, §3.1)** | Sayılar doğru: 38/39, 12 birim, 43 Test Me, 115 ACVP, 19 Lab, 139/140, kök 0.9.0-beta.1, 12 duplicate, `cbfbd61e…` / 1.375.744 B. Ancak bağımsız doğrulama ve 0 eksik link kutuları rapor/EN çeviri öncesinde işaretli; Lab eşzamanlı yayın kutusu da Lab vB-0.9 tag/release'i yokken işaretli (§3.1) |
| 16 | RELEASE_CHECKLIST yayın günü adımları | **PASS (içerik)** | Bölüm 4 numaralı adımlar (`tag`, paketleme, CI, dört asset, release başlıkları) açıkça yayın gününde yürütülecek; checkbox ile “yapıldı” denmemiş; §5–§6 bilinen sınırlar ve v1.0 açık kapıları doğru |
| 17 | v1.0 kapısı ve otomatik sürüm | **PASS** | `docs/ROADMAP_v1.0_STABLE_UNTESTED.md/.en.md` giriş kapısı `[ ]` koşullarla açık; ROADMAP.md:333 / .en.md:337 “vB-0.9 ile otomatik gelmez”; release notları `.md:30` / `.en.md:28`, CHANGELOG ve checklist §5 aynı dili kullanıyor; v1.0 tamamlandı iddiası yok |
| 18 | README(.tr) | **PASS (bir düşük not §3.2)** | vB-0.9 Beta (Johnny Bravo) — BETA (release candidate), RELEASE_CHECKLIST linki, release notes, 38/39, 19 Lab, Test Me v2, release names; sürüme özgü reprodüksiyon hash'i README'de yok, release notes'ta var (§3.2) |
| 19 | CHANGELOG / ROADMAP / güvenlik belgeleri | **PASS** | CHANGELOG `[vB-0.9 Beta] (Johnny Bravo)`; ROADMAP vB-0.9 satırı + Tamamlananlar + Ongoing; SECURITY/ARCHITECTURE/THREAT_MODEL vB-0.9 başlığı; Johnny Bravo gerçek/popüler CN karakteri; v0.1–v0.9 + vB-0.1–vB-0.8 adları korunmuş |
| 20 | Release-notes ve indeksler | **PASS** | Ana `release-notes/` **38 dosya** = 36 not (18 sürüm × TR/EN) + 2 indeks; indeks **18 satır**; vB-0.9 TR/EN ve satırı var. Lab `release-notes/` **20 dosya** = 18 not (9 beta × TR/EN) + 2 indeks; indeks **9 satır** |
| 21 | Görseller | **PASS** | `test-summary-vB-0.9.{en,tr}.png` ve `fuzz-targets-vB-0.9.{en,tr}.png` var/bağlı; test görselinde **38/39, 43, 115, 19/19, Johnny Bravo, 21 Dec 2026, 1.375.744 B**, “release candidate is checked for / CI gate / relative link check” doğru; fuzz haritası altı hedef, `NEW` etiketi yok; container SVG/PNG vB-0.9 Beta (Johnny Bravo) rozetli; EN test/fuzz/container PNG'lerini ve TR test PNG'yi açıp doğruladım |
| 22 | Ana link taraması (rapor öncesi) | **FAIL (beklenen)** | **88 `.md`**, 44 tam çift, 88/88 switcher, **982 göreli bağlantı**, **8 eksik** — hepsi henüz yazılmamış vB-0.9 raporu: README EN/TR (2), RELEASE_CHECKLIST EN/TR (2), vB-0.9 TR/EN notları (4) |
| 23 | Bu rapor sonrası ana linkler | **FAIL (düşük-orta, EN raporu bekleniyor)** | **89 `.md`**, 44 tam çift + 1 karşılıksız TR raporu; 982 göreli bağlantı, kalan **4 eksik**: `README.md:192`, `docs/RELEASE_CHECKLIST.en.md:45`, `release-notes/RELEASE_NOTES_vB-0.9-beta.en.md:64,122` → EN rapor |
| 24 | GitHub release durumu | **PASS (yayın sınırı)** | Ana repoda **17 release** (v0.1–v0.9 + vB-0.1–vB-0.8); 17 gövde güncel TR notlarıyla birebir; vB-0.6, vB-0.7, vB-0.8'de 4'er asset var, diğerlerinde 0; vB-0.9 yok. Lab'da vB-0.1–vB-0.8 sekiz beta yayını var, vB-0.9 yok |
| 25 | Lab vB-0.9 | **PASS** | `sl128` **0.2.2**; **7 kütüphane + 12 entegrasyon = 19/19**; Python **9/9**; fmt/clippy exit 0; link **76 md / 286 göreli link / 0 eksik**; vB-0.8'den sonra `sl128` kaynak/test değişikliği yok; README(.en) vB-0.9 (Johnny Bravo), 19 test, release-notes linki; GitHub `main` `048cbac` |
| 26 | Tedarik zinciri CI'ı | **PASS (statik; CI koşusu yok)** | `ci.yml` SBOM doğrulama/şema, `package_release.py --allow-untagged` smoke, `sha256sum -c`, `windows-test`, audit/deny/reproducible adımlarını koruyor; workflow komutları vB-0.8'dekiyle aynı; yalnız action pinleri/cargo-fuzz sürümü değişmiş |

## 2. Kapsam ve tedarik zinciri incelemesi

### 2.1 “Yeni özellik yok” iddiası

`git diff --name-status fdfa8e9..bd83104` 32 dosya gösteriyor; `src/`, `tests/`, `examples/`, `scripts/`, fuzz hedefleri ve Cargo bağımlılık listesi bu diff'te yok. Değişiklikler CI workflow'ları, sürüm metinleri (CHANGELOG/README/SECURITY/ARCHITECTURE/THREAT_MODEL/ROADMAP/release-notes/RELEASE_CHECKLIST), Cargo sürümü (`0.9.0-beta.1`), lock dosyaları, SBOM ve görsellerdir. Bu nedenle **“final beta / release candidate, yeni özellik yok”** iddiası doğrudur; test sayıları (38/39) ve CLI/biçim davranışı değişmemiştir.

### 2.2 Action SHA pinleri

`ci.yml` ve `fuzz.yml` içindeki tüm `uses:` satırları `owner/repo@<40 hex>` biçiminde; kalan `@v4`, `@stable`, `@nightly`, `@v2` gibi kısa pin yok. `git ls-remote` sonuçları:

- `actions/checkout` v4 → `11d5960a326750d5838078e36cf38b85af677262` (eşleşti).
- `dtolnay/rust-toolchain` stable → `e3de266d830a87de7ef0d2a8fd0427848d6e58f1`; nightly → `433b34784f5b975f1a98afdfcd8723899f9db394` (branch head'leri eşleşti).
- `actions/upload-artifact` v4 → `ea165f8d65b6e75b540449e92b4886f43607fa02` (eşleşti).
- `rustsec/audit-check` v2.0.0 → `69366f33c96575abad1ee0dba8212993eecbe998` (eşleşti).
- `Swatinem/rust-cache` v2 annotated tag object `e9d7b9f1…`; **peeled commit** `d1527c8f67ef9af357290475d4af4b0fab8f12e0` = workflow'daki pin (eşleşti).
- `EmbarkStudios/cargo-deny-action` v2.1.5 annotated tag object `bf6969bd…`; **peeled commit** `bb119f768ea239e765aeaef5769558d4f21213aa` = workflow'daki pin (eşleşti).

Yorumların sürüm adları bu commit'lerin bağlı olduğu etiketlerle uyumlu. Workflow'lar `yaml.safe_load` ile geçerli; `ci.yml` beş job, `fuzz.yml` bir job. `fuzz.yml:29` `cargo install cargo-fuzz --version 0.13.2 --locked`; crates.io'da 0.13.2'nin var ve yank edilmemiş olduğunu doğruladım. Fuzz döngüsü altı hedefi aynı komutlarla çalıştırıyor; uzun fuzz kampanyası iddiası yok. **Action pinleme ve cargo-fuzz sürüm pini kapandı.**

## 3. Bulgular (önem sırasıyla)

### 3.1 DÜŞÜK-ORTA — RELEASE_CHECKLIST birkaç yayın öncesi kapıyı gerçekleşmeden `[x]` işaretliyor

`docs/RELEASE_CHECKLIST.md:44-45` / `.en.md:45-46`:

- `- [x] Bağımsız doğrulama — vB-0.9 raporu (research/independent-verification-vB-0.9.md)` — commit anında rapor dosyası **yoktu**; bu TR rapor onu kısmen karşılıyor, ancak EN raporu hâlâ yok.
- `- [x] Göreli bağlantılar — tüm belgelerde 0 eksik.` — rapor öncesi tarama **8 eksik** verdi (README EN/TR 2, checklist EN/TR 2, vB-0.9 TR/EN notları 4); bu rapor sonrasında bile EN raporu nedeniyle **4 eksik** kalıyor. Checklist'teki iddia ancak EN çeviri ve doğrulama tamamlandıktan sonra doğru olur.
- `docs/RELEASE_CHECKLIST.md:49-50` / `.en.md:50-51` `- [x] Lab vB-0.9 Beta ... aynı gün/aynı etiketle eşzamanlı yayınlanır` — GitHub'da Lab'da vB-0.1–vB-0.8 sekiz release var, **vB-0.9 tag/release'i yok**; bu ancak yayın adımında doğrulanır.

Checklist'in **§4 “Yayın günü adımları” numaralı/non-checkbox ilan edilmiş ve gelecek zamanda yazılmış; bunları “yapıldı” diye işaretlemiyor — bu yönü dürüst.** Ancak §2/§3'teki yukarıdaki `[x]` işaretleri, yayın gününden önce doğrulanamayan durumları tamamlanmış gibi gösteriyor; bunlar `[ ]` yapılmalı ve ancak gerçek doğrulama/EN raporu/asset yüklemesi sonrasında işaretlenmeli. Yayın kapısı belgesi olduğu için düşük-orta önemli bulgudur.

### 3.2 DÜŞÜK — README'de sürüme özgü reproducible hash/boyut yok (release notes'ta var)

`README.md` / `README.tr.md` yalnızca `check_reproducible.py`'nin ne yaptığını ve kontrollü aynı ortam sınırını anlatıyor (`README.md:166-172`, TR:170-174); **`cbfbd61e…` hash'i ve 1.375.744 B boyutu README'de geçmiyor**. Bu bilgiler vB-0.9 release notlarında doğru olarak var (`RELEASE_NOTES_vB-0.9-beta.md:60`, EN:58); ayrıntı için release notlarına gidiliyor. README'nin üst düzey bir özet olması makul; ancak kullanıcının beklediği gibi sürüm adayının doğrulanabilir hash/boyutunun README'de de yer alması isteniyorsa eklenmeli. (Tarih/sayı hatası değil; düşük öncelikli belge eksikliği.)

## 4. Release checklist ve v1.0 kapısı

- **Sayılar doğru:** Checklist 38 Windows / 39 Unix testi (12 birim + 1 KAT + 1 JSON sözleşme ve diğerleri), doc 1/1, clippy/fmt, Linux check, deny 12 duplicate, ACVP 115, Test Me v2 43, Lab 19, SBOM kök 0.9.0-beta.1 / 139-140, repro `cbfbd61e…` / 1.375.744 B; ölçümlerle uyumlu.
- **v1.0 otomatik değil:** `docs/ROADMAP_v1.0_STABLE_UNTESTED.md/.en.md` giriş kapısı ve risk/durma koşulları hâlâ açık; `docs/ROADMAP.md:333` / `.en.md:337` “v1.0 Stable Untested ayrı sürüm; vB-0.9 yayınıyla otomatik gelmez”; release notları `.md:30` / `.en.md:28`, CHANGELOG `.md:24` / `.en.md:23` ve checklist §5–§6 aynı. v1.0 tamamlandı/verildi iddiası yok.
- **Açık kapılar:** Lisans kararı, dış değerlendirme/bağımsız denetim, uzun/çoklu ortam fuzz, yan kanal/bellek kapsamı, kod imzası/SLSA ve ayrı v1.0 sürüm notu checklist'te `[ ]` ve doğru listelenmiş; BETA unaudited ve yalnız Windows GNU artefaktı sınırı doğru.
- **Checklist bağlantıları/çevirisi:** TR/EN yapı ve sayılar aynı; link taraması dışındaki checklist linkleri (COMPATIBILITY, JSON_CONTRACT, README lisans, ROADMAP v1.0) çözülüyor; eksik bağlantılar yalnız henüz yazılmamış vB-0.9 doğrulama raporu.

## 5. Sürüm, belge, görsel ve Lab özeti

- **Johnny Bravo** gerçek/popüler bir Cartoon Network karakteridir; README(.tr) vB-0.9 Beta (Johnny Bravo), BETA/release candidate, RELEASE_CHECKLIST linki, release-notes, 38/39 ve 19 Lab; CHANGELOG `[vB-0.9 Beta] (Johnny Bravo)`; ROADMAP vB-0.9 satırı + Tamamlananlar + Ongoing; SECURITY/ARCHITECTURE/THREAT_MODEL vB-0.9 başlığı; v0.1–v0.9 + vB-0.1–vB-0.8 adları korunmuş.
- **Release-notes:** Ana 38 dosya (36 not + 2 indeks), indeks 18 satır; Lab 20 dosya (18 not + 2 indeks), indeks 9 satır. Lab README vB-0.9 (Johnny Bravo), 19 test, `sl128` 0.2.2; Lab vB-0.8 sonrası sl128 kaynak/test diff'i yok; GitHub `main` `048cbac`.
- **Görseller:** vB-0.9 test summary ve fuzz map PNG'leri mevcut/README'de; test summary EN/TR'de 38/39, 43, 115, 19/19, Johnny Bravo, 21 Dec 2026, 1.375.744 B ve “release candidate is checked for / CI gate / relative link check” doğru; fuzz haritasında altı hedef ve `NEW` etiketi yok; container SVG/EN PNG vB-0.9 Beta (Johnny Bravo) rozetli. Eski karakter/sürüm kalıntısı bulmadım.
- **GitHub:** Ana 17 release (v0.1–v0.9 + vB-0.1–vB-0.8), 17 gövde güncel TR notlarıyla birebir; vB-0.6, vB-0.7, vB-0.8'de 4'er asset var, diğer 14'te 0; vB-0.9 yok. Lab'da vB-0.1–vB-0.8 sekiz yayın var; vB-0.9 yok. Tag/release/asset yayın adımında bekliyor.
- **Testler:** Root 38/38 Windows, doc 1/1, clippy/fmt/Linux check/deny geçti; Test Me v2 43 PASS; Lab 19/19 + Python 9/9; SBOM `a24efe19…` 139/140 + şema 0 hata; repro `cbfbd61e…` / 1.375.744 B. `src/`, `tests/`, `examples/`, `scripts/` ve fuzz target kaynakları vB-0.9'da değişmemiş; bu yüzden vB-0.8 doğrulamasındaki JSON sözleşme testi, `--force` düzeltmesi, SIDE_CHANNEL probları ve diğer davranışlar aynen geçerlidir.

## 6. Kalan riskler ve yayın öncesi notlar

- **Açık:** §3.1 checklist `[x]` işaretleri düzeltilmeli; EN vB-0.9 raporu henüz yok, dolayısıyla EN linkleri kırık. vB-0.9 tag/release/asset yüklemesi ve CI koşusu yapılmadı; checklist'in bağımsız doğrulama ve Lab eşzamanlı yayın işaretleri ancak yayın adımında doğru hale gelir.
- **Kalan riskler:** lisans seçilmedi / `LICENSE` yok; dış bağımsız test/denetim yok; uzun/çoklu ortam fuzz, SMT/formel doğrulama, kapsamlı yan kanal/ölçüm ve maskeleme yok; kod imzası, imzalı checksum, SLSA/build provenance yok; yalnız Windows x86_64 GNU artefaktı; BETA unaudited; `LockedKey` yalnız usable payload'ı sıfırlar, uzun ömürlü Identity/signing, Argon2id belleği ve shared/IKM tamponları kilitli değil; `verify` yalnız imza transkriptini doğrular; Lab `sl128` üretim dışıdır.
- **Action pin riski:** doğrulandığı üzere kapanmıştır (17/17 `uses:` 40 hex SHA; yedi action/ref pininin tamamı upstream ile eşleşiyor; cargo-fuzz 0.13.2 mevcut ve `--locked`). Kalan CI riski, GitHub'da fiili koşuların gözlemlenmemiş olmasıdır.
- Bu rapor yerel test/statik inceleme ve upstream pin doğrulamasıdır; bağımsız dış güvenlik denetimi değildir. v1.0 etiketi bu sürümle verilmez.

**Sonuç:** vB-0.9 kapsamı “yeni özellik yok” iddiasıyla tutarlı; kaynak/test/CLI/kriptografi değişmemiş, yalnız CI tedarik zinciri pinleri, sürüm/belge/görseller değişmiş. Tüm 17 action `uses:` pininin upstream SHA'ları doğrulandı (annotated tag'lerde peeled commit dikkate alındı), cargo-fuzz 0.13.2 gerçek ve yank edilmemiş. 38/38 Windows testi, doc 1/1, clippy/fmt/Linux check/deny, Test Me v2 43, SBOM `a24efe19…` 139/140 + şema 0 hata, repro `cbfbd61e…` / 1.375.744 B, Lab 19/19 + 76 md/286 link/0 eksik geçti. Bulgular düşük: **RELEASE_CHECKLIST'in bağımsız doğrulama/0 eksik link/Lab eşzamanlı yayın kutularını henüz gerçekleşmeden `[x]` işaretlemesi (§3.1)** ve **README'de sürüme özgü hash/boyutun bulunmaması (§3.2; release notes'ta var)**. Kritik veya yüksek önemli yeni bir kod/kriptografik güvenlik hatası bulmadım.

---

## Addendum — düzeltme doğrulaması (2026-12-21, 15:32 +03:00)

**Durum:** Ana depo `HEAD` hâlâ `bd83104`; düzeltmeler commit edilmemiş çalışma ağacında. Yalnızca bu rapor dosyası değiştirildi. TR raporda EN switcher var; EN vB-0.9 raporu henüz gelmedi.

| Önceki düşük bulgu | Son hâlin doğrulaması | Sonuç |
|---|---|---|
| §3.1 RELEASE_CHECKLIST bağımsız doğrulama, 0 eksik link ve Lab eşzamanlı yayın maddelerini `[x]` işaretliyordu | `docs/RELEASE_CHECKLIST.md:44-46` / `.en.md:45-47`: bu üç madde artık checkbox değil, nötr metin — bağımsız doğrulama/TR-EN rapor/son link taraması **yayın adımında doğrulanır**, göreli bağlantılar **yayın adımında 0 eksik olmalıdır**. `RELEASE_CHECKLIST.md:51-54` / `.en.md:51-54`: Lab eşleşmesi yayın adımında yayınlanacak şekilde future tense. §4 yayın günü adımları zaten numaralı/gelecek zamanlıydı ve öyle kaldı. Artık kapılar gerçekleşmeden tamamlanmış gösterilmiyor. | **PASS** |
| §3.2 README'de sürüme özgü reproducible hash/boyut yoktu | `README.md:172-173`: “The vB-0.9 controlled check produced `cbfbd61e…` (1,375,744 bytes); see the release notes for the full hash and scope.” `README.tr.md:174-175`: “vB-0.9 kontrollü kontrolü `cbfbd61e…` (1.375.744 bayt) üretti; tam hash ve kapsam için sürüm notlarına bakın.” Tam hash `cbfbd61ef0005ce957b1f736f742cd3b6b2fd89bee290cd06762397fbc844642` ve 1.375.744 B ölçümüyle uyumlu; tam hash release notlarında mevcut. | **PASS** |

**Doğrulama kapsamı:** Değişen dosyalar yalnız README.md/README.tr.md ve iki RELEASE_CHECKLIST dosyası; kod, test, CI, SBOM veya Lab değişmedi. Önceki 38/38 Windows testi, Test Me v2 43, SBOM `a24efe19…` 139/140 + şema 0 hata, repro `cbfbd61e…` / 1.375.744 B, action SHA pinleri ve Lab 19/19 sonuçları geçerli.

**Bağlantı durumu:** TR raporda EN switcher var; EN rapor henüz yok. Güncel tarama: **89 `.md`**, 44 tam çift + 1 karşılıksız TR raporu, **983 göreli bağlantı**, **5 eksik** — `README.md:192`, `docs/RELEASE_CHECKLIST.en.md:45`, TR raporun EN switcher'ı, `release-notes/RELEASE_NOTES_vB-0.9-beta.en.md:64,122`. EN rapor gelince beklenen **90 `.md` / 45 tam çift / 984 göreli bağlantı / 0 eksik**.

**Kalan durum:** İki düşük bulgu kapandı. Gerçek vB-0.9 tag/release/asset yüklemesi ve CI koşusu yayın adımında bekliyor; CHECKLIST'in yayın adımında doğrulanacak maddeleri buna bağlı. Lisans, dış bağımsız test/denetim, uzun fuzz/SMT/yan kanal, kod imzası/SLSA yok gibi önceki riskler değişmedi; action pinleme ve cargo-fuzz 0.13.2 pini doğrulandı.
