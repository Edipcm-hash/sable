# Sable — vB-0.6 Öncesi Proje Sağlık Denetimi

> **Türkçe** | [English](project-audit-pre-vB-0.6.en.md)

- **Denetim anlık görüntüsü:** Ana depo `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = 9d56e539ceeef7671d1958f4cdfb83fd238f419d` (`docs: refresh container visual and add vB-0.5 Beta test graphics`; vB-0.5 Beta yayın commit'i `dff553d` sonrası belge/görsel commit'i). Lab deposu `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = 6a9793c980c0559c4e2e6fcdfe204784df1dc16c` (vB-0.5 Beta).
- **Tarih:** 2026-12-21, 00:24–00:29 (+03:00). Yalnızca bu yeni rapor dosyası oluşturuldu; başka dosya değiştirilmedi, Lab deposuna yazılmadı.
- **Snap/Drift notu:** Ana testler `9d56e53` temiz çalışma ağacında, Lab testleri `6a9793c` üzerinde alındı. Denetim sürerken lead paralel olarak vB-0.6 (Bloo) hazırlığına başladı: ana çalışma ağacı sonradan kirli hâle geldi ve Lab `main` `c2a4558` (`vB-0.6 Beta (Bloo)`) oldu. Bu rapor istenen **9d56e53 / 6a9793c baseline'ı** içindir; vB-0.6 değişiklikleri kapsam dışıdır. İlerideki satır numaraları `git show 9d56e53:<dosya>` baseline'ına göredir.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Baseline ve kapsam | PASS (sınır notu §7) | Ana `9d56e53` (vB-0.5 tag'inden sonra docs görsel commit'i), Lab `6a9793c`; denetim sırasında lead vB-0.6 hazırlığına geçti, drift rapor sonunda not edildi |
| 2 | Kök testleri, doküman testleri | **PASS** | `build.ps1 test --offline --locked --quiet`: **37/37** Windows (12 birim + 5 ACVP + 4 CLI + 1 known_answer + 2 robustness + 9 roundtrip + 3 signing + 1 doküman), exit 0; `cargo test --doc --offline --locked`: 1/1, exit 0 |
| 3 | Clippy + fmt | **PASS** | `clippy --all-targets -DenyWarnings` exit 0; `cargo fmt --check` exit 0 |
| 4 | Linux hedefine derleme | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 5 | `cargo deny check` | **PASS** | advisories/bans/licenses/sources ok; yalnız 12 `duplicate` uyarısı; `deny.toml` izinli lisanslar/registry politikası mevcut |
| 6 | Test Me smoke | **PASS** | `sable 0.5.0-beta.1` release binary ile **PASS: 43 checks in 0.1s**, exit 0; geçici klasör kalmadı |
| 7 | Reprodüksiyon | **PASS (kontrollü ortam)** | `scripts/check_reproducible.py --offline` exit 0; iki build de `8d93ea4f12410e5e2280e95ad93d0cc48ef50e1d27837c1a395e5a1ee9fec910`, **1.372.160 bayt** |
| 8 | SBOM üretimi, tazeliği, şeması | **PASS (yerel)** | iki ayrı üretim + commit'li `sbom.cdx.json` bayt-özdeş: SHA-256 `b63aca5bc28422750fc08c97152aad114630cf030bb1c44bcf53aac8e6da0466`; resmi CycloneDX 1.5 şeması + jsonschema: **0 hata** |
| 9 | SBOM içeriği | **PASS** | kök `pkg:cargo/sable@0.5.0-beta.1`, **139 bileşen / 140 node**, 263 kenar, 0 sarkan, 140/140 erişilebilir, 139/139 lisans; deterministic `serialNumber` |
| 10 | Metadata/lock | **PASS** | `Cargo.toml`, kök `Cargo.lock`, `fuzz/Cargo.lock` → `0.5.0-beta.1`; kök + fuzz `cargo metadata --offline --locked` exit 0; yeni bağımlılık yok |
| 11 | Python script derleme | **PASS** | `python -m py_compile scripts/check_reproducible.py scripts/generate_sbom.py scripts/test_me.py` exit 0 (build.ps1 PowerShell olduğu için Python derlemesine dahil değildir) |
| 12 | Release-notes bütünlüğü | **PASS** | Ana kökte `RELEASE_NOTES_*` yok; `release-notes/` **30 dosya** = 28 not (v0.1–v0.9 + vB-0.1–vB-0.5, TR/EN) + 2 indeks; indeks **14 sürüm**; Lab `release-notes/` **12 dosya** = 10 not (vB-0.1–vB-0.5 TR/EN) + 2 indeks |
| 13 | Ana link/dil kontrolü | **PASS** | Baseline **64 `.md`**, 32 tam çift, **64/64 switcher**, **656 göreli bağlantı**, **0 eksik**; taşınan eski notlardaki link düzenlemeleri yalnız `../` önekleri; bu rapor sonrası **65 `.md`**, 32 tam çift + 1 karşılıksız TR raporu, **656 bağlantı / 0 eksik** |
| 14 | Görseller | **PASS** | `docs/assets/` altında `sable-container-v2.{en,tr}.svg/.png`, `test-summary-vB-0.5.{en,tr}.png`, `fuzz-targets-vB-0.5.{en,tr}.png` var; README görsel bağlantıları çözülüyor; test/fuzz görselleri anlık görüntü olduğu açıkça yazılıyor |
| 15 | GitHub release gövde/tag uyumu | **PASS** | Ana repoda **14 release** (v0.1–v0.9 + vB-0.1–vB-0.5); başlıklar korunmuş, 14 gövde güncel taşınmış TR notlarıyla birebir; tümü `prerelease=true`; Lab'da vB-0.5 dahil 5 beta yayını var |
| 16 | Release artefaktı/checksum/provenance/imza | **FAIL — ORTA** | GitHub ana release'lerinin 14'ünde de asset sayısı **0**; Lab yayınlarında da asset yok. Repoda izlenen `*.sha256/checksum/provenance/.sig/.asc/.intoto/attestation` dosyası yok; CI yalnız SBOM artefaktı yüklüyor (`.github/workflows/ci.yml:49-53`), binary/checksum yayımlamıyor; `check_reproducible.py:64-76` yalnız iki hash yazdırıyor, beklenen hash'i sabitlemiyor. İmzalı sürüm/attestation yok |
| 17 | CI SBOM şema doğrulaması | **FAIL — ORTA** | `.github/workflows/ci.yml:43-53` SBOM'u üretip commit'le karşılaştırıyor ve artefakt yüklüyor; şema/jsonschema/içerik doğrulama adımı yok. Yerel denetimde şema 0 hata verdi, fakat CI gelecekte geçersiz SBOM regresyonunu yakalamaz |
| 18 | Windows CI kapsaması | **FAIL — DÜŞÜK-ORTA** | `ci.yml:13,56,67,76` ve `fuzz.yml:10` yalnız `ubuntu-latest`; Windows derlemesi, `scripts/build.ps1`, Windows'un 37 testi ve Windows'a özgü dosya/izin davranışı otomatik CI'da yok. Bu denetimde Windows'ta yerel olarak doğrulandı; aynı güvence CI'da yok |
| 19 | Üçüncü taraf aksiyon/cargo-fuzz pinleme | **FAIL — DÜŞÜK (sıkılaştırma)** | CI/audit `actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2`, `rustsec/audit-check@v2.0.0`, `EmbarkStudios/cargo-deny-action@v2.1.5` gibi tag'larla; commit SHA pinleme yok. `fuzz.yml:29` `cargo install cargo-fuzz --locked` sürümü sabit değil. Tedarik zinciri sertleştirmesi önerilir |
| 20 | README fuzz CI bağlantısı | **FAIL — DÜŞÜK (belge)** | `README.md:151-153` ve `README.tr.md:151-154` fuzz hedeflerinden hemen sonra CI yapılandırması olarak `.github/workflows/ci.yml`'ye bağlanıyor; fuzz workflow'u `.github/workflows/fuzz.yml` ve yalnız `workflow_dispatch`. Okuyucu yanlış workflow'a gider |
| 21 | ROADMAP güncelliği | **FAIL — DÜŞÜK (belge)** | `docs/ROADMAP.md:244-268` ve `docs/ROADMAP.en.md:250-274` hâlâ başlık "Devam eden/Ongoing vB-0.5 Beta"; 3. madde fuzz hedeflerini yalnız `inspect, decrypt, public_keys, identity, verify` diye sayıyor, vB-0.5 ile eklenen `valid_mutations` eksik. vB-0.5 yayınından sonra bu bölüm vB-0.6 backlog'una taşınmalı/güncellenmeli |
| 22 | `--force` hata yolu | **FAIL — DÜŞÜK-ORTA (veri kaybı riski)** | `src/main.rs:391-405`: `commit_temp`, mevcut çıktı varsa ve `--force` verilmişse önce `fs::remove_file(out)`, sonra `tmp.persist(out)` yapıyor. `persist`/rename başarısız olursa (ör. Windows'ta dosya kilidi, AV, disk hatası) eski çıktı silinmiş ve yeni çıktı yazılmamış olur. `--force` yokken çıktı korunuyor; başarılı `--force` davranışı beklenen |
| 23 | Kod/güvenlik statik incelemesi | **PASS (inceleme; garanti değil)** | `src/lib.rs` ve `src/main.rs` başında `#![forbid(unsafe_code)]`; `src/container.rs`, `identity.rs`, `signing.rs`, `mem.rs`, `main.rs` panik/doğrulama/hata yolları tarandı; yeni kritik/yüksek kod hatası bulunmadı. `allow`/`unwrap`/`expect` üretim yollarında sınırlı (iç invariant `expect`leri) |
| 24 | Ana+kök gizli malzeme kapsamı | **PASS (belgelenmiş sınırlarla)** | Kısa ömürlü CEK/KEK `LockedKey`; kimlik açmada plaintext `Zeroizing` → `LockedBuffer`; `shared_x/shared_ml/ikm` `Zeroizing` ve unlocked. Uzun ömürlü `Identity`/signing anahtarları, Argon2id belleği, parola `String` kopyaları, Windows ACL/DPAPI/HSM kapsam dışı; vB-0.3'ten beri bilinen ve belgelenen sınırlar |
| 25 | Lab vB-0.5 | **PASS** | Baseline `6a9793c`: `sl128` **0.2.2**; 7 kütüphane + 9 entegrasyon = **16/16**; Python **9/9**; fmt/clippy exit 0; link **68 md / 230 link / 0 eksik**; `decrypt_block_reduced_with_schedule` doğru ve `rounds <= ROUNDS` korunuyor; test 64 blok × 10 tur değerini kapsıyor |
| 26 | Lisans | **FAIL — DÜŞÜK (hukuki/ürünleşme, açıkça belgelenmiş)** | `README.md:255-258` / `README.tr.md:257-260`: lisans seçilmemiş, tüm haklar saklı; `Cargo.toml`'da `license` alanı yok. Teknik hata değil; kamuya açık dağıtım, ticari kullanım ve uzun vadeli kullanım için vB-0.6/v1.0 öncesi karar verilmeli |

## 2. Önem dereceli bulgular ve kanıt

### 2.1 ORTA — Release artefaktı, checksum, provenance ve imza yok

Kanıt: GitHub API'de ana repo 14/14 release'te `assets=[]`, Lab yayınlarında da asset yok; `git ls-files` ile izlenen checksum/provenance/imza/attestation dosyası bulunmadı; `.github/workflows/ci.yml:49-53` yalnız SBOM'u upload ediyor; `scripts/check_reproducible.py:52-76` iki yerel build'in SHA-256'sını yazdırıp eşitliğini kontrol ediyor, ancak hash'i yayımlanacak bir manifestte sabitlemiyor. Mevcut belgeler "imzalı sürüm yok" diyerek bunu dürüstçe kabul ediyor (`docs/ROADMAP.md:266-268`). Ancak vB-0.5 yayınlanmış bir beta; vB-0.6'da en azından:

- sürüm bazlı binary ve SHA-256 checksum dosyasının release asset olarak yayımlanması (Windows + Linux, varsa diğer hedefler);
- checksum/provenance'ın SBOM ve tag commit SHA'sına bağlanması;
- mümkünse sigstore/cosign veya GPG ile imza/attestation eklenmesi;
- `check_reproducible.py` hash'inin release notlarında/checksum manifestinde sabitlenmesi

önerilir. Bu, kullanıcıların indirdiği artefaktı yerel reprodüksiyon kontrolüne ve SBOM'a bağlayan eksik halkadır. **Yayın öncesi kapatılması gereken en önemli tedarik zinciri açığıdır.**

### 2.2 ORTA — CI'da SBOM şema doğrulaması yok

`.github/workflows/ci.yml:43-53` sırası: SBOM üret → commit'liyle `git diff --exit-code` → SBOM artefaktını yükle. Şema doğrulaması yok. Bu denetimde aynı SBOM, CycloneDX 1.5 şeması ve `jsonschema` ile doğrulandı: **0 hata**; 139 bileşen/140 node, 263 kenar, 0 sarkan, tüm bileşenlerde lisans var. Yani mevcut çıktı geçerli, fakat CI gelecekte üretilecek geçersiz bir SBOM'u (eksik alan, yanlış tip, bilinmeyen sürüm) yalnız "commit'le aynı" diye onaylar. CI'ya `jsonschema` + resmi CycloneDX 1.5 şema URI'sı ile bir doğrulama adımı eklenmeli. Ağ erişimi olmayan CI için şema dosyası repo içinde pinlenebilir.

### 2.3 DÜŞÜK-ORTA — `--force` çıktı yazımı atomik değil

`src/main.rs:391-405`:

```text
if out.exists() {
    if !force { return Err(...); }
    fs::remove_file(out)?;
}
tmp.persist(out).map_err(...)?;
```

`cmd_encrypt` (`:496`) ve `cmd_decrypt` (`:593`) aynı `commit_temp`'i kullanıyor. `--force` olmadan mevcut çıktının korunması doğru; ancak `--force` ile eski dosya persist'ten önce siliniyor. Özellikle Windows'ta antivirüs/dosya kilidi/disk dolu hatası gibi bir persist hatasında kullanıcı eski çıktıyı da yeni çıktıyı da kaybeder. Öneri: aynı dizinde geçici dosyayı atomik replace (`persist`/rename; platforma göre `ReplaceFileW`/uygun kütüphane) ile değiştirmek, desteklenmiyorsa eski dosyayı geçici yedeğe taşıyıp persist başarısızlığında geri yüklemek. Bu, normal akışı etkilemeyen düşük-orta bir hata yolu bulgusudur; `THREAT_MODEL` `--force` ile eski içeriğin kaybolacağını kullanıcıya zaten söylüyor, ancak buradaki risk başarısız yazma sonrası ek veri kaybıdır.

### 2.4 DÜŞÜK-ORTA — Windows CI kapsaması yok

`ci.yml` dört job'un tamamı `ubuntu-latest`; `fuzz.yml` de Ubuntu. `README`/release notları Windows'ta **37** test ve Unix'te **38** test olduğunu, Windows GNU için `scripts/build.ps1` gerektiğini söylüyor; bu denetimde Windows'ta yerel olarak doğrulandı. Fakat Windows'a özgü `build.ps1` PATH/TEMP mantığı, `cfg(windows)` dosya yolu/izin davranışı ve 37 testlik set CI'da koşmuyor. Windows'u desteklenen bir platform olarak iddia etmeye devam edilecekse `windows-latest` job'ı veya en azından `build.ps1 test --offline --locked` adımı eklenmeli; eklenemiyorsa destek matrisi ve manuel doğrulama sınırı README'de açıkça belirtilmeli.

### 2.5 DÜŞÜK — README fuzz CI bağlantısı yanlış workflow'a gidiyor

Baseline `README.md:150-153` fuzz hedeflerini anlattıktan sonra CI yapılandırması olarak `.github/workflows/ci.yml` hedefine bağlanıyor. Fuzz hedefleri `ci.yml`'de değil, `.github/workflows/fuzz.yml`'de (yalnız `workflow_dispatch`); `ci.yml` yalnız normal test/audit/deny/reproducible job'ları içeriyor. `README.tr.md:150-154` aynı sorunda. Bağlantı `fuzz.yml`'ye veya "CI: ci.yml; fuzz: fuzz.yml" biçiminde iki workflow'a yönlendirilmeli. Bu, kullanıcıyı yanlış bakım dosyasına götüren düşük önemli bir belge hatasıdır.

### 2.6 DÜŞÜK — ROADMAP'te vB-0.5 "Devam eden" bölümü ve eksik hedef listesi

`docs/ROADMAP.md:244-268` (EN `:250-274`) vB-0.5 yayınından sonra hâlâ "Devam eden vB-0.5 Beta — performans, yan kanal, bellek ve tedarik zinciri" başlığıyla duruyor; 3. maddede fuzz hedefleri beş adla sayılıyor (`inspect, decrypt, public_keys, identity, verify`) ve vB-0.5'te eklenen `valid_mutations` yok. Bu bölüm, yayın sonrası kalan işleri vB-0.6 backlog'una taşımıyorsa en azından başlığı "vB-0.6 planı" olmalı ve hedef listesi altı hedefi içermelidir; aksi hâlde belge ile gerçek proje durumu çelişir. (vB-0.4 notlarındaki "beş hedef" tarihsel olarak doğrudur; burada sorun güncel ROADMAP'teki devam eden iş listesidir.)

### 2.7 DÜŞÜK — tedarik zinciri sertleştirmesi: action'lar commit SHA'sına pinli değil, cargo-fuzz sürümü sürüklenebilir

`ci.yml`/`fuzz.yml` üçüncü taraf action'ları `@v4`, `@v2`, `@v2.0.0`, `@v2.1.5`, `@stable` gibi etiketlerle kullanıyor; etiketlerin mutable olması klasik CI tedarik zinciri riskidir. `fuzz.yml:29` `cargo install cargo-fuzz --locked` sürüm belirtmiyor; yeni yayınlanan cargo-fuzz davranışı fuzz smoke'u etkileyebilir. Repo içi bağımlılıklar `Cargo.lock` ile sabit; CI araçları için de commit SHA'sı ve araç sürümü pinlenmesi önerilir. Mevcut `cargo deny`/RustSec politikası kaynak kodu bağımlılıklarını kapsıyor, CI action'larını kapsamıyor.

### 2.8 DÜŞÜK / belgelenmiş — lisans seçilmemiş

`README.md:255-258` ve `README.tr.md:257-260` "No license has been selected yet / Henüz lisans seçilmedi; all rights reserved" diyor. `Cargo.toml`'da `license` yok ve `publish = false`. Bu bir güvenlik kodu hatası değildir ve belgelerde açıkça yazılıdır; ancak kamuya açık bir depo, SBOM ve olası kurumsal kullanım için lisans belirsizliği hukuki bir engeldir. vB-0.6/v1.0 öncesi lisans seçimi ve `LICENSE` dosyası, ayrıca SBOM kök bileşenine lisans eklenmesi değerlendirilmelidir.

## 3. Kod ve güvenlik incelemesi — ne doğru, ne sınırlı

- `src/lib.rs` ve `src/main.rs` başında `#![forbid(unsafe_code)]` var. `src/container.rs`, `identity.rs`, `signing.rs`, `mem.rs`, `main.rs` içindeki parmak izi/doğrulama/hata yolları tarandı; üretim kodunda kullanıcı girdisiyle ulaşılabilen bir `unwrap`/`expect`/panik yolu bulmadım. `container.rs:711,932`'deki `expect` yalnız imzalı/v2 modda `Some` olduğu iç sözleşmeye dayanır; `mem.rs` assert'i sabit boyut sınırı içindir.
- `verify_signature` yalnız Ed25519 + ML-DSA-65 imza transcript'ini doğrular; AEAD/çözülebilirlik/sahiplik/tazelik sağlamaz. `inspect` yalnız başlığı ayrıştırır ve imza doğrulamaz. `decrypt_with_info` v2 imzayı çözme sırasında doğrular; CLI `--from` verilmişse AES-GCM/decrypt tamamlandıktan sonra beklenen `SignerPublic` ile karşılaştırır ve geçici dosyayı ancak başarılıysa kalıcı çıktıya taşır. Bu davranış belgelerle tutarlı.
- Hibrit combiner `derive_kek` (`container.rs:359-392`) her iki paylaşılan sırrı, geçici X25519 açık anahtarını, ML-KEM ciphertext'ini, alıcının iki açık anahtarını ve `file_id`'yi HKDF-SHA-256'ya bağlıyor; `was_contributory` kontrolü var. Yeni bir kriptografik zafiyet bulmadım; bu bir dış kriptografik denetim değildir.
- Secret hijyeni: `LockedKey`/`LockedBuffer`, `shared_x`/`shared_ml`/`ikm` için `Zeroizing`, CEK/KEK kısa ömürlü kilitli tamponlar, kimlik açmada plaintext `Zeroizing` → `LockedBuffer` doğru. Uzun ömürlü `Identity`/signing anahtarları, Argon2id bellek alanı, OS kopyaları ve parola `Zeroizing<String>`'in kopyaları için tam garanti yok; `LockedKey` yalnız kullanılabilir payload'ı sıfırlar, hizalama dolgusu sırrı taşımaz. Windows ACL/DPAPI/TPM/HSM ve sabit zamanlılık kapsam dışı. Bunlar vB-0.3/vB-0.5'ten beri bilinen ve belgelenmiş sınırlardır.
- `deny.toml` wildcard'ları reddediyor, izinli registry'yi sınırlandırıyor; `cargo deny check` yalnız 12 duplicate uyarısı verdi. Duplicate'ler hata değil, fakat bağımlılık ağacını büyütür; politika gerekçesi/ileride tekilleştirme izlenmeli.

## 4. Test, QA ve script değerlendirmesi

- **Köprü testleri:** 37 Windows testinin tamamı geçti; 5 ACVP vektör testi, 4 CLI, 2 robustness, 9 roundtrip, 3 signing, 1 known_answer, 1 doc testi mevcut. `tests/known_answer.rs` sabitleri Sable-layer regresyon vektörleri (deterministik RNG ile unsigned-small, unsigned-boundary, signed-small); ACVP resmi vektörleri ayrı `tests/acvp.rs`'de. Sabitler “bağımsız KAT” olarak değil regresyon ağı olarak belgelenmiş; bu doğru.
- **Dayanıklılık:** `tests/robustness.rs` mutasyon/rastgele girdilerde `inspect`, `verify_signature`, `decrypt_with_info` çağırıyor; 1500 mutasyon + 600 rastgele + 2000 metin döngüsü belgelenmiş. Bu deterministic ağdır; kapsamlı libFuzzer campaign'i değildir.
- **Fuzz:** `fuzz/Cargo.toml` (baseline) altı `[[bin]]` hedefi (`inspect, decrypt, public_keys, identity, verify, valid_mutations`) içeriyor; `cargo metadata --no-deps` altı hedefi listeliyor; `fuzz/Cargo.lock` sable `0.5.0-beta.1`; `scripts/test_me.py` 43 kontrol PASS. `valid_mutations` kaynak mantığı geçerli imzalı fixture üzerine ilk `container.len()` baytı XOR'lar; boş girdi güvenli; gerçek sır kullanmaz. Uzun/coverage-guided fuzz bu denetimde çalıştırılmadı.
- **Scriptler:** `check_reproducible.py` aynı checkout'ta iki build'i karşılaştırıyor (kontrollü ortam; cross-machine kanıt değil) ve `--offline` destekliyor; `generate_sbom.py` `cargo metadata --locked` kullanıyor, deterministik üretim yapıyor, tüm 139 bileşende lisans alanı var; `test_me.py` 43 smoke kontrolü, sentetik veri/temporary dir, `--keep`/`--work-dir`/`--timeout` mevcut. `test_me.py` dar bir smoke'tur; negative kontroller yalnız çıkış kodu/başarı çıktısı yokluğuna odaklanır, stderr/JSON hata şeması/parmak izi uzunluğu kapsam dışıdır; bu artık `docs/TEST_ME.md:36-38` ve `.en.md:38-40`'ta açıkça yazılı.
- **CI:** `ci.yml` fmt, clippy, production tests, doc tests, release build, Test Me, SBOM generate+diff+upload, audit-check, deny, reproducible adımlarını içeriyor; `fuzz.yml` manuel workflow_dispatch altı hedefi çalıştırıyor. Eksikler: SBOM şema doğrulaması yok (§2.2), release binary/checksum artefaktı yok (§2.1), Windows job yok (§2.4), action'lar tag pinli (§2.7).

## 5. Lab vB-0.5 (baseline 6a9793c)

- `sl128` Cargo/lock sürümü **0.2.2**; `decrypt_block_reduced_with_schedule(cipher, &schedule, rounds)` doğru tanımlı, `decrypt_block_reduced` onu çağırıyor, `rounds <= ROUNDS` assert'i korunuyor. `reduced_decrypt_with_schedule_matches_one_shot` 64 rastgele blok × 10 tur değerini `[0,1,2,3,4,7,8,16,31,32]` kapsıyor; planlı/one-shot sonuçları orijinal düz metinle karşılaştırıyor.
- Rust **16/16** (7 kütüphane + 9 entegrasyon), Python **9/9**, fmt/clippy exit 0, link **68 md / 230 göreli link / 0 eksik**. README(.en) vB-0.5 (Courage), 16 test, release-notes linki, crate sürümü doğru; `release-notes/` 12 dosya (5 beta × TR/EN + 2 indeks); GitHub'da vB-0.1–vB-0.5 beş beta yayını var.
- Lab `sl128` deneysel araştırma kodudur, güvenlik iddiası yoktur ve üretim kullanımı önerilmez. Lab bağımsız deposu kendi CI'ına sahip (fmt, clippy, test, Python referansı, link kontrolü); ana Sable kodu Lab'a bağımlı değil. Lab'da da release artefaktı/checksum/provenance yoktur (araştırma deposu için daha düşük öncelik, ancak vB-0.6 tedarik zinciri politikasıyla uyumlu düşünülmeli).
- **Drift:** Lead denetim sırasında Lab `main`'i `c2a4558` (`vB-0.6 Beta (Bloo)` commit'i) yaptı; bu bölüm 6a9793c baseline'ıdır, c2a4558'in yeni test/release notları bu denetim kapsamında değildir.

## 6. vB-0.6 ve yayın öncesi kapatılması gerekenler (öncelik sırası)

1. **[P0 — tedarik zinciri] Release artefaktı + checksum + provenance + imza:** vB-0.5'te yayımlanmış release'lerde hiç asset yok (§2.1). vB-0.6'da release binary (Windows + Linux), SHA-256 manifesti, SBOM ilişkisi ve mümkünse imzalı attestation eklenmeli; release tag'inin işaret ettiği commit ile artefakt hash'i tek yerde doğrulanabilir olmalı.
2. **[P1 — CI] SBOM şema doğrulaması:** CI'ya resmi CycloneDX 1.5 şemasıyla doğrulama eklenmeli; bugünkü SBOM 0 hata veriyor ama regresyon kapısı yok (§2.2).
3. **[P1 — hata yolu] `--force` atomik olmayan çıktı değişimi:** `src/main.rs:391-405` eski çıktıyı persist'ten önce siliyor; platforma uygun atomik replace/backup-restore ile veri kaybı penceresi kapatılmalı (§2.3).
4. **[P1 — QA] Windows CI job'ı veya açık platform matrisi:** en az `build.ps1 test --offline --locked` Windows'ta otomatik koşmalı; yoksa README'de Windows testlerinin yalnız yerel/manüel olduğu belirtilmeli (§2.4).
5. **[P2 — belge] README fuzz CI linki ve ROADMAP vB-0.5 "Devam eden" bölümü** düzeltilmeli (§2.5–2.6).
6. **[P2 — tedarik zinciri sertleştirme] Action'lar commit SHA'sına, cargo-fuzz sürümü sabit sürüme pinlenmeli** (§2.7); lisans seçimi ve `LICENSE`/SBOM kök lisansı v1.0 öncesi karara bağlanmalı (§2.8).

## 7. Kalan riskler ve sınırlar

- Bu rapor bir **kod incelemesi + çalıştırılmış yerel test/derleme denetimi**dir; bağımsız dış güvenlik denetimi değildir. Kriptografik tasarımın uzman incelemesi, uzun/coverage-guided fuzz kampanyası, SMT/formel analiz, yan kanal ölçümü ve farklı platform/derleyici matrisi yapılmadı.
- `verify_signature` yalnız imza transcript'ini doğrular; AEAD/çözülebilirlik/sahiplik/tazelik sağlamadığı, `inspect`'in imza doğrulamadığı, `decrypt_with_info`'nun imzayı AEAD/çözme ile birlikte ele aldığı belgelerle uyumlu. Kütüphane API'sini doğrudan kullananlar `--from`/pinleme ve çıktıyı ancak tam doğrulama sonrası kalıcı yazma sorumluluğunu taşır.
- Bilinen ve belgelenmiş sınırlar: uzun ömürlü `Identity`/signing anahtarları kilitli değil; Argon2id belleği/OS kopyaları için tam zeroize garanti yok; `LockedKey` yalnız usable payload'ı sıfırlar; Windows ACL/DPAPI/TPM/HSM ve sabit zamanlılık kapsam dışı; en iyi çaba bellek kilidi; parola gücü kullanıcı sorumluluğu (CLI en az 8 karakter, varsayılan Argon2id 19 MiB/t=2/p=1); yedekleme/kurtarma/anahtar rotasyonu yok.
- vB-0.6 hazırlığı sırasında ana worktree ve Lab `main` değişti (bkz. başlık drift notu); bu raporun 9d56e53/6a9793c dışındaki yeni değişiklikler için geçerli olduğu iddia edilemez. vB-0.6 değişiklikleri ayrıca doğrulanmalıdır.
- CI koşuları bu ortamda gözlemlenmedi; yerel Windows testleri ve Linux hedefine `cargo check` alındı. GitHub API'de 14 release varlığı ve gövde eşleşmesi doğrulandı; asset sayısı 0'dı. CI action'larının dış servis kesintileri/üçüncü taraf sürüm kayması ve tedarik zinciri ihlalleri bu denetimin dışındadır.

**Sonuç:** vB-0.5 baseline'ında test/QA ve belge-link bütünlüğü güçlü: 37/37 Windows testi, 43 Test Me, 16/16 Lab, SBOM üretimi/şeması (yerel) ve reprodüksiyon geçti; 64/64 dil değiştiricisi ve 656 göreli bağlantıda eksik yok. Kritik veya yüksek önemli bir kriptografik/üretim-kodu hatası bulmadım. vB-0.6 için öncelikli kapatılması gerekenler: **release binary/checksum/provenance/imza eksikliği (ORTA)**, **CI SBOM şema doğrulaması eksikliği (ORTA)**, **`--force` atomik olmayan yazma (DÜŞÜK-ORTA)**, **Windows CI kapsaması (DÜŞÜK-ORTA)** ve ardından README/ROADMAP belge düzeltmeleri, CI araç pinleme ve lisans seçimidir. vB-0.5 zaten yayınlandığından bu bulgular geriye dönük değişiklik değil, vB-0.6 ve sonrası için kayda geçen açıklardır.
