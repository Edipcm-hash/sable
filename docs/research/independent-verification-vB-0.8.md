# Sable vB-0.8 Beta (Edd) — Bağımsız Doğrulama Raporu

> **Türkçe** | [English](independent-verification-vB-0.8.en.md)

- **Tarih:** 2026-12-21, 01:02–01:12 (+03:00)
- **Ana depo:** `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = 936e05cc1ea095acde88c5992c66f21b57719d3e` (`release prep: Sable vB-0.8 Beta (Edd) - JSON contract, compatibility matrix and Test Me v2`); çalışma ağacı temiz, commit henüz push/tag edilmedi.
- **Lab deposu:** `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = 2950c1f25d409558c8f6e5c7fdc454d19f80a787`; GitHub `main` aynı SHA, public/pushed.
- **Kapsam:** Yalnızca bu yeni rapor dosyası oluşturuldu; başka dosya değiştirilmedi. Uzun fuzz/SMT/yan kanal kampanyası yapılmadı; CI koşuları burada gözlemlenemedi. vB-0.8 tag/release/assetleri henüz yoktur.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Baseline ve depolar | PASS | Ana `936e05c`, temiz, push/tag yok; Lab `2950c1f`, temiz, GitHub `main` aynı; vB-0.8 release yok |
| 2 | Kök testleri (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet` iki kez: 12 birim + 5 ACVP + 4 CLI + 1 known_answer + 1 json_contract + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **38/38**, iki çalıştırmada da exit 0 |
| 3 | Doküman testleri | **PASS** | `cargo test --doc --offline --locked --quiet`: 1/1, exit 0 |
| 4 | Clippy + fmt | **PASS** | `clippy --all-targets -DenyWarnings` exit 0; `cargo fmt --check` exit 0 |
| 5 | Linux hedefi + cargo deny | **PASS** | Linux `cargo check --all-targets --offline` exit 0; `cargo deny check`: advisories/bans/licenses/sources ok, yalnız 12 duplicate uyarısı |
| 6 | Test Me v2 smoke | **PASS** | `sable 0.8.0-beta.1` release binary ile `Sable Test Me v2 smoke`; **PASS: 43 checks in 0.1s**, exit 0; geçici klasör kalmadı |
| 7 | Test Me `--help` / `--keep` | **PASS** | `--help` exit 0, `--binary/--timeout/--work-dir/--keep` seçenekleri; `--work-dir ... --keep` → 43 PASS, 15 dosyalık klasör korundu, ben temizledim |
| 8 | Reprodüksiyon | **PASS (kontrollü ortam)** | `check_reproducible.py --offline` exit 0; iki build de `79e30ac90608517d4f601e31c03fed57ecf50368fb168bf4e97656c12dd5b501`, **1.375.744 bayt** |
| 9 | Sürüm / lock / metadata / fuzz | **PASS** | Cargo.toml + kök Cargo.lock + fuzz/Cargo.lock → `0.8.0-beta.1`; kök + fuzz metadata `--offline --locked` exit 0; fuzz altı bin (`decrypt, identity, inspect, public_keys, valid_mutations, verify`); yeni normal/dev bağımlılığı yok |
| 10 | SBOM üretimi ve şeması | **PASS** | Commit'li + yeni üretim bayt-özdeş SHA-256 `fcfa9c8cb58ba77a3c91e99b304350c1e28b289b0cef011ab2b34f06839ac78d`; kök `sable@0.8.0-beta.1`, **139 bileşen / 140 node**; `validate_sbom.py` yapısal + `--schema target/bom-1.5.schema.json` exit 0, 0 hata |
| 11 | Python scriptleri | **PASS** | `python -m py_compile scripts/*.py` (5 script) exit 0 |
| 12 | CLI JSON sözleşmesi — gerçek çıktılar | **PASS** | Bağımsız üretilen sentetik kimlik/konteynerlerle: `verify --json` tam 4 alan (`signer_pinned` `--from` ile true, olmadan false), `inspect --json` tam 7 alan (v2 `signature_present=true`, v1 `false`, `signature_verified=false`), `identity --json` recipient 4 alan / signer 3 alan; hex'ler 32/64 küçük harf; değerler dokümandaki tablolarla eşleşiyor |
| 13 | Hata davranışı | **PASS (bir düşük UX notu §3.5)** | Bağımsız testte `verify` v1, yanlış `--from` anahtarı, eksik/bozuk `inspect` ve `identity` girdileri: exit 1, stdout **boş**, stderr dolu. `json_contract.rs` tam yükleme/kurulumdan sonra bir hata yolu için aynı şeyi doğruluyor |
| 14 | `tests/json_contract.rs` kapsamı | **PASS (kapsam notu §3.4)** | Tam anahtar kümesi (`BTreeSet` eşitliği), tipler (`is_string/is_number/is_boolean`), hex uzunluk+lowercase, recipient/signer ayrımı, `signer_pinned=true`, tampered `verify` hata stdout/stderr kontrolü var. İki kez build.ps1 ile geçti; ancak aşağıdaki dallar için ek vaka yok |
| 15 | Test Me v2 kontrat assertleri | **PASS** | `TEST_ME_VERSION=2`; `VERIFY_KEYS`, `INSPECT_KEYS`, `RECIPIENT_KEYS`, `SIGNER_KEYS` tam kümeleri; `is_hex` 32/64 lowercase; `Harness.run` her `expect != 0` çağrıda stdout boş ve stderr dolu şartı; 43 kontrol sayısı korunmuş |
| 16 | `docs/TEST_ME` v2 açıklaması | **PASS** | `.md:14,29-42` / `.en.md:14,30-43`: v2 smoke, tam JSON alan/tip/hex, hata stdout/stderr kapsamı; negatif kapsam notu güncel (stderr içeriği ve JSON hata şemaları kapsam dışı); 43 kontrol doğru |
| 17 | JSON_CONTRACT belgesi | **PASS** | `docs/JSON_CONTRACT.md/.en.md`: inspect 7 alan/tipleri, verify 4 alan, identity recipient/signer, hex 32/64, `signature_present`/`signature_verified`, v1 reddi, hata çıkışı; gerçek çıktılar ve `tests/json_contract.rs` ile uyumlu |
| 18 | COMPATIBILITY matrisi | **PASS** | `docs/COMPATIBILITY.md/.en.md`: v1/v2 container read/write, v1/v2 `.sdrk`, `.sdrpub` `sable-pub-v1:` / `.sigpub` `sable-sign-pub-v1:`, keygen v2, v1 kimlikle `--sign` yok, verify v1 reddi, chunk 65536/suite 1, sürümleme/dondurma adayı dili kodla uyumlu; güvenlik/geriye uyumluluk garantisi olmadığı açık |
| 19 | README(.tr) | **PASS** | vB-0.8 Beta (Edd), 38/39 Rust testi, 19 Lab testi, JSON_CONTRACT/COMPATIBILITY linkleri (her iki dilde), Test Me v2 43, release-notes linki, release names; dört+ prob bağlantısı SIDE_CHANNEL'da korunmuş |
| 20 | CHANGELOG / ROADMAP / güvenlik belgeleri | **PASS** | CHANGELOG `[vB-0.8 Beta] (Edd)`; ROADMAP vB-0.8 satırı + Tamamlananlar + Ongoing; SECURITY/ARCHITECTURE/THREAT_MODEL başlık/sürüm vB-0.8; **Edd** ("Double D", Ed, Edd n Eddy) gerçek/popüler CN karakteri; v0.1–v0.9 + vB-0.1–vB-0.7 adları korunmuş |
| 21 | Release-notes ve indeksler | **PASS** | Ana `release-notes/` **36 dosya** = 34 not (17 sürüm × TR/EN) + 2 indeks; indeks **17 satır**; vB-0.8 TR/EN ve satırı var. Lab `release-notes/` **18 dosya** = 16 not (8 beta × TR/EN) + 2 indeks; indeks **8 satır**; her ikisi de doğru sürümü listeliyor |
| 22 | Ana link taraması (rapor öncesi) | **PASS/FAIL (beklenen)** | **82 `.md`**, 41 tam çift, 82/82 switcher, **894 göreli bağlantı**, **6 eksik** — hepsi henüz yazılmamış vB-0.8 rapor linkleri: README EN/TR (2) + vB-0.8 TR/EN notları (4) |
| 23 | Bu rapor sonrası ana linkler | **FAIL (düşük-orta, EN raporu bekleniyor)** | **83 `.md`**, 41 tam çift + 1 karşılıksız TR raporu; 894 göreli bağlantı, kalan **3 eksik**: `README.md:191`, `release-notes/RELEASE_NOTES_vB-0.8-beta.en.md:69,122` → EN rapor |
| 24 | Görseller — dosyalar ve sayısal değerler | **PASS (iki düşük görsel bulgu §3.1–3.3)** | `test-summary-vB-0.8.{en,tr}.png`, `fuzz-targets-vB-0.8.{en,tr}.png` var/bağlı; test görsellerinde **38/39, 43, 115, 19/19, Edd, 21 Dec 2026, 1.375.744 B** doğru; “what the release candidate is checked for/CI gate/relative link check” ifadeleri var; ancak release gate kutusu eski 37/38 ve container rozeti yanlış (aşağıda) |
| 25 | GitHub release durumu | **PASS (yayın sınırı)** | Ana repoda **16 release** (v0.1–v0.9 + vB-0.1–vB-0.7); 16 gövde güncel TR notlarıyla birebir; vB-0.6 ve vB-0.7'de 4'er asset (SBOM/manifest/SHA256SUMS/zip) var, diğerlerinde 0; vB-0.8 yok. Lab'da vB-0.1–vB-0.7 yayınları var |
| 26 | Lab vB-0.8 | **PASS** | `sl128` **0.2.2**; **7 kütüphane + 12 entegrasyon = 19/19**; Python **9/9**; fmt/clippy exit 0; link **74 md / 272 göreli link / 0 eksik**; yeni `key_schedule_is_deterministic_and_has_round_keys` iki `expand_key` eşitliği + `round_keys.len()==ROUNDS` doğruluyor; README(.en) vB-0.8 (Edd), 19 test, release-notes linki; GitHub `main` `2950c1f` |
| 27 | Tedarik zinciri CI'ı | **PASS (statik; CI koşusu yok)** | `ci.yml` geçerli; SBOM doğrulama/şema, `package_release.py --allow-untagged` smoke, `sha256sum -c`, `windows-test` adımları önceki haliyle duruyor; vB-0.8 commit'inde bu adımları bozan değişiklik yok |

## 2. JSON sözleşmesi, test ve Test Me v2

### 2.1 Belge–gerçek CLI karşılaştırması

Sentetik bir kimlikle release binary üzerinden doğruladım:

- `verify signed.sdr --json` (pin yok): tam alan kümesi `{format_version, signature_verified, signer_fingerprint_hex, signer_pinned}`; `format_version=2`, `signature_verified=true`, `signer_pinned=false`, 64 haneli küçük harf fingerprint. `--from alice.sigpub` ile aynı çıktı ve `signer_pinned=true`.
- `inspect signed.sdr --json`: tam 7 alan; `version=2`, `suite=1`, `chunk_size=65536`, `file_id_hex` 32 lowercase hex, `recipients` tek alanlı `recipient_id_hex` (32 lowercase hex), `signature_present=true`, `signature_verified=false`. `inspect unsigned.sdr --json`: `version=1`, `signature_present=false`, `signature_verified=false`; diğer alanlar aynı.
- `identity alice.sdrpub --json`: `{kind:"recipient", recipient_id_hex(32), fingerprint_hex(64), size_bytes:1216}`; `identity alice.sigpub --json`: `{kind:"signer", fingerprint_hex(64), size_bytes:1984}`, `recipient_id_hex` yok.
- Hata vakaları: `verify unsigned.sdr --json` (v1), `verify signed.sdr --from alice.sdrpub --json` (yanlış anahtar türü), eksik/bozuk `inspect`/`identity` girdileri → exit **1**, stdout **boş**, stderr dolu. Bu, `docs/JSON_CONTRACT.md/.en.md` ile uyumludur.

### 2.2 `tests/json_contract.rs` bağlayıcılığı

Test tek bir entegrasyon fonksiyonu (`tests/json_contract.rs:54-218`) olup sentetik v2 imzalı konteyner üretiyor; recipient/signer identity, v2 inspect, pinned verify çıktılarında **tam anahtar kümesi**, JSON tipi ve hex uzunluk/lowercase kontrolünü yapıyor; `signer` için `recipient_id_hex` yokluğunu, `signature_present=true`/`signature_verified=false`, `signer_pinned=true` doğruluyor. Tampered signed dosyada `verify --json` için exit !=0, stdout boş, stderr nonempty kontrolü var. Root test iki kez çalıştırıldı; `json_contract` her ikisinde de 1/1 geçti (toplam 38/38). Test, sert alan adı/hex kırılmasını yakalamak için yeterince bağlayıcıdır; ancak kapsam boşlukları §3.4'tedir.

### 2.3 Test Me v2

`scripts/test_me.py` başında `TEST_ME_VERSION=2`; `VERIFY_KEYS`, `INSPECT_KEYS`, `RECIPIENT_KEYS`, `SIGNER_KEYS` kümeleri, `is_hex(value,length)` lowercase kontrolü var. `Harness.run` `expect != 0` olan başarısız komutlarda stdout'un `strip()` sonrası boş ve stderr'in `strip()` sonrası dolu olduğunu zorunlu kılıyor. Release binary ile `PASS: 43 checks in 0.1s`, exit 0; `--help` dört seçeneği gösteriyor; `--work-dir ... --keep` ile 15 dosyalık klasör korundu (temizledim). `docs/TEST_ME.md/.en.md` v2'yi ve negatif kapsamı doğru anlatıyor: hata çıkış kodu, boş stdout, dolu stderr kontrol edilir; stderr metninin içeriği ve JSON hata şemaları kapsam dışıdır. Mevcut başarısız komutların tümü bu yeni assertlerden geçti.

## 3. Bulgular (önem sırasıyla)

### 3.1 DÜŞÜK — Container SVG/PNG rozeti vB-0.8 için yanlış takma ad gösteriyor: “Courage” (Edd olmalı)

`docs/assets/sable-container-v2.en.svg:8` “Current: vB-0.8 Beta **(Courage)** · 21 Dec 2026” ve `:69` “Updated for vB-0.8 Beta **(Courage)**”; `docs/assets/sable-container-v2.tr.svg:8,69` aynı şekilde “vB-0.8 Beta (Courage)”. PNG'leri de (`docs/assets/sable-container-v2.en.png` / `.tr.png`) bu rozeti taşıyor; EN PNG'yi açıp doğruladım: “Current vB-0.8 Beta (Courage) · 21 Dec 2026”. vB-0.8'in takma adı **Edd** (“Double D”, Ed, Edd n Eddy); Courage vB-0.5'in adıdır. README, test snapshot ve CHANGELOG doğru olarak Edd diyor; yalnız container görselinin rozeti/alt bilgisi güncellenirken eski ad korunmuş. Görsel yeniden üretilmeli; düşük önemli belge/görsel tutarsızlığıdır.

### 3.2 DÜŞÜK — Test snapshot “RELEASE GATES” kutusu hâlâ 37/38 Rust testi diyor (üstte 38/39 doğru)

`docs/assets/test-summary-vB-0.8.en.png` ve `.tr.png` üstte doğru olarak **38/39 Sable Rust Tests** gösteriyor; ancak alt “RELEASE GATES” bölümündeki `test PASS` kutusunda alt metin hâlâ **“37/38 Rust tests, 43 Test Me”**. Bu, aynı görselde sayısal çelişki; gerçek test sonucu **38 Windows / 39 Unix** (12 birim + 1 JSON sözleşme dâhil). Diğer değerler (43, 115, 19/19, 1.375.744 B) doğru. Görsel yeniden üretilirken alt kutu güncellenmeli; düşük önemli görsel hata.

### 3.3 DÜŞÜK — vB-0.8 fuzz haritası `valid_mutations` için hâlâ “NEW” etiketi taşıyor

`docs/assets/fuzz-targets-vB-0.8.en.png` (ve TR) hedef listesinde `valid_mutations` için turuncu **“NEW”** etiketi var; hedef vB-0.5'te eklenmişti, vB-0.8'de yeni değil. Başlık “Sable fuzz map — vB-0.8 Beta”, “target 6” ve altı hedef bilgisi doğru; yalnız “NEW” etiketi önceki haritadan kalmış. Düşük önemli görsel etiket tutarsızlığı.

### 3.4 DÜŞÜK-ORTA — JSON sözleşme testi, belgenin bazı dallarını dondurmuyor

`tests/json_contract.rs:54-218` yalnız imzalı v2 başarı çıktılarını ve **tek bir hata** yolunu (tampered `verify --json`) sınıyor. Aşağıdaki sözleşme dalları için test yok:

- `verify --json` pin olmadan: `signer_pinned` **false** olması (test yalnız `--from` ile true'yu doğruluyor);
- `inspect --json` v1 imzasız konteyner: `version=1` ve `signature_present=false` (test yalnız v2/true yolunu sınıyor);
- `identity --json` hata çıktısı ve `inspect` hata çıktısı için stdout boş/stderr dolu (test yalnız tampered verify hatasını sınıyor; TestMe v2 de `identity`/`inspect` hata yolunu ayrıca çalıştırmıyor);
- başarılı JSON komutlarında stderr'in boş kalması (test yalnız stdout parse'ı ve status'u kontrol ediyor; benim bağımsız çalıştırmamda stderr boştu).

Bu dalların güncel davranışı belgeyle **uyuşuyor** (bağımsız CLI testlerim yukarıdadır); ancak bir gelecek regresyon `json_contract`/TestMe v2 tarafından yakalanmaz. Sözleşmenin gerçekten bağlayıcı olması için bu dört vaka eklenmeli; özellikle `signer_pinned=false` ve `inspect` v1, JSON sözleşmesinin temel anlamlarıdır. Bu bir kod hatası değil, test kapsamı/garanti boşluğudur.

### 3.5 DÜŞÜK — `verify` hata mesajında “gönderen imzası doğrulanamadı” iki kez tekrarlanıyor

Bağımsız `verify unsigned.sdr --json` çalıştırmasında stderr:

```text
hata: gönderen imzası doğrulanamadı: gönderen imzası doğrulanamadı: v1 imzasız konteynerde doğrulanacak imza yok
```

`src/error.rs:49` `Error::Signature(msg)` Display'i “gönderen imzası doğrulanamadı: {msg}” önekini ekliyor; `src/main.rs:732-733` `cmd_verify` aynı öneki tekrar ekliyor. Sözleşme açısından yalnız “stderr dolu/exit !=0” aranıyor ve bu sağlanıyor; ancak hata metni tekrarlı ve çirkin. İki katmanlı önekten biri kaldırılmalı. Düşük önemli CLI hata mesajı kusuru.

## 4. Uyumluluk matrisi değerlendirmesi

`docs/COMPATIBILITY.md/.en.md` kodla uyumlu:

- `.sdr` v1 imzasız: `encrypt`/`decrypt`/`inspect`; `verify` reddeder (bağımsız denemede exit 1). v2 imzalı: `encrypt --sign`/`decrypt`/`inspect`/`verify`; footer zorunlu.
- `.sdrk` v1 okunur, imza anahtarı yok; `encrypt --sign` hata verir. `.sdrk` v2 `keygen` ile üretilir; `decrypt` ve `encrypt --sign` destekler.
- `.sdrpub` metni `sable-pub-v1:` + 1216 B'lık ham anahtarın hex'i; `.sigpub` `sable-sign-pub-v1:` + 1984 B ham anahtarın hex'i; `identity` iki türü de `kind` ile ayırır.
- 65536 bayt parça boyutu, suite 1; `inspect` bunları sayısal raporlar; bilinmeyen sürüm/suite reddedilir. `tests/json_contract.rs` ilgili sayıları; mevcut CLI/roundtrip testleri diğer akışları destekler.
- “Dondurma adayı” dili güvenlik/geriye uyumluluk garantisi vermiyor; v1.0 öncesi API garantisi olmadığı ve sessiz kırma yapılmaması gerektiği açıkça belirtilmiş. Aşırı iddia/çelişki bulmadım.

## 5. Sürüm, belge, görsel ve tedarik zinciri özeti

- **Edd** (“Double D”, *Ed, Edd n Eddy*) gerçek/popüler CN karakteridir. README(.tr) vB-0.8 Beta (Edd), 38/39 Rust testi, 19 Lab testi, JSON_CONTRACT/COMPATIBILITY linkleri, Test Me v2 43, release-notes linki, release names; CHANGELOG `[vB-0.8 Beta] (Edd)`; ROADMAP vB-0.8 satırı + Tamamlananlar + Ongoing (altı fuzz hedefi, dört prob); SECURITY/ARCHITECTURE/THREAT_MODEL vB-0.8 başlıkları; eski adlar korunmuş. Test sayaçları: **38 Windows / 39 Unix**, 12 birim, 1 JSON sözleşme, Test Me 43, ACVP 115, Lab **19/19**. Release notlarında ciddi typo/yanlış ifade bulmadım.
- **Release-notes:** ana 36 dosya (34 not + 2 indeks), indeks 17 satır; Lab 18 dosya (16 not + 2 indeks), indeks 8 satır. Bağlantılar rapor öncesi **82 md/41 tam çift/894 göreli link/6 eksik**, hepsi vB-0.8 raporuna aitti; bu TR rapor sonrası 83 md, 41 tam çift + 1 karşılıksız TR, 894 link, EN için 3 eksik. Rapor öncesi başka kırık link yok; tüm eski sürümler ve iki dil korunmuş.
- **Görseller:** vB-0.8 test summary/fuzz map PNG'leri mevcut ve README'de; container SVG/PNG güncellenmiş. Sayısal test değerleri (38/39, 43, 115, 19/19, 1.375.744 B), Edd/21 Dec 2026 ve “release candidate is checked for / CI gate / relative link check” ifadeleri doğru; ancak §3.1–3.2'deki iki hata (container rozeti Courage, release gate kutusu 37/38) ve §3.3'teki “NEW” etiketi giderilmeli.
- **GitHub:** Ana 16 release (v0.1–v0.9 + vB-0.1–vB-0.7), 16 gövde güncel TR notlarıyla birebir, başlıklar korunmuş; vB-0.6 ve vB-0.7'de 4'er asset (SBOM, manifest, SHA256SUMS, zip) duruyor; diğer 14'te 0 asset; vB-0.8 release/tag yok. Lab'da vB-0.1–vB-0.7 yedi beta yayını var, vB-0.8 yok. Tag + paketleme + asset yükleme yayın adımında; CI koşusu yok.
- **Tedarik zinciri:** SBOM deterministik `fcfa9c8c…`, 139/140, yapısal+şema 0 hata; reproducibility `79e30ac9…` / 1.375.744 B; root+fuzz metadata ve altı fuzz bin doğrulandı; `ci.yml` geçerli ve SBOM/şema/paketleme/windows-test adımlarını koruyor. Kalan tedarik zinciri açıkları önceki raporlardaki gibi: kod imzası/SLSA yok, action'lar commit SHA'sına pinli değil (#19), `cargo-fuzz` sürümü sabit değil, lisans seçilmedi (#26).

## 6. Lab vB-0.8

`key_schedule_is_deterministic_and_has_round_keys` (`sl128/tests/sl128.rs:425+`) sabit 32 B anahtarla `expand_key(&key)` iki kez çağırıp `first == second` ve `first.round_keys.len() == ROUNDS` doğruluyor; `KeySchedule` `PartialEq` karşılaştırması ve `ROUNDS` uzunluğu testin gerçek iddialarıdır. Testler **7 kütüphane + 12 entegrasyon = 19/19**, Python **9/9**, fmt/clippy exit 0, link **74 md / 272 göreli link / 0 eksik**. README(.en) vB-0.8 (Edd), 19 test, release-notes linki doğru; `sl128` crate sürümü **0.2.2** değişmemiş; Lab GitHub `main` `2950c1f` (public/pushed). Lab CI koşusu burada gözlemlenmedi; `sl128` hâlâ deneysel araştırma kodu, güvenlik iddiası yok.

## 7. Kalan riskler ve yayın öncesi notlar

- **Görsel düzeltmeler:** §3.1 container rozeti, §3.2 test summary release gate sayısı ve §3.3 `NEW` etiketi yayın öncesi düzeltilmeli; test/CI iddialarını bu görsellerle yayımlamak yanıltıcı olur.
- **Sözleşme testi:** §3.4'teki `signer_pinned=false`, `inspect` v1, `identity`/`inspect` hata stdout/stderr ve başarı stderr boşluğu vakaları eklenmeli; mevcut davranış doğru, fakat regresyon koruması eksik.
- **Hata mesajı:** §3.5 tekrarlı “gönderen imzası doğrulanamadı:” öneki düzeltilmeli.
- vB-0.8 tag/release/asset yüklemesi ve CI koşusu henüz yok; yayın adımından sonra assetler/checksum ayrıca doğrulanmalı. Kod imzası, imzalı checksum, SLSA/build provenance yoktur; SHA256SUMS yalnız bütünlük içindir.
- BETA, bağımsız dış denetim yok; uzun/coverage-guided fuzz, SMT, yan kanal/bağımsız ölçüm yok; `verify` yalnız imza transkriptini doğrular; uzun ömürlü Identity/signing anahtarları, Argon2id belleği, shared_x/shared_ml/ikm ve bağımlılık kopyaları kilitli değil; Lab `sl128` üretim dışıdır. #19/#26 açık riskler.
- Bu rapor yerel çalışma/statik inceleme + sentetik CLI doğrulamasıdır; bağımsız dış güvenlik denetimi değildir.

**Sonuç:** vB-0.8'in JSON sözleşmesi, `tests/json_contract.rs` ve Test Me v2, gerçek CLI çıktılarıyla büyük ölçüde uyumlu; 38/38 Windows testi iki kez, doc 1/1, clippy/fmt/Linux check/deny, Test Me v2 43, SBOM `fcfa9c8c…` 139/140 + şema 0 hata, repro `79e30ac9…` / 1.375.744 B ve Lab 19/19 geçti. Uyumluluk matrisi kodla tutarlı ve aşırı iddia yok. Bulgular düşük: **container rozeti vB-0.8 (Courage) (§3.1), test snapshot release gate kutusu 37/38 (§3.2), fuzz haritasında `NEW` etiketi (§3.3), JSON sözleşme testinde dört kapsam boşluğu (§3.4) ve verify hata öneki tekrarı (§3.5)**. Kritik veya yüksek önemli yeni bir kod/kriptografik güvenlik hatası bulmadım.

---

## Addendum — düzeltme doğrulaması (2026-12-21, 01:08 +03:00)

**Durum:** Ana depo `main` hâlâ `HEAD = 936e05c`; düzeltmeler commit edilmemiş çalışma ağacında. Lab `2950c1f` değişmedi. Bu addendum'da yalnızca bu rapor dosyası değiştirildi. EN vB-0.8 raporu 01:08'de geldi; TR raporda EN switcher var.

| Önceki düşük bulgu | Son hâlin doğrulaması | Sonuç |
|---|---|---|
| §3.1 Container rozeti `vB-0.8 Beta (Courage)` | `docs/assets/sable-container-v2.en.svg:8,69` ve `.tr.svg:8,69` artık **`vB-0.8 Beta (Edd)`**; SVG metinlerinin ikisini ve EN/TR PNG'lerini doğruladım: “Current vB-0.8 Beta (Edd) · 21 Dec 2026” / “Güncel vB-0.8 Beta (Edd) · 21 Ara 2026” ve alt bilgiler Edd. | **PASS** |
| §3.2 Test snapshot RELEASE GATES `37/38` | `docs/assets/test-summary-vB-0.8.en.png` ve `.tr.png` yeniden üretilmiş; alt `test PASS` kutusu artık **“38/39 · Test Me 43”**. Üstteki 38/39, 43, 115, 19/19, 1.375.744 B değerleri korunmuş; iki PNG'yi de açıp doğruladım. | **PASS** |
| §3.3 Fuzz haritasında `valid_mutations` için `NEW` etiketi | `docs/assets/fuzz-targets-vB-0.8.en.png` (ve TR) yeniden üretilmiş; `valid_mutations — target 6` başlıyor, **NEW/YENİ etiketi yok**. Altı hedef ve deterministik ağ bilgisi doğru. | **PASS** |
| §3.4 JSON sözleşme testi kapsam boşlukları | `tests/json_contract.rs` genişletilmiş: başarı JSON'larında stderr boş (`object_with_exact_keys`), pinsiz `verify --json` (`signer_pinned=false`), imzasız v1 `inspect` (`version=1`, `signature_present=false`, `signature_verified=false`) ve v1 verify reddi (`stdout empty`, `stderr nonempty`), eksik dosyalarla `inspect`/`identity` hata çıktısı, tampered verify hata stdout/stderr ve “gönderen imzası doğrulanamadı: gönderen…” önek tekrarı yok. Test sayısı aynı: 38 Windows/39 Unix. Root test yeniden **38/38**, clippy `-DenyWarnings` + fmt exit 0. | **PASS** |
| §3.5 verify hata öneki tekrarı | `src/main.rs:732-740`: `verify_signature` hatası artık `e.to_string()` ile alınıp yalnız `gönderen imzası doğrulanamadı: ` önekiyle başlamıyorsa ekleniyor. Bağımsız `verify unsigned.sdr --json` çalıştırmamda stderr tek önekli: `hata: gönderen imzası doğrulanamadı: v1 imzasız konteynerde doğrulanacak imza yok`; exit 1, stdout boş. | **PASS** |

**Ek doğrulama:** Düzeltmelerden sonra `check_reproducible.py --offline` exit 0; iki build de **`f4bd90a2973a2cbb2949ccdfdce415740acade719d3f24c8e8101117ebede74a`**, **1.375.744 bayt** (ilk turdaki `79e30ac9…` mesaj değişikliği nedeniyle geçersizdir, yeni hash geçerlidir). Test Me v2 release binary ile yeniden **PASS: 43 checks**, exit 0. SBOM `fcfa9c8c…` 139/140 + şema 0 hata; Lab vB-0.8 **19/19**; önceki diğer sonuçlar geçerli.

**Bağlantı durumu:** EN vB-0.8 raporu geldi (01:08); TR raporda EN switcher var. Güncel tarama: **84 `.md`**, **42 tam çift**, **896 göreli bağlantı**, **0 eksik**. Önceki EN rapor eksikleri (4 link) kapandı; yeni kırık bağlantı yok.

**Kalan durum:** İlk turdaki beş düşük bulgu kapandı; kod/CLI dışında yeni değişiklik yok. Gerçek vB-0.8 tag/release/asset yüklemesi ve CI koşusu yayın adımında bekliyor. #19 (action commit-SHA pinleme / `cargo-fuzz` sürümü), #26 (lisans), kod imzası/SLSA yok, BETA unaudited ve uzun fuzz/SMT/yan kanal sınırları değişmedi. Kalan önemli bulgu yok.
