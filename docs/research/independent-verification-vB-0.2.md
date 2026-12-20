# Sable vB-0.2 Beta (Rigby) — Bağımsız Doğrulama Raporu

> **Türkçe** | [English](independent-verification-vB-0.2.en.md)

- **Tarih:** 2026-12-20, 18:36–18:43 (+03:00)
- **Ana depo:** `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = 616b4d26063f171178d27685a176edcf64c52bae` (`release: Sable vB-0.1 Beta (Mordecai) - in-place AEAD optimization and independent Sable Lab`). vB-0.2 değişiklikleri commit edilmemiş çalışma ağacında.
- **Lab deposu:** `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = 7e333ac67948f631e16c568c2e11124abd162009` (`vB-0.2 Beta (Rigby) - SL-128 block throughput example and beta notes`); çalışma ağacı temiz, GitHub'da public ve pushed.
- **Kapsam dışı:** yalnızca bu yeni rapor dosyası oluşturuldu; Lab deposu dâhil başka hiçbir dosya değiştirilmedi. Uzun fuzz/SMT çalıştırılmadı.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Ana depo başlangıç durumu | PASS | `main`, `616b4d2`; vB-0.2 değişiklikleri commit'siz |
| 2 | Kök testleri (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 11 birim + 5 ACVP + 4 CLI + 1 deterministik KAT + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **36/36**, exit 0 |
| 3 | Clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Linux hedefine derleme | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 5 | `cargo deny check` | **PASS** | cargo-deny 0.22.3: `advisories ok, bans ok, licenses ok, sources ok`; yalnız 12 duplicate uyarısı |
| 6 | KAT RNG determinizmi | **PASS** | `tests/known_answer.rs:26-66`: standart SplitMix64, sabit tohumlar, `next_u64`/`next_u32`/`fill_bytes` tekrarlanabilir; `CryptoRng` yalnız test fixture'ı. Test iki kez debug + bir kez release çalıştırıldı: her biri 1 passed, exit 0 |
| 7 | Altın SHA-256'lar bağlayıcı mı? | **PASS** | `check_kat` (`:72-75`) `assert_eq!(digest, expected, ...)` yapıyor; `:96,120,138` üç sabit özet için çağrılıyor — yazdırma değil, sert assertion. Sabitler release notes ile aynı |
| 8 | Deterministik zincir gerçekten kullanılıyor mu? | **PASS** | `:79-90`: `Identity::generate_with_rng(IDENTITY_SEED)` + `encrypt_with_rng(ENCRYPT_SEED)`; `:105-120` sınır girdisi `ENCRYPT_SEED ^ 1`; `:128-138` `encrypt_signed_with_rng(SIGN_SEED)`; tüm rastgelelik sağlanan RNG'den geliyor (golden aynı çıkıyor) |
| 9 | Ek doğrulamalar | **PASS** | unsigned small: `inspect` version=1, 1 alıcı, recipient_id eşleşmesi + `decrypt` roundtrip; boundary: `inspect` version=1 + roundtrip; signed: `inspect` version=2 + `verify_signature` signer_public eşleşmesi + roundtrip |
| 10 | KAT boyutları ve özetleri | **PASS** (belge etiketi hatası var) | Üç SHA-256 sabiti doğru; gerçek container boyutları 1.297 / 66.814 / 6.662 B (hesap §2.2). Ancak release notes "küçük (32 bayt)" diyor; gerçek küçük plaintext 41 bayttır (§6.2) |
| 11 | ACVP ve güvenlik uyarısı | **PASS** | `tests/acvp.rs` değişmemiş, 115 vaka; release notes `:29-30` KAT'lerin ACVP'nin yerini almadığını, `:77` güvenlik kanıtı olmadığını açıkça yazıyor |
| 12 | Yeni bağımlılık yok mu? | **PASS** | Cargo.toml/Cargo.lock/fuzz lock farkı yalnız sürüm; `sha2`, `hex`, `rand` zaten mevcut; `tests/known_answer.rs` yalnız mevcut crate'leri kullanıyor |
| 13 | Test sayısı / belge güncelliği | **PASS** (KAT etiketi hariç) | tests/known_answer.rs içinde **1 test**; Windows 36, Unix 37, 11 birim; README(.tr):144, ARCHITECTURE(.en):206/215, ROADMAP(.en):185/190, CHANGELOG(.en):20, RELEASE_NOTES(.en):56/57 hepsi 36/37 + 1 deterministik KAT diyor |
| 14 | Lab deposu sürümü/public/push | **PASS** | Lab `main` `7e333ac…`, uzak `main` aynı; repo `private=false`; yerel çalışma ağacı temiz; README(.en) `Sable Lab vB-0.2 Beta (Rigby)`, vB-0.2 release notes linkleri |
| 15 | Lab throughput örneği | **PASS** | `cargo run --release --offline --example throughput -- 100000` iki kez exit 0: encrypt 12.70 / 12.64 MiB/s, decrypt 12.65 / 12.56 MiB/s (100.000 blok). `encrypt_block`/`decrypt_block` her çağrıda `expand_key(key)` yapıyor; "anahtar programı genişletmesi dahil" iddiası doğru (§4) |
| 16 | Lab test/ci/link | **PASS** | Lab `sl128`: fmt/clippy exit 0; test 7+7=**14/14**; Python referansı **9/9**; `check_links.py` **60 md / 168 göreli link / 0 eksik**. Lab CI workflow'u fmt/clippy/test/Python/links içeriyor |
| 17 | Lab tag/release sınırı | **SINIR** | GitHub Lab `tags` ve `releases` yalnız `vB-0.1-beta`; `vB-0.2-beta` henüz yok (yayın adımında oluşturulacak) |
| 18 | Sürüm/lock/metadata | **PASS** | Cargo.toml, kök Cargo.lock, fuzz/Cargo.lock → `0.2.0-beta.1`; kök+fuzz metadata `--offline --locked` exit 0; Cargo.lock farkları yalnız sürüm |
| 19 | SBOM | **PASS** | CycloneDX 1.5, kök `pkg:cargo/sable@0.2.0-beta.1`, **139 bileşen / 140 node**, 263 kenar, 0 sarkan, 140/140 erişilebilir, 139/139 lisans; şema **0 hata**; deterministik (§5.2) |
| 20 | Reprodüksiyon | **PASS** | `python scripts/check_reproducible.py --offline` varsayılan ortamda exit 0; iki build de `9bcc479a9d862958dd522f2fe9bcbbd1ccdf6e5bd190644d00ee7545f45b6d56`, **1.370.624 bayt** |
| 21 | Adlandırma ve belge tutarlılığı | **PASS** | **Rigby** (*Regular Show*) gerçek/popüler Cartoon Network karakteri; README(.tr) durum/bağlantı/Release names, CHANGELOG `[vB-0.2 Beta] (Rigby)`, ROADMAP durum + Tamamlananlar + Ongoing, SECURITY/ARCHITECTURE/THREAT_MODEL güncel sürüm ve RELEASE_NOTES vB-0.2 TR/EN H1'leri tutarlı; v0.1–v0.9 ve vB-0.1 adları korunmuş |
| 22 | GitHub releases (ana) | **PASS** | API'de 10 release: v0.1.0-alpha.1…v0.9.0-alpha.1 + `vB-0.1-beta`; başlıklar `Sable vX (Karakter) — ALPHA (unaudited)` ve `Sable vB-0.1 Beta (Mordecai) — BETA (unaudited)`; gövdeler güncel yerel TR notlarıyla birebir; Lab linkleri sable-lab HTTPS. vB-0.2 release'i henüz yok |
| 23 | Ana `.md` linkleri (rapor öncesi) | **PASS** | 42 `.md` = 21 tam çift, 42/42 switcher doğru, **390 göreli bağlantı**, 4 eksik yalnız TR+EN vB-0.2 rapor bağlantıları |
| 24 | Bu rapor eklendikten sonra bağlantılar | **FAIL (düşük-orta, yayın öncesi)** | 43 `.md`, 21 tam çift + 1 karşılıksız TR raporu; 390 göreli bağlantı, kalan 2 eksik: `RELEASE_NOTES_vB-0.2-beta.en.md:65,104` → `docs/research/independent-verification-vB-0.2.en.md` |

**Genel:** Deterministik KAT gerçekten deterministik ve altın özetler testte sert assertion'larla bağlı; testler, SBOM, sürüm ve Lab throughput doğru. Tek somut belge hatası release notes'taki "küçük (32 bayt)" etiketi (gerçek 41 bayt); EN vB-0.2 raporu henüz yok. Kritik veya orta-yüksek kod/kriptografik hata bulmadım.

## 2. Deterministik KAT incelemesi

### 2.1 RNG ve determinizm

`tests/known_answer.rs:15-17` üç sabit tohum: `IDENTITY_SEED = 0x0123_4567_89AB_CDEF`, `ENCRYPT_SEED = 0x0F1E_2D3C_4B5A_6978`, `SIGN_SEED = 0xA5A5_5A5A_1234_5678`. `SplitMix64` (`:26-66`): `state = state.wrapping_add(0x9E37_79B9_7F4A_7C15)`, ardından standart iki çarpma/xor-shift karıştırması; `next_u32` `next_u64`'ün alt 32 bitini döndürür, `fill_bytes` 8 baytlık parçaları `to_le_bytes()` ile doldurur (`chunk.copy_from_slice(&bytes[..chunk.len()])`), `try_fill_bytes` aynı ve `Ok(())`. Algoritma tekrarlanabilir ve platformdan bağımsız (little-endian açıkça); `CryptoRng` marker'ı yalnızca testte bu deterministik fixture için kullanılmış, kütüphaneye sızmıyor. `next_u32`'nin alt yarıyı kullanması `RngCore` sözleşmesine aykırı değildir.

Test `:79-138`: kimliği `Identity::generate_with_rng(&mut id_rng)` ile, unsigned konteynerleri `encrypt_with_rng(..., &mut enc_rng)` ile (boundary için `ENCRYPT_SEED ^ 0x1`), signed küçük konteyneri `encrypt_signed_with_rng(..., signer, &mut sign_rng)` ile üretiyor. Sabit tohumların tamamı ayrı ayrı veriliyor; dosya kimliği, nonce, CEK, KEM/İmza rastgeleliği sağlanan RNG'den geliyor (aksi hâlde aynı SHA-256'lar çıkmazdı). Test iki kez debug ve bir kez release çalıştırıldı; üçünde de `running 1 test` → `1 passed`, exit 0. Yeni bağımlılık yok: yalnız `rand`, `sha2`, `hex` (mevcut).

### 2.2 Altın özetler ve boyutlar

`UNSIGNED_SMALL_SHA256`, `UNSIGNED_BOUNDARY_SHA256`, `SIGNED_SMALL_SHA256` (`:19-24`) sırasıyla:

- `1a2354eb35b1bf0ed586a4906ebfcd8d76da8e993fb7cb4f6b73d8cb4c9b3159` — unsigned küçük, container **1.297 B**
- `55a86069390223fa1382e76450eeb32981882e87fe0b97e1c118c6b2c2ce64b6` — unsigned 64 KiB+1 sınırı, container **66.814 B**
- `efbe30716b4ec224906d716a96836210c8ab91baa128b7fbdb918e3933be80b9` — signed küçük, container **6.662 B**

`check_kat` (`:72-75`) `digest_hex(bytes)` (SHA-256, `hex::encode`) ile beklenen sabiti `assert_eq!` ediyor; başarısızlıkta `"{label}: deterministic container changed"` panik mesajı verir. Üç çağrı `:96,120,138`'de. Yani test yalnız yazdırmıyor; sabitlenmiş özet bağlayıcı. `inspect`/`decrypt`/`verify_signature` ek doğrulamaları (§1 satır 9) mevcut.

**Boyut hesabı:** `small` string'i `tests/known_answer.rs:85`'te `b"sable-vB-0.2 deterministic container KAT\n"` olup **41 bayttır** (32 değil). Header = 39 + 1×1196 = 1235; unsigned küçük: 1235 + 5 + (41+16) = **1297**; signed: 1297 + 5365 = **6662**; boundary (65537 bayt = 65536 parça + 1): 1235 + (5+65536+16) + (5+1+16) = **66814**. Release notes'taki konteyner boyutları (1.297 / 66.814 / 6.662 B) doğru ve bu hesapla uyumlu; yalnız `(32 bayt)` ifadesi yanlış, **`(41 bayt)`** olmalıdır (TR ve EN tablolarında ikişer satır).

### 2.3 Kapsam ve uyarılar

KAT'ler Sable'ın konteyner/çerçeve/AEAD/kimlik-imza yolunun deterministik regresyon vektörleridir; `tests/acvp.rs`'deki 115 ML-KEM-768/ML-DSA-65 vektörü dâhil ayrı kalır. Release notes `:29-30` "ACVP testlerinin yerini almaz", `:77-78` "güvenlik kanıtı veya resmi ACVP sertifikasyonu değildir" diyor; README/ARCHITECTURE de bunları deterministik regresyon testleri olarak tanımlıyor. KAT testi sabit üç vaka ile sınırlıdır; tüm olası uzunlukları kapsamaz (bu görev mevcut roundtrip/robustness testleriyle birlikte yürür). Deterministik failure mesajı container değişikliğini açıkça raporlar; iyi bir regresyon değeri vardır.

## 3. Testler

`build.ps1 test --offline --locked --quiet`: 11 birim, 5 ACVP, 4 CLI, **1 known_answer**, 2 robustness, 9 roundtrip, 3 signing, 1 doküman → **36/36** Windows, exit 0. Clippy `-DenyWarnings` ve fmt exit 0. Linux hedefi `cargo check --all-targets` exit 0. `tests/known_answer.rs` tek test içerir; yeni test sayısı Windows'u 35→36, Unix'i 36→37 yapmıştır (Unix'e özel izin testi dâhil). README(.tr):144, ARCHITECTURE(.en):206/215, ROADMAP(.en):185/190, CHANGELOG(.en):20, RELEASE_NOTES vB-0.2 `:56` bu 36/37 ve 11 birim sayılarıyla uyumludur; 115 ACVP, Lab 14/14 ayrıca korunuyor. Test `--release` ile de geçti; aynı sabitlere karşı çalıştığı için debug/release arasında fark yok.

## 4. Sable Lab vB-0.2

Lab deposu: `main` HEAD **`7e333ac67948f631e16c568c2e11124abd162009`** ("vB-0.2 Beta (Rigby) - SL-128 block throughput example and beta notes"); yerel çalışma ağacı temiz; GitHub API `private=false`, uzak `main` SHA'sı bu HEAD ile aynı. README(.en) `Sable Lab vB-0.2 Beta (Rigby) — bağımsız araştırma deposu`, vB-0.2 release notlarına bağlanıyor; ana repo linki `https://github.com/Edipcm-hash/sable`; Lab'ın kendi `RELEASE_NOTES_vB-0.2-beta.{md,en.md}` dosyaları var. Lab'daki 0.2.0 `sl128` sürümü/tasarımı ve KAT'lar değişmemiş; yeni yalnız `sl128/examples/throughput.rs` (+ README/sürüm notları).

**Throughput örneği:** `cargo run --release --offline --example throughput -- 100000` (iki kez) → `encrypt 12.70 MiB/s, decrypt 12.65 MiB/s` ve `encrypt 12.64 MiB/s, decrypt 12.56 MiB/s`, `100000 blocks`, exit 0. Kaynak: 32 baytlık sabit anahtar (`key_from_bytes`), 128-bit blok, `encrypt_block(black_box(input), &key)` / `decrypt_block(black_box(cipher), &key)` döngüleri (`:25-45`), her döngüde `i as u32` ile ilk kelimeyi değiştirir, çıktı ilk kelimesini accumulator'a XOR'lar, döngü sonrası `black_box(accumulator)`; süre `Instant::now`/`elapsed` ile ölçülür ve `bytes = blocks × 16` üzerinden MiB/s yazılır (`:47-51`). `encrypt_block` (`sl128/src/lib.rs:194-196`) ve `decrypt_block` (`:199-207`) her çağrıda `expand_key(key)` çağırıyor; yani **anahtar programı genişletmesi her blok çağrısında dâhil** — çıktıdaki "includes key schedule per call" ifadesi doğru. Dosya G/Ç yok; ölçüm bir "relative research smoke" ve güvenlik/üretim performansı iddiası değil (release notes §1). Bu dürüst ve sınırları belirtilmiş bir örnektir; resmi benchmark değildir.

**Lab kontrolleri:** fmt exit 0, clippy exit 0, `cargo test --locked --offline` **7+7=14/14**, Python referansı **9/9**, `scripts/check_links.py` **60 md / 168 göreli link / 0 eksik**. Lab CI workflow'unda fmt, clippy, test, Python reference ve link check var; gerçek GitHub Actions koşusu bu ortamda gözlemlenmedi. Lab GitHub'da yalnız `vB-0.1-beta` tag/release'i var (**1 tag, 1 release**); `vB-0.2-beta` henüz oluşturulmadı — yayın adımı sınırıdır. Lab'ın `vB-0.2-beta` release notlarındaki `https://github.com/Edipcm-hash/sable/releases/tag/vB-0.2-beta` bağlantısı da ana vB-0.2 release'i yayınlanana kadar 404'tür.

## 5. Sürüm, adlandırma, SBOM ve GitHub

### 5.1 Sürüm ve adlandırma

`Cargo.toml`, kök `Cargo.lock`, `fuzz/Cargo.lock` → `0.2.0-beta.1`; `Cargo.toml` açıklaması `(beta)`; `cargo check`/metadata başarılı; yeni bağımlılık yok. **Rigby**, *Regular Show*'un gerçek/popüler Cartoon Network karakteri (bilgiye dayalı değerlendirme). README(.tr) durum satırı `vB-0.2 Beta (Rigby)`, README release names tablosu vB-0.2 → Rigby; CHANGELOG(.en) `[vB-0.2 Beta] (Rigby)`; ROADMAP(.en) durum satırı + "Tamamlananlar/Completed" + "Devam eden/Ongoing vB-0.2 Beta"; SECURITY(.en)/ARCHITECTURE(.en)/THREAT_MODEL(.en) güncel sürüm; RELEASE_NOTES vB-0.2 TR/EN H1'leri tutarlı. v0.1–v0.9 ve vB-0.1 adları/etiketleri korunmuş; onay ima edilmediği belgelerde yazılı. Test sayıları 36/37, 11 birim, 115 ACVP, Lab 14/14 belgelerle uyumlu. KAT'ler ve üç özet/boyut release notes'ta doğru; tek istisna "(32 bayt)" etiketi.

### 5.2 SBOM ve reproducibility

SBOM: CycloneDX 1.5, kök `pkg:cargo/sable@0.2.0-beta.1`, **139 bileşen / 140 node**, 263 kenar, 0 sarkan, 140/140 erişilebilir, 139/139 lisans; `serialNumber=urn:uuid:5f5653f0-894a-56d6-8001-3caa70242640`, timestamp yok; resmi CycloneDX 1.5 şeması + jsonschema 4.26.0 → **0 hata**. İki üretim + commit'li dosya bayt-özdeş: SHA-256 `9b6c9232bef1aad1a41cc4ac653c894497d3926cb341d0a9c85a589c0410a2c9`. Yeni normal/dev bağımlılık yoktur. `scripts/check_reproducible.py --offline` varsayılan ortamda exit 0; iki build de `9bcc479a9d862958dd522f2fe9bcbbd1ccdf6e5bd190644d00ee7545f45b6d56`, **1.370.624 bayt**, bayt-özdeş.

### 5.3 GitHub releases

Ana GitHub API'de **10 release** var: v0.1.0-alpha.1…v0.9.0-alpha.1 (başlıklar `Sable vX (Karakter) — ALPHA (unaudited)`) ve `vB-0.1-beta` (`Sable vB-0.1 Beta (Mordecai) — BETA (unaudited)`). On gövdenin tamamı güncel yerel TR `RELEASE_NOTES_vX.md` ile normalize satır sonlarıyla **birebir eşit**; Lab linkleri sable-lab HTTPS URL'leridir. **vB-0.2-beta** tag/release'i ana repoda henüz yoktur; Lab'da da yoktur — yayın adımı sınırıdır. Başlık/gövdeler v0.1–v0.9 ve vB-0.1 için doğru/günceldir.

## 6. Bulgular (önem sırasıyla)

1. **[Düşük-orta — yayın öncesi] EN vB-0.2 doğrulama raporu eksik.** Son durum: 43 `.md`, 21 tam çift + 1 karşılıksız TR raporu, 390 göreli bağlantı, **2 eksik** — `RELEASE_NOTES_vB-0.2-beta.en.md:65,104` → `docs/research/independent-verification-vB-0.2.en.md`. EN rapor dil değiştiricisiyle eklenmeli, sonra TR rapora EN switcher konmalı; EN eklendiğinde beklenen **44 `.md` / 22 tam çift / 391 göreli bağlantı / 0 eksik**.
2. **[Düşük — belge/etiket] Release notes KAT tablosu küçük plaintext'i "32 bayt/32 bytes" diyor; gerçek 41 bayttır.** `tests/known_answer.rs:85` string'i `b"sable-vB-0.2 deterministic container KAT\n"` = **41 B**; `RELEASE_NOTES_vB-0.2-beta.md:23,25` ve `.en.md:23,25` "32 bayt/32 bytes" diyor. Konteyner boyutları 1.297/6.662 B ve özetler doğrudur (41 B plaintext ile hesapla uyumlu); yalnız etiket düzeltilmeli. Testte boyut ayrıca assert edilmiyor; golden SHA-256 tüm baytları bağladığı için boyut değişikliği yine testi kırar.

**Kalan riskler:** KAT'ler yalnız üç sabit vaka; tüm uzunlukları kapsamaz, ACVP'nin yerini almaz ve güvenlik kanıtı değildir; SplitMix64 yalnız test fixture'ıdır, üretim RNG'si değildir. BETA/bağımsız denetim yok; `verify` yalnız imza transcript'ini doğrular (AEAD/çözülebilirlik/sahiplik değil); `inspect` imza doğrulamaz; Lab `sl128` deneyseldir, güvenlik iddiası yoktur; Lab throughput tek makine/gürültülü smoke ölçümdür, resmi benchmark değildir. Lab GitHub Actions koşusu ve ana CI koşuları burada gözlemlenmedi; ana/Lab `vB-0.2-beta` tag/release'leri yayın adımında; **vB-0.2 tag/release'leri henüz yok**; reproducibility kontrollü aynı ortam kontrolüdür; uzun fuzz/SMT/yan kanal yoktur; testlerin/ACVP'nin/SBOM'un geçmesi güvenlik kanıtı değildir.

**Sonuç:** vB-0.2'nin odağı olan deterministik KAT testi doğru, gerçekten deterministik ve altın SHA-256'larla sert biçimde bağlayıcı; test iki debug + bir release çalıştırmasında geçti. Unsigned/signed/sınır boyutları ve ek doğrulamalar doğru; ACVP ayrı korunuyor. Lab vB-0.2 throughput örneği çalışıyor ve anahtar programı genişletmesini gerçekten içeriyor; Lab testleri/Python/bağlantıları yeşil. Sürüm/lock/SBOM/reprodüksiyon ve GitHub başlık/gövdeleri tutarlı. Tek somut bulgu release notes'taki "32 bayt" etiketi ve henüz eklenmemiş EN rapordur; kritik veya orta-yüksek kod/kriptografik hata yoktur.

---

## Addendum — düzeltme doğrulaması (2026-12-20, 18:39–18:40 +03:00)

**Durum:** Ana depo `main`, `HEAD = 616b4d2`; düzeltmeler commit edilmemiş çalışma ağacında. Bu addendum'da yalnızca bu rapor dosyası değiştirildi; Lab deposuna dokunulmadı. Yukarıdaki ilk-tur bölümleri ilk inceleme anını kaydeder; güncel durum aşağıdaki gibidir.

| Önceki bulgu | Son hâlin doğrulaması | Sonuç |
|---|---|---|
| §6.2 KAT tablosunda küçük plaintext "32 bayt/32 bytes" yazıyordu | `RELEASE_NOTES_vB-0.2-beta.md:23,25` artık **"küçük (41 bayt)"**; `.en.md:23,25` artık **"small (41 bytes)"**. Konteyner boyutları (1.297 / 66.814 / 6.662 B) ve üç SHA-256 sabiti değişmemiş; satır 24 sınır vakası da doğru. `tests/known_answer.rs:85` string'inin 41 bayt olduğu hesap ve test geçişiyle uyumlu. | **PASS** |

**Doğrulama kapsamı:** Yalnız iki markdown dosyasındaki metin etiketi değiştirildi; Rust kodu, testler, bağımlılıklar ve SBOM değişmedi. Bu nedenle testler yeniden koşulmadı; ilk turdaki **36/36** Windows testi, iki debug + bir release KAT çalıştırması, 14/14 Lab testi, Python 9/9, link taraması ve reprodüksiyon sonuçları geçerlidir. `RELEASE_NOTES` tablolarında başka "32 bayt/32 bytes" ifadesi kalmamıştır.

**Bağlantı durumu:** TR rapora İngilizce dil değiştiricisi eklenmiş → dil değiştiricileri **43/43** doğru. İnceleme anında (18:39:54) `docs/research/independent-verification-vB-0.2.en.md` henüz oluşmamıştı; bu nedenle 43 `.md`'de **391 göreli bağlantının 3'ü eksik**: `RELEASE_NOTES_vB-0.2-beta.en.md:65,104` (EN rapor bağlantıları) ve TR raporun İngilizce switcher'ı. EN rapor eklendiğinde bu üç bağlantı da çözülür; beklenen son durum **44 `.md` / 22 tam çift / 392 göreli bağlantı / 0 eksik**. Bu, ilk turdaki "EN raporu bekleniyor" maddesinin devamıdır; yeni bir sorun değildir.

**Kalan durum:** İlk turdaki tek somut belge bulgusu (32 bayt etiketi) kapatıldı; kod/kriptografik değişiklik yok. Tek açık iş, talep edilmiş EN vB-0.2 raporunun gelmesidir. Değişmeyen sınırlar: ana vB-0.2 ve Lab vB-0.2 tag/release'leri henüz yayınlanmadı; Lab/ana CI koşuları burada gözlemlenmedi; KAT'ler yalnız üç sabit vaka ve güvenlik kanıtı değil; SplitMix64 yalnız test fixture'ı; Lab `sl128` deneysel; uzun fuzz/SMT/yan kanal kampanyası yok.
