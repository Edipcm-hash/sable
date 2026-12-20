# Sable vB-0.1 Beta (Mordecai) — Bağımsız Doğrulama Raporu

> **Türkçe** | [English](independent-verification-vB-0.1.en.md)

- **Tarih:** 2026-12-20, 16:10–16:16 (+03:00)
- **Ana depo:** `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = caf7a0a482d5795ba5127d0f7f720cb4245af597` (`release: Sable v0.9.0-alpha.1 (Bubbles) - JSON automation outputs and verify fuzz target`). Beta değişiklikleri commit edilmemiş çalışma ağacında; `lab/` alt ağacının silinmesi staged.
- **Lab deposu:** `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = 8fa8e150c5753d03a7292258bf4dc00be2ae13ba` (`vB-0.1 Beta (Mordecai) - standalone Sable Lab repository, CI and beta notes`); çalışma ağacı temiz, `origin = https://github.com/Edipcm-hash/sable-lab.git`. GitHub deposu **public**, uzak `main` SHA'sı yerel HEAD ile aynı.
- **Kapsam dışı:** yalnızca bu yeni rapor dosyası oluşturuldu; Lab deposu dâhil başka hiçbir dosya değiştirilmedi. Build çıktıları `target/` altındadır; geçici SBOM dosyaları silindi. Uzun fuzz/SMT çalıştırılmadı.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Ana depo ve Lab deposu başlangıç durumu | PASS | Ana `main` `caf7a0a` + kirli çalışma ağacı; Lab `main` `8fa8e15` + temiz + public/pushed |
| 2 | Ana kök testleri (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 11 birim + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **35/35**, exit 0 |
| 3 | Ana clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Linux hedefine derleme | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 5 | `cargo deny check` | **PASS** | cargo-deny 0.22.3: `advisories ok, bans ok, licenses ok, sources ok`; yalnız 12 duplicate uyarısı |
| 6 | In-place AEAD şifreleme doğruluğu | **PASS** | `src/container.rs:638,675-682`: `ciphertext.clear()` + `extend_from_slice` + `encrypt_in_place_detached(nonce, aad, &mut ciphertext)` + tag ekleme; eski `encrypt` ile aynı postfix-tag biçimi, aynı AAD/nonce/çerçeve (§2.1) |
| 7 | In-place AEAD çözme ve zeroize | **PASS** | `:858,891-920`: ciphertext yeniden kullanılan tampona okunur; `split_at_mut(ct_len-16)` ile mesaj/tag ayrılır; hata ve başarı yollarında `message.zeroize()`; düz metin `LockedBuffer`'a kopyalanır; `decrypt_in_place_detached` AES-GCM 0.10.3'te tag'i doğrulamadan tamponu değiştirmez (§2.2) |
| 8 | `verify_signature` tampon değişikliği | **PASS** | `:966,994-1005`: yalnız `Vec` yeniden kullanımı; `clear` + `resize(ct_len,0)` + `read_exact` sonrası hash'e aynı `frame` ve aynı ciphertext baytları giriyor; hash kapsamı değişmemiş (§2.3) |
| 9 | Yeni yolların test kapsamı | **PASS** (gözlem var) | Roundtrip testleri şifreleme/çözmeyi, signing testleri imza transcript'ini, CLI/verify testleri yeni in-place yolu çalıştırıyor. ACVP yalnız ML-KEM/ML-DSA; AES-GCM için ayrı deterministic KAT yok (§2.4) |
| 10 | Yeni bağımlılık yok mu? | **PASS** | `Cargo.toml` farkı yalnız sürüm; `Cargo.lock`/`fuzz/Cargo.lock` farkı yalnız `sable` sürümü. `aes-gcm` zaten mevcut bağımlılık |
| 11 | Benchmark ölçümü | **PASS** | 3 ardışık çalıştırma tamamlandı; 32 MiB encrypt 1687–1738 MiB/s, decrypt 1060–1097 MiB/s; release notes sayılarıyla uyumlu (§3) |
| 12 | Benchmark dürüstlüğü/iddiası | **PASS** | Kaynak: warmup, 4 tekrar medyanı, in-memory API, dosya/CLI hariç, "resmi benchmark değil" açıkça yazılı; 32 MiB ~%6/~%36 makul, 4 MiB varyansı belgelenmiş; aşırı iddia yok |
| 13 | Ana depoda `lab/` kaldırıldı mı? | **PASS** | `Test-Path lab` = False; `git ls-files | Select-String '^lab/'` = 0; status'ta `lab/` dosyaları `D` (staged) |
| 14 | Ana CI'dan Lab adımları çıktı mı? | **PASS** | `.github/workflows/ci.yml` diff'i Lab fmt/clippy/test adımlarını siliyor; workflow dosyalarında `lab`/`sl128` geçmiyor |
| 15 | Ana depodaki kalan Lab metinleri | **PASS** (tarihsel metinler) | README/tr yalnız bağımsız `Sable Lab` bağlantısı/açıklaması taşıyor; ROADMAP'daki `` `lab/` `` kaldırılma metni tarihsel; CHANGELOG/eski release notes'daki `lab/` geçişleri tarihsel metin/etiket, gerçek göreli hedef değil. Ana `.md` link taramasında `lab/` kaynaklı eksik yok |
| 16 | Lab bağımsız Git geçmişi | **PASS** | 13 commit; ilk commit `cc001e6 feat(lab): start Sable Lab with SL-128 v0.1 experimental cipher`, son `8fa8e15`; ana deponun lab geçmişiyle mesaj/sıra korunmuş (subtree split nedeniyle hash'ler farklı). Lab origin sable-lab |
| 17 | Lab kodu/KAT değişmemiş mi? | **PASS** | Ana `HEAD:lab/` 66 dosyası Lab HEAD'de var; 32'si bayt-özdeş, 34'ü docs/analysis path düzeltmeleri. `sl128` `Cargo.toml` 0.2.0; KAT `vectors/sl128_v0.1.txt`, `sl128_v0.2.txt`, `reference/sl128_ref.py`, `sl128/src/lib.rs`, `analysis.rs`, `tests/sl128.rs`, `Cargo.toml` blob'ları ana `HEAD:lab/` ile aynı |
| 18 | Lab CI ve yerel doğrulama | **PASS** | Lab `.github/workflows/ci.yml`: fmt, clippy `-D warnings`, `cargo test --locked --offline`, Python reference, link check. Lab'da fmt/clippy exit 0; testler **7+7=14/14**; Python referansı **9/9**; `python scripts/check_links.py` **58 md / 156 göreli link / 0 eksik** |
| 19 | Lab README/sürüm notları/kimlik | **PASS** | Lab README(.en) `Sable Lab vB-0.1 Beta (Mordecai) — bağımsız araştırma deposu` der; ana repo bağlantısı `https://github.com/Edipcm-hash/sable`'a gider; kendi vB release notları ve `sl128` Cargo sürümü 0.2.0 korunmuş |
| 20 | Ana depodaki Lab URL'leri | **PASS** (release tag hariç) | Ana `.md` dosyalarında 62 `sable-lab` GitHub URL'si var; dosya/ağaç hedefleri Lab HEAD ağacında doğrulandı (0 eksik), uzak Lab `main` = yerel HEAD. Yalnız `releases/tag/vB-0.1-beta` URL'si henüz yayınlanmadı |
| 21 | Ana depo `.md` linkleri (rapor öncesi) | **PASS** | 38 `.md`, 38/38 switcher doğru, **352 göreli bağlantı**, 4 eksik yalnız TR+EN vB rapor bağlantıları |
| 22 | Sürüm/lock/metadata | **PASS** | `Cargo.toml`/kök+fuzz lock `0.1.0-beta.1`; kök+fuzz `cargo metadata --offline --locked` exit 0; eski alpha sürümleri/adları belgelerde korunmuş |
| 23 | SBOM | **PASS** | CycloneDX 1.5, kök `pkg:cargo/sable@0.1.0-beta.1`, **139 bileşen / 140 node**, 263 kenar, 0 sarkan, 140/140 erişilebilir, 139/139 lisans; şema **0 hata**; iki üretim + commit'li dosya bayt-özdeş (§5.2) |
| 24 | Reprodüksiyon | **PASS** | `python scripts/check_reproducible.py --offline` varsayılan ortamda exit 0; iki build de `f16efbe56bf5287996bb1bbaf75c2211301be2db496b9d641af4be946c44a30c`, **1.370.624 bayt** |
| 25 | Beta adlandırma/README/CHANGELOG/ROADMAP/SECURITY | **PASS** | README(.tr) durum satırı + release names + JSON/Lab paragrafları; CHANGELOG `[vB-0.1 Beta] (Mordecai)`; ROADMAP durum satırı + Tamamlananlar + Ongoing; SECURITY/ARCHITECTURE/THREAT_MODEL `vB-0.1 Beta (Mordecai)`; RELEASE_NOTES vB H1'leri TR/EN aynı. Mordecai gerçek/popüler CN karakteri (*Regular Show*) |
| 26 | Ana GitHub release başlıkları | **PASS** | API'de v0.1.0-alpha.1…v0.9.0-alpha.1 **9 release** var; başlıklar `Sable vX (Karakter) — ALPHA (unaudited)` korunmuş; vB.0.1 release/tag'i yok (yayın adımı bekliyor) |
| 27 | Ana GitHub release gövdeleri | **FAIL (düşük, link bakımı)** | v0.1–v0.9 gövdeleri güncellenmiş yerel notlarla eşleşmiyor; ör. v0.9 gövdesi hâlâ göreli `lab/docs/research/independent-verification-v0.9.md` bağlantılarını içeriyor; yerel notlar artık sable-lab HTTPS URL'sine yönlendiriyor (§6.2) |
| 28 | Cargo/rustdoc beta tutarlılığı | **FAIL (düşük, adlandırma)** | `Cargo.toml:6` açıklaması hâlâ `(alpha)` diyor; `src/signing.rs:15` rustdoc'u "Bu bir alpha sürümüdür" diyor; CLI `BETA` ve belgeler beta (§6.3) |
| 29 | Bu rapor eklendikten sonra ana bağlantılar | **FAIL (düşük-orta, yayın öncesi)** | 39 `.md`, 38 tam çift + 1 karşılıksız TR raporu; 352 göreli bağlantı, kalan 2 eksik EN vB raporu (§6.1) |
| 30 | Lab vB tag/release'i | **SINIR** | Lab repo public, 0 tag/0 release; `vB-0.1-beta` yayın adımında oluşturulacak. Ana vB tag/release de henüz yok |

**Genel:** In-place AEAD değişikliği doğru ve güvenli görünüyor; şifreli metin biçimi/AAD/nonce/çerçeve değişmemiş, decrypt düz metni başarı ve hata yollarında zeroize ediyor. Benchmark iddiaları bizim üç ölçümümüzle uyumlu ve temkinli. Sable Lab gerçekten ayrı, public, geçmişi korunmuş bir depo; CI/tests/Python/links başarılı; ana repo lab'ı kaldırmış, URL'ler çalışıyor. Beta sürüm/takma ad tutarlı; üç düşük bulgu (GitHub eski gövdeleri, Cargo/rustdoc alpha kalıntısı, EN vB raporu) ve test/benchmark sınırları var. Kritik/orta-yüksek kod hatası bulmadım.

## 2. In-place AEAD incelemesi

### 2.1 Şifreleme

`src/container.rs:638`: parça başına yeniden kullanılan `ciphertext = Vec::with_capacity(chunk_len + TAG_LEN)` (65.552 B). Döngüde `ciphertext.clear()` (`:675`), `extend_from_slice(&buffer[..n])` (`:676`, kilitli tampondan n bayt) ardından `cipher.encrypt_in_place_detached(Nonce::from_slice(&nonce), &aad, &mut ciphertext)` (`:677-680`); dönen `Tag` `ciphertext`'e ekleniyor. Bu, eski `cipher.encrypt(nonce, Payload { msg: &buffer[..n], aad })` ile aynı işlemdir: `aead 0.5.2` dokümanı default `encrypt`'in postfix tag varsaydığını söyler; `aes-gcm 0.10.3` `encrypt_in_place_detached` doğrudan `ctr.apply_keystream_partial(buffer)` + `compute_tag(mask, aad, buffer)` çalıştırır, yani eski API ile aynı ciphertext ve aynı tag üretilir. `ct_len` `ciphertext.len()`'den alınıp aynı `frame` (4 B LE uzunluk + final baytı) yazılıyor, `sign_hasher` aynı `ct_len_bytes`/`final_byte`/`ciphertext` baytlarını alıyor (`:685-693`). Nonce (`chunk_nonce`), AAD (`chunk_aad`) ve çerçeve biçimi değişmemiş.

`ciphertext.clear()` eski ciphertext baytlarını uzunluktan çıkarır; `extend_from_slice` yalnız yeni plaintext'i kopyalar; `encrypt_in_place_detached` onu yerinde ciphertext'e çevirir; tag eklenince uzunluk n+16. Kapasite 65.552 B olduğundan n≤65.536'da yeniden allokasyon yok. Plaintext kısa süre sıradan `Vec`'te bulunur (in-place şifrelemeden önce); eski `Aead::encrypt` de benzer biçimde geçici tampon kullanıyordu. **Hata yolu notu:** `encrypt_in_place_detached` yalnız `buffer.len() > P_MAX` (≈2^36 B) veya `associated_data.len() > A_MAX` durumunda `Err` döner; bu çağrıda buffer ≤65.536 B, AAD sabit/küçük olduğundan pratikte erişilemez. Yine de erişilirse `map_err(...)?` sonrası `ciphertext` sıradan `Vec` olarak drop edilir (açık zeroize yok); bu, chunk sınırları nedeniyle ulaşılamayan teorik bir savunma katmanı notudur, bulgu değildir.

### 2.2 Çözme ve zeroize

`src/container.rs:858`: `ciphertext = Vec::with_capacity(max_ct_len)`; her döngüde `clear()` + `resize(ct_len, 0)` (`:891-892`) ile uzunluk sıfırlanıp ct_len'e getiriliyor ve `read_exact(&mut ciphertext)` tüm baytları dolduruyor. Hash güncellemesi hâlâ `frame` + `&ciphertext` (`:903`) ve ciphertext tag dâhil tam baytları kapsıyor. Sonra `tag_start = ct_len - TAG_LEN` (`:908`), `split_at_mut` ile `message` ve 16 B `tag` ayrılıyor; `decrypt_in_place_detached(nonce, &aad, message, tag)` (`:912`) çağrılıyor. Başarısızlıkta `message.zeroize(); return Err(Error::Authentication)` (`:913-917`). Başarıda `LockedBuffer::copy_from_slice(message)` (`:919`) ile kilitli tampona kopyalanıp `message.zeroize()` (`:920`) yapılıyor; yazma `plaintext.as_slice()` üzerinden `output.write_all` ile oluyor. `LockedBuffer` Drop'u tüm parça/çıkış hata yollarında zeroize+unlock yapar.

AES-GCM 0.10.3 kaynağı (`src/lib.rs:287-305`) doğrulamayı **önce** hesaplayıp `ct_eq` ile karşılaştırıyor; hatalı tag'de `apply_keystream_partial` çağrılmıyor ve buffer değişmiyor. Yani auth hatasında plaintext hiç yazılmıyor; yine de `message.zeroize()` savunma amaçlı. Başarıda `message` sıfırlanıyor; `ciphertext`'in kapasitesinde kalan tag baytları gizli değil; sonraki `clear/resize` eski plaintext'i uzunluktan çıkarıyor. Başarılı her parçada plaintext kopyası yalnız `LockedBuffer`'da kalır, `Vec` içindeki kopya sıfırlanır. Okuma/kesme hatasında henüz decrypt çağrılmadığından sızan plaintext yoktur. Sonuç: pratikte erişilebilir plaintext/anahtar sızıntısı bulmadım.

### 2.3 `verify_signature`

`src/container.rs:966`: `Vec::with_capacity(max_ct_len)`; `:994-1005`: `clear()` + `resize(ct_len, 0)` + `read_exact(&mut ciphertext)`; sonra `hasher.update(frame); hasher.update(&ciphertext)`. Tamponun yeniden kullanımı hash'e giren baytları değiştirmiyor: hash hâlâ 5 B çerçeve + tam ct_len ciphertext (tag dâhil) üzerinden akıyor; `ct_len`/`final_flag`/kesme kontrolleri ve `read_signature_footer` aynı. Yani imza transcript kapsamı değişmemiştir.

### 2.4 Mevcut testler yeni yolu kapsıyor mu?

`tests/roundtrip.rs` sınır uzunluklarını (0, 1, 2, 1000, chunk-1, chunk, chunk+1, chunk+16, 2*chunk±, 3*chunk+37 vb.) `encrypt`/`decrypt` üzerinden dolaşıyor; `ciphertext_format_shape` çerçeve uzunluklarını/tag'i kontrol ediyor. `tests/signing.rs` `encrypt_signed` → `verify_signature` ve `decrypt` üzerinden yeni ciphertext/hash yolunu kullanıyor; CLI testleri de gerçek ikiliyle aynı yolu çalıştırıyor. Dolayısıyla yeni in-place yolların davranışı (roundtrip, sınır, imza, bozuk veri) mevcut testlerce **fiilen** egzersiz ediliyor. Ancak ACVP testleri yalnız ML-KEM-768/ML-DSA-65 vektörleridir; AES-GCM için deterministic sabit-KAT yoktur. Eski `encrypt`/`decrypt` ile bayt-özdeş karşılaştırma testi de yoktur; eski/yeni denkliği `aes-gcm`/`aead` kaynak incelemesi ve postfix-tag/format testleriyle destekledim. Gelecekte biçim kaymasını yakalamak için tek bir sabit AES-GCM known-answer/ciphertext regresyon testi faydalı olur (düşük öncelikli öneri).

## 3. Benchmark

`examples/transform_bench.rs`: aynı `Identity`/recipient ile bir kez identity üretir; her boyut için veriyi doldurur, output Vec'lerini `with_capacity` ile ayırır; `encrypt` ve `decrypt` warmup çağrılarını süre ölçümü dışında yapar (`:52-53`), böylece `encrypted` kapasitesi gerçek container boyutuna warmup'ta büyür. Sonra 4 kez `encrypted.clear(); decrypted.clear(); start; encrypt; elapsed; start; decrypt; elapsed; black_box(&decrypted)` (`:58-69`) ölçer, `median` (`:70-71`) ve `bytes / 2^20 / saniye` ile MiB/s yazar. Dosya sistemi/CLI yükü yoktur; süre API ve bellek içi kopyaları içerir. Kaynak docstring'i (`:1-7`) "hızlı yerel smoke, benchmark suite/güvenlik iddiası değil" diyor; 4 MiB varyansı release notes'ta açıkça belirtilmiş. Yöntem dürüst ve ölçülen değerlerin yorumu temkinli.

**Bizim üç ardışık çalıştırmamız** (`cargo run --release --offline --example transform_bench -- 4 32`, aynı makine):

| Çalıştırma | 4 MiB encrypt | 4 MiB decrypt | 32 MiB encrypt | 32 MiB decrypt |
|---|---:|---:|---:|---:|
| 1 | 1760.6 MiB/s | 784.7 MiB/s | 1738.1 MiB/s | 1088.9 MiB/s |
| 2 | 1715.7 MiB/s | 760.5 MiB/s | 1708.1 MiB/s | 1060.2 MiB/s |
| 3 | 1726.0 MiB/s | 1277.6 MiB/s | 1687.1 MiB/s | 1097.2 MiB/s |

32 MiB ortalamaları: encrypt ≈ **1711 MiB/s** (1687–1738), decrypt ≈ **1082 MiB/s** (1060–1097). Verilen v0.9 baseline kaydı 32 MiB encrypt ~1.630, decrypt ~797 MiB/s; buna göre encrypt ~**%5** (tek tek +%3.5…+%6.6), decrypt ~**%36** (ort. +%35.8; aralık +%33…+%37.6). Release notes'taki ~%6 / ~%36 ve ~1.720 / ~1.084 değerleri bizim ölçümlerimizle uyumlu; 4 MiB encrypt 1716–1761 MiB/s (mean ~1734) ≈ dokümandaki ~1.760; 4 MiB decrypt 760–1278 MiB/s yüksek varyanslı, dokümandaki 794–1285 aralığıyla büyük ölçüde örtüşüyor (bizim min bir tık altında). **Aşırı iddia yok.** Not: baseline değerlerini eski kodu yeniden derleyip ölçmedim; verilen önceki kayda dayalı karşılaştırmadır ve tek makine/tek gün, 4 tekrar medyanı, gürültülü smoke ölçümdür. Farklı CPU/derleyici sürümleri değerleri değiştirebilir.

## 4. Sable Lab ayrılığı

### 4.1 Ana depo

- `lab/` dizini yok (`Test-Path lab` False); `git ls-files` içinde `lab/` yolu 0; status'ta eski `lab/` dosyaları `D` (staged) görünüyor. `.github/workflows/ci.yml` diff'i yalnız Lab fmt/clippy/test adımlarını siliyor; mevcut workflow dosyalarında `lab` veya `sl128` geçmiyor. Ana depoda `Sable Lab` kullanımı README/tr, ROADMAP, ARCHITECTURE, SECURITY ve tarihsel sürüm notlarında bağımsız depo açıklaması/bağlantısı olarak kalıyor; README'de `lab/` öneki kalan gerçek bir göreli bağlantı yoktur (README:148 "Sable Lab ... has 14 tests and its own CI", README:182 bağımsız repo bağlantısı). `git grep 'lab/'` sonuçları CHANGELOG/eski release notes tarihsel metinleri, ROADMAP'ın "`lab/` kaldırıldı" ifadesi ve link etiketleridir.
- Ana depo remotes: `origin` = `https://github.com/Edipcm-hash/sable.git`; ek `lab` remote'u = `https://github.com/Edipcm-hash/sable-lab.git`. Lab deposunun kendi `origin`'i de aynı sable-lab URL'sidir.
- Ana `.md` bağıl link taraması: 38 `.md`, 38/38 switcher doğru, **352 göreli bağlantı**, 4 eksik yalnız `RELEASE_NOTES_vB-0.1-beta.{md,en.md}` → `docs/research/independent-verification-vB-0.1.{md,en.md}`. Yabancı `sable-lab` URL'leri 62 adet; dosya/ağaç hedefleri Lab HEAD ağacında doğrulandı (0 eksik), uzak Lab `main` yerel HEAD'e eşit. `releases/tag/vB-0.1-beta` URL'si Lab tag/release'i henüz yokken 404 olacaktır (yayın adımı sınırı).

### 4.2 Lab deposu

Lab public GitHub deposu (`private=false`), `main` uzak SHA `8fa8e150c5753d03a7292258bf4dc00be2ae13ba` yerel HEAD ile aynı; 13 commit var: ilk commit `cc001e6 feat(lab): start Sable Lab with SL-128 v0.1 experimental cipher`, son commit `8fa8e15 vB-0.1 Beta (Mordecai) - standalone Sable Lab repository, CI and beta notes`. Ana deponun `lab/` geçmişi 12 commit içeriyor; Lab deposu bu 12'yi + beta commit'ini taşıyor. Mesaj/sıra korunmuş, commit hash'leri `git subtree split` benzeri geçmiş yeniden yazımı nedeniyle farklı (bu normaldir). Lab'ın kendi `.github/workflows/ci.yml` dosyası: fmt, clippy `-D warnings`, `cargo test --locked --offline`, `python3 reference/sl128_ref.py`, `python3 scripts/check_links.py`. README(.en) `Sable Lab vB-0.1 Beta (Mordecai) — bağımsız araştırma deposu` der, ana Sable linkini gösterir; kendi `RELEASE_NOTES_vB-0.1-beta.{md,en.md}` dosyaları vardır. `sl128/Cargo.toml` sürümü **0.2.0**, `publish=false`; SL-128 v0.2 tasarımı/kodu değişmemiş.

**Dosya/KAT karşılaştırması:** Ana `HEAD:lab/` altındaki 66 dosyanın tamamı Lab HEAD'de var; 32'si bayt-özdeş, 34'ü docs/analysis Python path düzeltmeleridir (kaynak/KAT değil). Özellikle `vectors/sl128_v0.1.txt`, `vectors/sl128_v0.2.txt`, `reference/sl128_ref.py`, `sl128/src/lib.rs`, `sl128/src/analysis.rs`, `sl128/src/main.rs`, `sl128/tests/sl128.rs`, `sl128/Cargo.toml`, `sl128/Cargo.lock` blob'ları ana `HEAD:lab/` ile aynı. Lab `.venv`/tools izlenmiyor (`git ls-files` içinde `tools/` yok); çalışma ağacı temiz.

**Çalıştırılan Lab kontrolleri:** `sl128`: `cargo fmt --check` exit 0, `cargo clippy --all-targets --offline -- -D warnings` exit 0, `cargo test --locked --offline` → **7+7=14/14**; `python reference/sl128_ref.py` → "9 vectors verified"; `python scripts/check_links.py` → **markdown files: 58; relative links: 156; missing: 0**. CI'nin gerçek GitHub Actions koşusu bu ortamda gözlemlenmedi; workflow ve yerel komut sonuçları doğrulandı. Lab'da güncel RELEASE_NOTES/README/CI'da SBOM iddiası yoktur (yalnız eski doğrulama raporlarında tarihsel "SBOM yapılmadı" ifadeleri var); "Lab SBOM" iddiası kaldırılmış görünüyor. Lab docs'ta gerçek göreli `lab/` linki yok; kalan geçişler açıklayıcı backtick metinlerdir.

## 5. Sürüm, adlandırma, SBOM ve release durumu

### 5.1 Beta sürüm/adlandırma

Eşleme eksiksiz ve tutarlı: görünen **`vB-0.1 Beta`**, git etiketi **`vB-0.1-beta`**, Cargo **`0.1.0-beta.1`**. README(.tr) durum satırı + release names + feature/JSON/Lab paragrafları; CHANGELOG(.en) `[vB-0.1 Beta] (Mordecai)`; ROADMAP(.en) durum satırı + "Tamamlananlar/Completed" + "Devam eden/Ongoing"; SECURITY(.en) BETA; ARCHITECTURE/THREAT_MODEL güncel `vB-0.1 Beta (Mordecai)`; RELEASE_NOTES vB TR/EN H1'leri aynı. **Mordecai**, *Regular Show*'un gerçek/popüler Cartoon Network karakteri (bilgiye dayalı değerlendirme). v0.1 Finn the Human … v0.9 Bubbles adları ve eski etiketler korunmuş; `CHANGELOG`'ta v0.1–v0.9 başlıkları duruyor. Takma adların hayran seçimi olduğu/onay ima edilmediği yazılı. Test sayıları değişmemiş: **35 Windows / 36 Unix, 11 birim, 115 ACVP**. Ana README'de Lab testleri artık açıkça bağımsız sable-lab crate'ine ve kendi CI'ına atfediliyor; Lab 14/14 bağımsız depoda doğrulandı.

**İki küçük alpha kalıntısı:** `Cargo.toml:6` açıklaması hâlâ `(alpha)` ile bitiyor (`cargo metadata` ve paket açıklaması da alpha gösteriyor); `src/signing.rs:15` rustdoc uyarısı "Bu bir alpha sürümüdür" diyor. CLI (`src/main.rs:29,36,40`) `BETA`/`beta` olarak güncellenmiş. Bu iki metin beta sürüm adlandırmasıyla çelişiyor; düşük önemli düzeltme.

### 5.2 SBOM, lock ve reproducibility

`Cargo.toml:3`, kök `Cargo.lock`, `fuzz/Cargo.lock` → `0.1.0-beta.1`; yalnız sürüm satırı değişmiş; kök+fuzz `cargo metadata --offline --locked` exit 0. SBOM: CycloneDX 1.5, kök `pkg:cargo/sable@0.1.0-beta.1`, **139 bileşen / 140 node**, 263 kenar, 0 sarkan, 140/140 erişilebilir, 139/139 lisans ifadesi; `serialNumber=urn:uuid:6bec0c42-d4bc-5952-8c55-fbf1dfdcb89c`, timestamp yok; resmi `bom-1.5.schema.json` + jsonschema 4.26.0 → **0 hata**. İki üretim + commit'li `sbom.cdx.json` bayt-özdeş: SHA-256 `cfe5ccccdffda27623e31d2f56a2c356fea8aec952d15917333e5ccd6062cfa2`. Yeni normal/dev bağımlılığı yoktur. `scripts/check_reproducible.py --offline` varsayılan ortamda exit 0; iki çıktı da `f16efbe56bf5287996bb1bbaf75c2211301be2db496b9d641af4be946c44a30c`, 1.370.624 bayt, bayt-özdeş. (Hash v0.9'dan sürüm/uyarı metni değişikliği nedeniyle farklı; beklenen.)

### 5.3 GitHub release durumu

Ana repo GitHub API'sinde **9 release** (v0.1.0-alpha.1…v0.9.0-alpha.1) var; başlıklar önceki adlandırma biçimini koruyor (`Sable vX (Karakter) — ALPHA (unaudited)`), hepsi prerelease. vB-0.1-beta tag/release'i henüz yoktur. Lab deposunda 0 tag/0 release vardır; `vB-0.1-beta` yayın adımında eşzamanlı oluşturulacak. **Bunlar yayın adımı sınırlarıdır; hata değildir.**

**Gövde farkı (düşük bulgu):** v0.1–v0.9 GitHub release gövdeleri, Lab linkleri `https://github.com/Edipcm-hash/sable-lab/...` adreslerine çevrilmiş güncel yerel sürüm notlarıyla eşleşmiyor; ör. v0.9 gövdesi iki yerde hâlâ `lab/docs/research/independent-verification-v0.9.md` göreli bağlantısını taşıyor, yerel not ise sable-lab HTTPS URL'sini. Gövdeler repo'da `lab/` kalktıktan sonra eski relative hedefleri göstermeye devam ediyor; başlıklar ise doğru/korunmuş. İstenirse `gh release edit` ile güncel TR notlarla senkronlanmalı; bu incelemede yalnız tespit edildi, düzenlenmedi.

## 6. Bulgular (önem sırasıyla)

1. **[Düşük-orta — yayın öncesi] EN vB doğrulama raporu eksik.** Son durum: 39 `.md`, 38 tam çift + 1 karşılıksız TR raporu, 352 göreli bağlantı, **2 eksik** — `RELEASE_NOTES_vB-0.1-beta.en.md:77,118` → `docs/research/independent-verification-vB-0.1.en.md`. EN rapor dil değiştiricisiyle eklenmeli; sonra TR rapora EN switcher eklenmeli (40 `.md` / 39 tam çift / 353 göreli bağlantı / 0 eksik beklenir). TR rapor `docs/research/independent-verification-vB-0.1.md` bu incelemede oluşturuldu.
2. **[Düşük — belge/link bakımı] v0.1–v0.9 GitHub release gövdeleri güncel yerel Lab URL'leriyle senkron değil.** Başlıklar korunmuş; gövdeler eski göreli `lab/...` linklerini içeriyor (v0.9 karşılaştırması §5.3). Güncel TR notlarla `gh release edit` gerekli olabilir.
3. **[Düşük — adlandırma] `Cargo.toml:6` açıklaması ve `src/signing.rs:15` rustdoc'u hâlâ alpha diyor.** Beta hattına geçildiğine göre `(alpha)` → `(beta)` ve rustdoc "alpha sürümü" → "beta sürümü" olmalı. CLI ve belgeler beta ile tutarlı.
4. **[Düşük — test/benchmark sınırı] AES-GCM için sabit deterministic known-answer/ciphertext regresyon testi yok;** ACVP yalnız ML-KEM/ML-DSA vektörlerini kapsıyor. Roundtrip/signing/CLI testleri yeni in-place yolları fiilen çalıştırıyor ve `aes-gcm`/`aead` kaynağı format denkliğini destekliyor; yine de eski/yeni bayt-özdeşliğini sabitleyen bir KAT testi gelecekteki biçim kaymasına karşı faydalı olur. Benchmark baseline değerleri bu turda yeniden ölçülmedi (sağlanan kayda dayanıyor); bizim üç vB ölçümümüz iddialarla uyumlu.

**Kalan riskler:** BETA dahi olsa bağımsız kriptografik/yazılım denetimi yok; `verify` yalnız imza transcript'ini doğrular, AEAD/çözülebilirlik/sahiplik/tazelik sağlamaz; `inspect` imza doğrulamaz; reproducibility kontrollü aynı ortam kontrolüdür, CI koşuları burada gözlemlenmedi; Lab GitHub Actions koşusu gözlemlenmedi, yalnız workflow/yerel komutlar doğrulandı; Lab vB tag/release ve ana vB tag/release henüz yayınlanmadı; `sl128` araştırma kodudur, güvenlik iddiası yoktur; uzun fuzz/SMT/yan kanal kampanyası yoktur; benchmark tek makine/gürültülü smoke ölçümdür; testlerin/ACVP'nin/SBOM'un geçmesi güvenlik kanıtı değildir.

**Sonuç:** vB-0.1 Beta'nın ana teknik değişikliği doğru: in-place AEAD, aynı AAD/nonce/tag/çerçeve ile çalışıyor; decrypt geçici düz metnini başarı/hata yollarında zeroize ediyor; verify hash kapsamı korunmuş. Benchmark iddiaları bizim ölçümlerimizle tutarlı ve aşırı değil. Sable Lab gerçekten ayrı, public, geçmişi korunmuş ve kendi CI/KAT'ları olan bir depo; ana depo lab'ı kaldırmış ve Lab URL'leri çalışıyor. Beta sürüm/adlandırma tutarlı; yukarıdaki üç düşük belge/adlandırma bulgusu ve EN raporu kapatılmalıdır. Kritik veya orta-yüksek önemli kod/kriptografik hata bulunmadı.

---

## Addendum — düzeltme doğrulaması (2026-12-20, 16:15–16:16 +03:00)

**Durum:** Ana depo `main`, `HEAD = caf7a0a`; düzeltmeler commit edilmemiş çalışma ağacında. Bu addendum'da yalnızca bu rapor dosyası değiştirildi; Lab deposuna dokunulmadı. Yukarıdaki ilk-tur bölümleri ilk inceleme anını kaydeder; güncel durum aşağıdaki gibidir.

| Önceki bulgu | Son hâlin doğrulaması | Sonuç |
|---|---|---|
| §6.3 Cargo açıklaması ve rustdoc'larda alpha kalıntısı | `Cargo.toml:6` → `(beta)`; `src/lib.rs:3` "**beta sürümü**", `:15` "Bu sürüm bir beta'dır"; `src/main.rs:1` "(beta)", `:29,:36,:40` beta/BETA; `src/signing.rs:15` "Bu bir beta sürümüdür"; `src/identity.rs:617` "beta'da henüz uygulanmamaktadır". `Cargo.toml` + `src/*.rs` üzerinde `alpha`/`ALPHA`/`MVP` taraması **0 eşleşme**; `cargo metadata` açıklaması `(beta)` gösteriyor. | **PASS** |
| §6.2 GitHub v0.1–v0.9 release gövdeleri yerel notlarla eşleşmiyordu | GitHub API'de 9 release de (v0.1.0-alpha.1…v0.9.0-alpha.1) yeniden okundu; her birinin gövdesi normalize edilmiş satır sonlarıyla güncel yerel `RELEASE_NOTES_vX.md` (TR) dosyasıyla **birebir eşit**. Başlıklar değişmemiş (`Sable vX (Karakter) — ALPHA (unaudited)`); Lab linkleri artık `sable-lab` HTTPS URL'leri. vB release'i henüz yok. | **PASS** |

**Hızlı doğrulama:** `cargo check --locked --offline --all-targets` exit 0; `cargo fmt --check` exit 0; metadata `--offline --locked` başarılı; `Cargo.toml`/`src/*.rs` metin değişiklikleri derleniyor. Kod davranışı değişmediği için tam test seti yeniden koşulmadı; önceki 35/35, Lab 14/14, SBOM, benchmark ve reprodüksiyon sonuçları bu metin düzeltmelerinden etkilenmez.

**Bağlantı durumu:** TR rapora İngilizce dil değiştiricisi eklenmiş → dil değiştiricileri **39/39** doğru. İnceleme anında (16:16:01) `docs/research/independent-verification-vB-0.1.en.md` henüz oluşmamıştı; bu nedenle 39 `.md`'de 353 göreli bağlantının **3'ü eksik**: `RELEASE_NOTES_vB-0.1-beta.en.md:77,118` (EN rapor bağlantıları) ve TR raporun İngilizce switcher'ı. EN rapor eklendiğinde bu üç bağlantı da çözülür; beklenen son durum **40 `.md` / 39 tam çift / 354 göreli bağlantı / 0 eksik**. Bu, ilk turdaki "EN raporu bekleniyor" maddesinin devamıdır; yeni bir sorun değildir.

**Kalan durum:** İlk turdaki iki düşük bulgu (GitHub gövdeleri ve Cargo/rustdoc alpha kalıntısı) kapatıldı; kod değişmedi. Test/benchmark sınırı notu (deterministic AES-GCM KAT önerisi, baseline'ın yeniden ölçülmemesi) geçerliliğini koruyor. Tek açık iş, talep edilmiş EN vB raporunun gelmesidir. Değişmeyen sınırlar: ana vB ve Lab vB tag/release'leri henüz yayınlanmadı; Lab GitHub Actions koşusu ve ana CI koşuları burada gözlemlenmedi; benchmark baseline'ı yeniden ölçülmedi; AES-GCM deterministic KAT önerisi ve alpha/beta dışı genel riskler (bağımsız denetim yok, AEAD/çözülebilirlik/sahiplik/yan kanal sınırları) sürüyor.
