# Sable v0.3.0-alpha.1 — Bağımsız Doğrulama Raporu (v0.3 turu)

> **Türkçe** | [English](independent-verification-v0.3.en.md)

- **Tarih:** 2026-12-20, 02:37–02:42 (+03:00)
- **Dal / commit:** `main`; `HEAD = 37ff1fe9e02fc081fdf2fb167ab00409e41cfcfd` (`docs: simplify README, add English/Turkish versions and remove process meta`). v0.3 değişiklikleri commit edilmemiş çalışma ağacında.
- **Durum:** 9 izlenen dosya değişmiş (`CHANGELOG.md`, `Cargo.lock`, `Cargo.toml`, `README.md`, `README.tr.md`, `SECURITY.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `docs/THREAT_MODEL.md`); yeni dosyalar: `.github/workflows/{ci,fuzz}.yml`, `fuzz/` (Cargo.toml, Cargo.lock, README, 3 hedef), `tests/acvp.rs`, `tests/robustness.rs`, `tests/vectors/` (2 JSON + README), `RELEASE_NOTES_v0.3.0-alpha.1.md`. Release notes 02:37:38'de oluştu; aşağıdaki sonuçlar 02:39–02:42 arası hâle aittir. `src/` ve `scripts/` bu turda değişmemiş.
- **Yöntem:** Yalnızca okuma, kod/veri incelemesi ve test/lint çalıştırma; ayrıca ACVP kaynağını GitHub'dan salt-okunur olarak doğrulama. Yalnızca bu rapor dosyası oluşturuldu. Testlerin geçmesi güvenlik kanıtı değildir.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Dal/commit ve çalışma ağacı tespiti | PASS | `main`, `37ff1fe`, değişiklikler commit'siz |
| 2 | Kök testleri (31 bekleniyor) | **PASS** | `.\scripts\build.ps1 test --offline --quiet`: 7 birim + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **31/31**, exit 0 |
| 3 | Kök clippy + fmt | **PASS** | `.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings` exit 0; `cargo fmt --check` exit 0 |
| 4 | Lab testleri (14 bekleniyor) + clippy + fmt | **PASS** | 7 kütüphane + 7 entegrasyon = **14/14**; `cargo clippy --offline --all-targets --quiet -- -D warnings` exit 0; `cargo fmt --check` exit 0 |
| 5 | ACVP vaka sayıları | **PASS** | ML-KEM-768: 25 keyGen + 25 encapsulation + 10 decapsulation = **60**; ML-DSA-65: 25 keyGen + 15 sigGen + 15 sigVer = **55**; toplam **115** |
| 6 | ACVP kaynağı ve filtreler | **PASS** | GitHub commit'i ve ham dosyalar doğrulandı; yerel SHA-256'lar README ile aynı; seçilen gruplar upstream gruplarıyla birebir eşit (§2) |
| 7 | ACVP testlerinin anlamlılığı | **PASS** (bir kapsam boşluğu var) | Assertion'lar gerçek çıktıyı/kabul-reddi karşılaştırıyor; ML-DSA keyGen'de vektördeki `sk` karşılaştırılmıyor (§2.3) |
| 8 | `tests/robustness.rs` anlamlılığı | **PASS** | Panik test harness'ını düşürür; 1500 mutasyon + 600 rastgele + 2000 bozuk metin; hatalar yutuluyor ama panik yutulmuyor (§3) |
| 9 | Fuzz hedeflerinin kaynak incelemesi | PASS (statik) | 3 hedefin API kullanımı ve `#![no_main]`/`fuzz_target!` yapısı doğru görünüyor; bu ortamda derlenip çalıştırılmadı (§4) |
| 10 | `fuzz/Cargo.lock` güncelliği | **FAIL (düşük)** | Lockfile'da `sable 0.2.0-alpha.1`; kök `Cargo.toml` 0.3.0-alpha.1. `cargo metadata --manifest-path fuzz/Cargo.toml --offline --locked` exit 101 (§4.1) |
| 11 | CI workflow'ları ve audit izni | PASS (küçük sertleştirme notu) | YAML geçerli; `rustsec/audit-check@v2.0.0` README'si `checks: write` istiyor, workflow'da var; `checks: write` tüm workflow'a verilmiş (§4.2) |
| 12 | Cargo.lock değişiklikleri | **PASS** | `ml-kem 0.2.3` aynı sürüm, yalnız `deterministic` özelliği açık; `serde_json 1.0.157` dev-dependency ve yeni `itoa`, `memchr`, `zmij`; başka kripto paketi eklenmemiş (§5) |
| 13 | Sürüm ve belge tutarlılığı | PASS (iki küçük eksik) | `Cargo.toml` 0.3.0-alpha.1; README/README.tr/SECURITY/ARCHITECTURE/ROADMAP/THREAT_MODEL/CHANGELOG/RELEASE_NOTES v0.3'ü anlatıyor; README'ler v0.3 notlarını listelememiş, ROADMAP hâlâ 🚧 (§6) |
| 14 | Göreli bağlantılar | **PASS** | Bu rapor eklendikten sonra 30 Markdown dosyası, **136 göreli bağlantı, 0 eksik** (§6) |

**Genel:** Testler, ACVP vaka sayıları, vektörlerin kaynağı/filtreleri ve CI tanımları büyük ölçüde doğru ve anlamlı. Kritik veya orta-yüksek önemli bir kod/vektör hatası bulmadım. Kalan bulgular düşük önemlidir: bayat `fuzz/Cargo.lock`, ACVP keyGen'de `sk` alanının kullanılmaması, workflow izinlerinin gereğinden geniş kapsamı ve iki küçük belge eksiği.

## 2. ACVP vektörleri: kaynak, filtreler ve testler

### 2.1 Kaynak doğrulaması

`tests/vectors/README.md:5-13` kaynağı `usnistgov/ACVP-Server`, commit `c719d09ba78c58c8a2083f0967c23fafb2e088bc`, `gen-val/json-files/` altındaki beş `internalProjection.json` dosyası olarak veriyor. Bağımsız kontrol:

- GitHub API'de bu commit SHA'sı mevcut: `c719d09ba78c58c8a2083f0967c23fafb2e088bc`, mesaj `RELEASE/v1.1.0.44` (commit tarihi API'de 2026-12-01).
- Beş upstream dosyası aynı commit'ten `raw.githubusercontent.com` üzerinden indirildi (salt-okunur, bellekte). Yerel dosyaların SHA-256'sı README'deki değerlerle birebir aynı:
  - `ml_kem_768_acvp.json` (518.514 B): `eaaf65503cb9f3cadb2b860072cc263dd1eb81a895c22c590ae57b2b746bdefa`
  - `ml_dsa_65_acvp.json` (1.114.139 B): `dac4e08bf3b7762b2bd2abbf33e756bf7d96d52fa1b791f22a60e826ce8d0a59`
- Upstream kaynak dosyalarının SHA-256'ları (bilgi için): `ML-KEM-keyGen-FIPS203/internalProjection.json` `1708c2d5…a56d713`; `ML-KEM-encapDecap-FIPS203/internalProjection.json` `42d4cf08…e75f055`; `ML-DSA-keyGen-FIPS204/internalProjection.json` `d4f2771f…b8ac9c8c`; `ML-DSA-sigGen-FIPS204/internalProjection.json` `ba88872c…6b0d3b6`; `ML-DSA-sigVer-FIPS204/internalProjection.json` `4854f792…5fe9173a`.

### 2.2 Filtre doğrulaması

Yerel JSON'lar üst düzeyde özgün alanların yerine `source`, `commit`, `retrieved`, `note`, `sections` taşıyor; `testGroups` kayıtları aşağıdaki seçimlerle **birebir** upstream'den alınmış. Python dict eşitliği ile beş grubun tamamı `local_group == upstream_group` verdi:

- ML-KEM `keyGen`: upstream tgId 2, `parameterSet=ML-KEM-768`, 25 test (upstream'deki 512/768/1024 gruplarından yalnız 768).
- ML-KEM `encapDecap`: tgId 2 (`encapsulation`, 25 test) ve tgId 5 (`decapsulation`, 10 test) — 768'e ait; `decapsulationKeyCheck`/`encapsulationKeyCheck` grupları dışlanmış.
- ML-DSA `keyGen`: tgId 2, `ML-DSA-65`, 25 test.
- ML-DSA `sigGen`: tgId 3, `ML-DSA-65`, `signatureInterface=external`, `preHash=pure`, `deterministic=true`, 15 test. Pre-hash, internal-interface, randomized ve diğer parametre setleri dışlanmış.
- ML-DSA `sigVer`: tgId 3, `ML-DSA-65`, `external`, `pure`, 15 test. Upstream'de aynı grupta 3 `testPassed=true` ve 12 `false` var: 3 geçerli; bozuk imza nedenleri `modified signature - hint/commitment/z` (3'er) ve `modified message` (3). KEM decap grubunda 5 geçerli + 5 `modified ciphertext` var.

Yani README'deki "yalnız ilgili parametre setleri; orijinal testGroups kayıtları aksi değiştirilmeden" ifadesi doğru; filtreler hedeflenen kümeleri tam seçiyor. Vektörler gerçekten resmi ACVP-Server commit'inden geliyor; testlerin saydığı 115 vaka JSON'daki test sayılarıyla uyuşuyor.

### 2.3 `tests/acvp.rs` ne kontrol ediyor?

Beş testin tamamı gerçek assertion'lar içeriyor ve geçti (toplam 0,32 s):

1. `ml_kem_768_keygen_matches_nist_acvp` (`acvp.rs:42-70`): her vektör için `d,z`'den `MlKem768::generate_deterministic` ile üretilen `dk` ve `ek` baytlarını beklenenle karşılaştırıyor; 25 vaka sayılıyor. Anlamlı.
2. `ml_kem_768_encapsulation_and_decapsulation_match_nist_acvp` (`:72-132`): encapsulation'da vektördeki `ek` ve `m` ile deterministik `encapsulate_deterministic` çalıştırıp şifreli metin `c` ve paylaşılan sır `k`'yi karşılaştırıyor (25). Decapsulation'da vektördeki `dk` ve `c` ile `decapsulate` çağırıp `k`'yi karşılaştırıyor (10; 5 geçerli + 5 bozuk şifreli metin). Bozuk şifreli metinlerde `decapsulate` `Err` dönseydi `.unwrap()` testi düşürürdü; yanlış örtük-reddetme sırrı da `k` karşılaştırmasında düşerdi. Yani implicit rejection gerçekten sınanıyor. Küçük not: `testPassed` alanı bu testte ayrıca assert edilmiyor; doğrulama beklenen `k` eşitliğine dayanıyor.
3. `ml_dsa_65_keygen_matches_nist_acvp` (`:134-163`): vektördeki `seed`'den `SigningKey::<MlDsa65>::from_seed` ile üretilen doğrulama anahtarının kodlamasını `pk` ile karşılaştırıyor; 25 vaka. **Kapsam notu:** vektörlerde `sk` alanı da var (test anahtarları `sk` içeriyor), ancak bu test `signing_key.to_bytes()`'ı vektördeki `sk` ile değil, girdi `seed`'i ile karşılaştırıyor (`:153-158`). Yani `pk` doğru sınanıyor; genişletilmiş gizli anahtarın ACVP beklenen kodlamasıyla eşitliği bu testte kontrol edilmiyor.
4. `ml_dsa_65_siggen_matches_nist_acvp` (`:165-210`): yalnız `external/pure/deterministic=true` gruplarını alıyor; vektördeki genişletilmiş `sk`'den `ExpandedSigningKey::from_expanded` (test amaçlı, deprecated allow) kuruyor; `pk`'yi doğruluyor; `sign_deterministic(message, context)` imzasını vektördeki `signature` ile karşılaştırıyor ve ayrıca `verify_with_context` ile doğruluyor. 15 vaka. Anlamlı ve bağlamı da kapsıyor.
5. `ml_dsa_65_sigver_matches_nist_acvp` (`:212-247`): vektördeki `pk`, `signature`, `message`, `context` ile `actually_valid` hesaplayıp `testPassed` ile karşılaştırıyor; 15 vaka, 3'ü geçerli. Anlamlı kabul/ret testi.

**Değerlendirme:** ACVP testleri gerçek ve anlamlı; ancak doğrudan `ml-kem 0.2.3` ve `ml-dsa 0.1.3` bağımlılıklarını sınıyor, Sable'ın kendi konteyner/imza birleştirmesini değil. RELEASE_NOTES `:31-34` ve README bunu doğru biçimde "uygulama doğrulaması; tam ACVP/FIPS sertifikasyonu değil" diye sınırlandırıyor. Testler Sable'ın kendi deterministic KAT'ı değildir.

## 3. `tests/robustness.rs`

İki test var: `random_and_mutated_inputs_never_panic` ve `malformed_public_key_text_never_panics`. İlk test `Identity::generate()` + `encrypt_signed` ile geçerli bir v2 konteyner üretiyor; deterministik SplitMix64 (`Rng`, sabit tohum) ile 1500 kez `mutate` uyguluyor: bit çevirme, kesme, ekleme, silme, dilim kopyalama, 4 bayt değiştirme, boşaltma (`:39-80`). Her mutasyon `inspect` ve `decrypt_with_info`'ya veriliyor (`:95-104`). Ardından 0–599 bayt arası 600 rastgele girdi aynı fonksiyonlara veriliyor (`:106-111`). İkinci test 2000 rastgele metni `RecipientPublic::decode_text` ve `SignerPublic::decode_text`'e, ayrıca belirli uzunluklarda rastgele baytları `from_bytes`/`decode_text`'e veriyor (`:114-135`). Toplam süre 8,25 s.

Testler `catch_unwind` kullanmıyor; ancak bir fonksiyon panik atarsa Rust test harness'ı testi başarısız sayar, dolayısıyla panik gerçekten yakalanır. Hataların (`Result::Err`) yutulması burada amaçlanan "panik olmaması" ölçütüyle tutarlı. Testler deterministik ve hızlı bir regresyon ağı; coverage-guided değil, giriş alanının büyük kısmı erken `Format`/`Authentication` dönüşüne gidebilir. `fuzz/` hedeflerinin yerine geçmez; belge de bunu söylüyor. Küçük kod notu: `:102-103`'teki "Ensure the input itself remains untouched" yorumunun altındaki `input.clear()` bir assertion değildir; sadece yerel tamponu temizler (işlevsel hata değil).

## 4. Fuzz hedefleri ve CI workflow'ları

### 4.1 Hedefler ve `fuzz/Cargo.lock`

Üç hedef de yapı olarak doğru: `inspect` `&mut cursor` ile `sable::inspect`'i; `decrypt` `OnceLock<Identity>` ile bir kez kimlik üretip `decrypt_with_info`'yu `std::io::sink()` üzerine; `public_keys` `RecipientPublic`/`SignerPublic` için `from_bytes` ve UTF-8 ise `decode_text` çağırıyor. `fuzz/Cargo.toml` hedefleri `[[bin]]` olarak tanımlıyor, `libfuzzer-sys = "=0.4.7"` ve `sable = { path = ".." }`. `fuzz/.gitignore` corpus/artifacts/coverage/target'ı dışlıyor. **Bu ortamda fuzz hedefleri derlenmedi/çalıştırılmadı** (Windows GNU + libfuzzer-sys bilinen bağlama sınırı; nightly/cargo-fuzz da bu turda çalıştırılmadı); yalnızca statik inceleme yapıldı. `fuzz/Cargo.lock` `libfuzzer-sys 0.4.7` ve `sable-fuzz` kayıtlarını içeriyor.

**Bulgu (düşük): `fuzz/Cargo.lock` bayat.** `fuzz/Cargo.lock` içindeki `sable` paketi hâlâ `version = "0.2.0-alpha.1"` diyor; kök `Cargo.toml` ise `0.3.0-alpha.1`. `cargo metadata --manifest-path fuzz/Cargo.toml --offline --locked` ve `cargo tree --manifest-path fuzz/Cargo.toml --offline --locked` "cannot update the lock file ... because --locked was passed" diyerek exit 101 verdi. Normal `cargo +nightly fuzz run` (locked değil) CI'da ağ varken kilit dosyasını güncelleyebilir; ancak `--locked`/çevrimdışı kullanımda veya temiz ağaç beklentisinde kırılır. Yayından önce `fuzz/Cargo.lock` kök sürümle yeniden üretilip commit edilmeli. (Kök `Cargo.lock` bu sorundan etkilenmiyor.)

### 4.2 Workflow'lar

- `.github/workflows/ci.yml` YAML'i geçerli (PyYAML 6.0.5 ile ayrıştırıldı). Ubuntu'da stable Rust + rustfmt/clippy kuruyor; fmt, clippy `-D warnings`, `cargo test --all-targets`, `cargo test --doc`, lab fmt/clippy/testleri ve `cargo build --release` adımları var. `cargo test --all-targets` ACVP ve robustness testlerini de kapsar; doc testi ayrıca koşuluyor. `rustsec/audit-check@v2.0.0` README'si (v2.0.0 etiketi) granüler izin olarak `checks: write` (check oluşturmak için) ve `issues: write` (yalnızca zamanlanmış koşularda issue için) listeliyor; workflow üst düzeyinde `contents: read` + `checks: write` var, token `secrets.GITHUB_TOKEN` olarak veriliyor. Bu, check oluşturmak için yeterli; fork PR'larında GitHub token'ı check yazamaz, action README'si stdout'a düşeceğini belirtiyor. Bu ilk CI koşusunun gerçek GitHub sonucu burada gözlemlenmedi.
- **Sertleştirme notu (düşük):** `checks: write` izni tüm workflow'a (test job'ı dâhil) verilmiş; en az yetki için yalnız `audit` job'una taşınmalı. Ayrıca `rustsec/audit-check@v2.0.0` bir etikete pinli (SHA'ya değil); tedarik zinciri için SHA pinleme düşünülebilir.
- `.github/workflows/fuzz.yml` YAML'i geçerli; `workflow_dispatch` ile manuel, `contents: read`, Ubuntu'da nightly + `cargo install cargo-fuzz --locked`, sonra üç hedef için `cargo +nightly fuzz run "$target" -- -max_total_time=... -max_len=1048576 -rss_limit_mb=4096`. Argüman biçimleri libFuzzer/cargo-fuzz ile uyumlu görünüyor; yol `fuzz` crate'inin kök deposundadır. Ubuntu'da bağlanabilirlik beklenir, ancak **workflow bu ortamda çalıştırılmadı**; ilk koşu doğrulanmadı. Fuzz smoke otomatik push/PR tetikleyicisi değil, yalnızca manuel.

## 5. Cargo.lock değişiklikleri ve çevrimdışı derleme

`Cargo.toml`: sürüm 0.3.0-alpha.1; `ml-kem = { version = "0.2.3", features = ["zeroize", "deterministic"] }`; `[dev-dependencies] serde_json = "1.0"`. `cargo tree --offline -e features -i ml-kem` etkin özelliklerde `deterministic`, `zeroize`, `std`, `default` gösteriyor; paket sürümü değişmemiş. `Cargo.lock` farkı yalnız: `sable` sürümü, `sable` bağımlılık listesine `serde_json`, ve yeni `serde_json 1.0.157` + `itoa 1.0.19` + `memchr 2.8.4` + `zmij 1.0.23` kayıtları. Bu, test amaçlı JSON ayrıştırma için beklenen ekleme; yeni bir kriptografik bağımlılık yok. `cargo test --offline --quiet` tüm kök testleriyle exit 0 verdi; çevrimdışı testler geçiyor. Fuzz lockfile istisnası §4.1'dedir.

## 6. Belge tutarlılığı ve bağlantılar

- Sürüm: `Cargo.toml` ve `Cargo.lock` 0.3.0-alpha.1; `RELEASE_NOTES_v0.3.0-alpha.1.md`, `CHANGELOG.md` en üst bölüm, `README.md`, `README.tr.md`, `SECURITY.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `docs/THREAT_MODEL.md` v0.3'ten söz ediyor.
- Test sayıları: README/README.tr "31 üretim testi" diyor; CHANGELOG `:38-39`, ARCHITECTURE `:201-202`, RELEASE_NOTES `:85` dağılımı (7+5+4+2+9+3+1) doğru. Lab 14 testi doğru. `tests/acvp.rs` 5 test, `tests/robustness.rs` 2 test.
- ACVP iddiaları: RELEASE_NOTES `:12-34` testlerin yalnız `ml-kem`/`ml-dsa` bağımlılıklarını sınadığını, FIPS 140-3/ACVP sertifikasyonu olmadığını açıkça söylüyor. README `:100-108` "official NIST ACVP vector tests" ile "not a security proof or a FIPS certification" ayrımını koruyor. `SECURITY.md` "resmi tam ACVP doğrulaması, kapsamlı fuzzing kampanyası ve yan kanal ölçümü yok" diyor; tutarlı.
- Küçük eksik (düşük): `README.md:117` ve `README.tr.md:118` Belgeler bölümü yalnız `RELEASE_NOTES_v0.2.0-alpha.1.md` bağlantısını listeliyor; mevcut `RELEASE_NOTES_v0.3.0-alpha.1.md` listede yok (dosya var ve bağlantılar sağlam). `docs/ROADMAP.md:12` v0.3.0-alpha.1 satırını hâlâ 🚧 ile gösteriyor; sürüm notu/CHANGELOG yayınlanmış gibi ise yayın anında ✅ yapılmalı veya "yayın öncesi" olarak netleştirilmeli.

**Bağlantı taraması:** Bu rapor oluşturulmadan önce 29 Markdown dosyası, 136 göreli bağlantı vardı; tek eksik `RELEASE_NOTES_v0.3.0-alpha.1.md` içinden bu rapora (`lab/docs/research/independent-verification-v0.3.md`) giden bağlantıydı. Rapor oluşturulduktan sonra yapılan son tarama: **30 Markdown dosyası, 136 göreli bağlantı, 0 eksik**. Kod blokları/satır içi kod dışlandı; HTTP(S) bağlantıları sayılmadı. Yeni `fuzz/README.md`, `tests/vectors/README.md`, `RELEASE_NOTES_v0.3.0-alpha.1.md`, workflow ve `README.tr.md` bağlantıları dâhil tümü çözülüyor.

## 7. Kalan riskler ve öneriler

- **Düşük — fuzz kilit dosyası:** `fuzz/Cargo.lock`'u kök 0.3.0-alpha.1 ile yeniden üretip commit edin; aksi hâlde `--locked` fuzz/paket komutları kırık, CI lockfile'ı değiştirebilir.
- **Düşük — ACVP keyGen kapsamı:** `tests/acvp.rs:147-158` ML-DSA keyGen'de vektördeki `sk` alanını karşılaştırmıyor; yalnız `pk` ve seed roundtrip'i var. Mümkünse `sk` kodlaması da beklenenle karşılaştırılmalı (veya bunun bilinçli kapsam dışı olduğu belgeye yazılmalı).
- **Düşük — CI izinleri:** `checks: write` yalnız `audit` job'ına verilmeli; `rustsec/audit-check` SHA'ya pinlenmeli. Fuzz smoke workflow'unun ilk Ubuntu koşusu bu ortamda doğrulanamadı; `workflow_dispatch` ile bir kez çalıştırılıp sonuç kontrol edilmeli.
- **Düşük — belge:** README'lerin Belgeler listesine v0.3 sürüm notu eklenmeli; ROADMAP'daki v0.3 durumu yayın durumuyla eşitlenmeli.
- **Test kapsamı:** `tests/robustness.rs` deterministik regresyon ağıdır; fuzz kampanyası değildir. Fuzz hedefleri bu turda yalnızca okundu; derleme/bağlama/çalıştırma bağımsız doğrulanamadı (bilinen Windows GNU/libFuzzer sınırı). ACVP testleri upstream primitifleri doğrular; Sable'ın kendi protokolü/signature transcript'i için kapsam önceki sürümlerdeki roundtrip/signing testlerine dayanır.
- **Değişmeyen riskler:** v0.3 yeni kullanıcı özelliği getirmez; önceki raporlardaki alpha riskleri (bağımsız denetim yok, imza isteğe bağlı, PKI/iptal/tazelik yok, kütüphane düzeyinde kısmi çıktı, yan kanal/fuzzing kampanyası yok, SL-128 deneysel) geçerlidir. ACVP vektörlerinin geçmesi güvenlik kanıtı veya FIPS sertifikası değildir.

**Sonuç:** İstenen test/lint/KAT/bağlantı kontrolleri başarılı; ACVP vektörlerinin resmi kaynağı, filtresi ve vaka sayıları bağımsız olarak doğrulandı. Bulunan kalan sorunlar yukarıdaki düşük önemli maddelerdir; bunların dışında yeni bir kritik kod veya güvenlik hatası bulunmadı.

---

## Addendum — düzeltme doğrulaması (2026-12-20, 02:40–02:41 +03:00)

**Durum:** Dal `main`, `HEAD = 37ff1fe`; yeni commit yok, düzeltmeler commit edilmemiş çalışma ağacında. Yalnızca bu rapor dosyası değiştirildi.

| Önceki düşük bulgu | Düzeltmenin doğrulanması | Sonuç |
|---|---|---|
| §4.1 `fuzz/Cargo.lock` bayat | Lockfile'daki `sable` artık `version = "0.3.0-alpha.1"`. `fuzz/Cargo.toml:11` `libfuzzer-sys = "0.4"` diyor; lock ve `cargo tree --offline --locked` çözümü `libfuzzer-sys v0.4.7`. `cargo metadata --manifest-path fuzz/Cargo.toml --offline --locked` **exit 0**; `cargo tree --manifest-path fuzz/Cargo.toml --offline --locked --depth 1` da exit 0 ve `sable-fuzz → libfuzzer-sys 0.4.7, sable 0.3.0-alpha.1` gösteriyor. | **PASS** |
| §2.3 ML-DSA keyGen `sk` alanı | `tests/acvp.rs:159-166`: `#[allow(deprecated)]` altında `signing_key.expanded_key().to_expanded()` ile üretilen genişletilmiş gizli anahtar, vektördeki `sk` alanıyla `assert_eq!` ediliyor; `pk` ve seed roundtrip kontrolleri de duruyor. ACVP testleri 5/5 geçti. | **PASS** |
| §4.2 `checks: write` kapsamı | `.github/workflows/ci.yml`: workflow düzeyinde yalnız `contents: read`; `audit` job'ında ayrıca `checks: write` var; `test` job'ı artık yazma izni almıyor. YAML geçerli. | **PASS** |
| §6 README v0.3 sürüm notu bağlantısı | `README.md:117` ve `README.tr.md:118` artık `RELEASE_NOTES_v0.3.0-alpha.1.md` bağlantısını da içeriyor (v0.2 bağlantısı korunmuş). | **PASS** |
| §6 ROADMAP durumu | `docs/ROADMAP.md:12`: `v0.3.0-alpha.1` satırı artık ✅. | **PASS** |
| §3 robustness yorumu/`input.clear()` | `tests/robustness.rs:95-101`: yanıltıcı yorum ve `input.clear()` kaldırılmış; `let input = mutate(...)` ve doğrudan `inspect`/`decrypt_with_info` çağrıları kalmış. | **PASS** |

**Yeniden çalıştırılan kontroller:** Kök `.\scripts\build.ps1 test --offline --quiet` → 7 birim + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **31/31**, exit 0; `.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings` exit 0; `cargo fmt --check` exit 0. Lab `cargo test --offline --quiet` → 7 + 7 = **14/14**, exit 0; lab clippy `-D warnings` exit 0; lab `cargo fmt --check` exit 0. Bağlantı taraması: 30 Markdown dosyası, **138 göreli bağlantı, 0 eksik** (README'lere eklenen iki sürüm notu bağlantısıyla 136'dan 138'e çıktı).

**Kalan durum:** Rapordaki düşük bulguların tamamı kapatıldı; yeni bir sorun bulunmadı. Değişmeyen doğrulama sınırı: GitHub Actions workflow'ları (CI ve özellikle manuel fuzz smoke) bu ortamda çalıştırılmadı; fuzz hedefleri yalnızca statik incelendi ve yerel Windows-GNU libFuzzer bağlama sınırı belgelerde açıkça yazılı. `rustsec/audit-check@v2.0.0` hâlâ bir etikete pinli (SHA'ya değil); bu, işlevsel bir hata olmayan isteğe bağlı tedarik zinciri sertleştirme notudur. Asıl rapordaki genel alpha riskleri ve "ACVP/test geçmesi güvenlik kanıtı değildir" değerlendirmesi aynen geçerlidir.

---

## Addendum — RUSTSEC-2026-0620 (2026-12-20, 02:52 +03:00)

**Durum:** `main`, `HEAD = dc139cd225152beda3d81251aeeafec1dcc1c1ea` (`fix(deps): upgrade dalek crates for RUSTSEC-2026-0620`). Çalışma ağacı bu inceleme başında temizdi; yalnızca bu rapor dosyası değiştirildi.

**Bağımlılık düzeltmesi.** `Cargo.toml:21,30`: `ed25519-dalek 3.0.0`, `x25519-dalek 3.0.0`. `Cargo.lock` içinde `curve25519-dalek` için tek kayıt var: **5.1.0** (checksum `94c1aa5a…fff516f`). `cargo tree --offline -i curve25519-dalek` yalnız `curve25519-dalek v5.1.0` gösteriyor; onu kullananlar `ed25519-dalek v3.0.0` ve `x25519-dalek v3.0.0` (ikisi de `sable v0.3.0-alpha.1`). Ağaçta 4.x/5.0 sürümü kalmamış. RustSec advisory'sini (`RUSTSEC-2026-0620`, 2026-11-29) kaynaktan kontrol ettim: AVX-512 backend skaler çarpım hatası; etkilenen aralık 1.1.0–5.0.0, `patched = [">= 5.1.0"]`; X25519 x-only çarpımı etkilenmiyor, Ed25519 etkilenebiliyor. Yükseltme yamalı sürüme oturuyor.

**RNG/API uyumu.** `src/container.rs:397-400` (`wrap_cek_for_recipient`) ve `src/identity.rs:254-257` (`generate_with_rng`) ile `:277-280` (`generate_encryption_only_with_rng`) artık `rng.fill_bytes(&mut [u8;32]); StaticSecret::from(bytes); bytes.zeroize()` kullanıyor. `x25519-dalek 3.0.0` kaynağındaki `StaticSecret::random_from_rng` de aynen 32 bayt doldurup `StaticSecret(bytes)` oluşturuyor (clamping sonraki DH çarpımında); dolayısıyla RNG tüketimi ve anahtar anlamı eşdeğer. `zeroize` özelliği açık ve `StaticSecret` düşerken sıfırlanıyor. Tel biçimi, KAT ve kriptografik çıktılar değişmedi; testlerin tamamı geçti.

**Dokümanlar.** `CHANGELOG.md`, `RELEASE_NOTES_v0.3.0-alpha.1.md`, README (İngilizce/Türkçe), `docs/ARCHITECTURE.md` ve `docs/THREAT_MODEL.md` yeni sürümleri (ed25519-dalek 3.0.0, x25519-dalek 3.0.0, curve25519-dalek 5.1.0) ve advisory'yi doğru biçimde yansıtıyor.

**Yeniden çalıştırma:** `.\scripts\build.ps1 test --offline --quiet` → 7 birim + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **31/31**, exit 0; `.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings` exit 0; `cargo fmt --check` exit 0. Bağlantı taraması: 30 Markdown dosyası, 138 göreli bağlantı, 0 eksik. Lab kodu bu commit'te değişmedi; önceki addendumdaki 14/14 sonucu geçerli. GitHub CI (test + audit) ve 10 s/hedef fuzz smoke'un başarılı olduğu ana ajanın raporundan geliyor; bu ortamda yeniden çalıştırılmadı (uzun fuzz çalıştırılmadı).

**Sonuç:** RUSTSEC-2026-0620 için yapılan yükseltme hedeflenen tek `curve25519-dalek 5.1.0` sürümüne yol açmış; RNG uyarlaması eski davranışla eşdeğer ve testler temiz. Bu değişiklikle ilgili yeni bir bulgu yok; genel alpha riskleri ve önceki addendumlardaki doğrulama sınırları geçerli.
