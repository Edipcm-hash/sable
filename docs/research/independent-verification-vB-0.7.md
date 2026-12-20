# Sable vB-0.7 Beta (Ed) — Bağımsız Doğrulama Raporu

> **Türkçe** | [English](independent-verification-vB-0.7.en.md)

- **Tarih:** 2026-12-21, 00:48–00:56 (+03:00)
- **Ana depo:** `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = 342960bc7f0bb9149bed5e0e79ecbe368ecb65a4` (`release prep: Sable vB-0.7 Beta (Ed) - two new DudeCT probes, side-channel note and Lab byte-codec test`); çalışma ağacı temiz, commit henüz push/tag edilmedi.
- **Lab deposu:** `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = dd116173d5f5ba1c8d934d346060d5a2885584a7` (`vB-0.7 Beta (Ed) - byte-codec regression test and beta notes`); GitHub `main` aynı SHA, public/pushed.
- **Kapsam:** Yalnızca bu yeni rapor dosyası oluşturuldu; başka dosya değiştirilmedi. Uzun fuzz/SMT/yan kanal kampanyası yapılmadı. CI koşuları burada gözlemlenemedi. vB-0.7 tag/release/assetleri henüz yoktur.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Baseline ve depolar | PASS | Ana `342960b`, temiz, push/tag yok; Lab `dd11617`, temiz, uzak `main` aynı; vB-0.7 release yok |
| 2 | Kök testleri (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 12 birim + 5 ACVP + 4 CLI + 1 known_answer + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **37/37**, exit 0 |
| 3 | Doküman testleri | **PASS** | `cargo test --doc --offline --locked --quiet`: 1/1, exit 0 |
| 4 | Clippy + fmt | **PASS** | `clippy --all-targets -DenyWarnings` exit 0; `cargo fmt --check` exit 0; `cargo check --example timing_probe` exit 0 |
| 5 | Linux hedefi + cargo deny | **PASS** | Linux `cargo check --all-targets --offline` exit 0; `cargo deny check`: advisories/bans/licenses/sources ok, yalnız 12 duplicate uyarısı |
| 6 | Test Me smoke | **PASS** | `sable 0.7.0-beta.1` release binary ile **PASS: 43 checks in 0.1s**, exit 0; geçici klasör kalmadı |
| 7 | Reprodüksiyon | **PASS (kontrollü ortam)** | `check_reproducible.py --offline` exit 0; iki build de `27f5406fb5f8322cb2e36b5a13cd11b7b4b012f252aaa9c1f4851e2bc6762107`, **1.375.744 bayt** |
| 8 | Sürüm / lock / metadata / bağımlılık | **PASS** | Cargo.toml + kök Cargo.lock + fuzz/Cargo.lock → `0.7.0-beta.1`; kök + fuzz metadata `--offline --locked` exit 0; fuzz altı bin (`decrypt, identity, inspect, public_keys, valid_mutations, verify`); yeni normal/dev bağımlılığı yok |
| 9 | SBOM üretimi ve şeması | **PASS** | Commit'li + yeni üretim bayt-özdeş SHA-256 `f427af090b6c8591a6d756126d44cd8aece3eda28408800adcb17aeec8133d0f`; kök `sable@0.7.0-beta.1`, **139 bileşen / 140 node**; `validate_sbom.py --schema target/bom-1.5.schema.json` exit 0, 0 hata |
| 10 | Python scriptleri | **PASS** | `python -m py_compile scripts/*.py` (5 script) exit 0 |
| 11 | Yeni AES-GCM probu | **PASS** | `cargo run --release --offline --example timing_probe -- --filter aes256gcm` exit 0; `aes256gcm_tag_valid_vs_invalid` çalıştı. Sabit anahtar `[0x42;32]`, nonce `[0x11;12]`, AAD `sable/timing-probe/aead`, sabit 64 B ciphertext; geçerli tag ile `invalid[0] ^= 0x01` aynı uzunlukta; `black_box(result.is_ok())` var |
| 12 | Yeni Ed25519 probu | **PASS** | `--filter ed25519` exit 0; `ed25519_verify_valid_vs_invalid` çalıştı. Sabit `[0x24;32]` imza anahtarı/mesaj; geçerli imza ile `invalid_bytes[0] ^= 0x01` aynı 64 B; `verify_strict(black_box(message), black_box(&signature))` + `black_box(ok)` var |
| 13 | Mevcut iki prob | **PASS** | `--filter x25519` ve `--filter mlkem` exit 0, `x25519_scalar_bit3` ve `mlkem_decapsulation_valid_vs_invalid` çalıştı; probe listesi dört |
| 14 | Bağımsız probe gözlemleri | **PASS (gürültülü/tek makine)** | AES üç yeni çalıştırma: t `+16.80 · +16.25 · +6.04`, tau `0.119 · 0.115 · 0.043`, n ~0.020M. Ed25519: t `+87.82 · +88.87 · +86.90`, tau `0.81–0.92`, n ~0.009–0.012M. Doküman değerleriyle aynı yön/büyüklük sınıfı; tam sayılar farklı (gürültü ve seed), bu beklenen varyasyon |
| 15 | `docs/SIDE_CHANNEL.md/.en.md` | **PASS (küçük belge notları §3)** | Dört prob tablosu, dört doğru filtre komutu, üçer çalıştırma t/tau/n değerleri, "kanıt değil", "açık veri, gizli anahtar değil", CI'da koşmadığı, güç/EM/önbellek dışı olduğu açıkça yazılı; aşırı iddia yok |
| 16 | Bellek kapsamı | **PASS** | vB-0.7 commit'inde `src/` dosyası değişmemiş; yeni kilit iddiası yok. SIDE_CHANNEL `.md:55-66` / `.en.md:55-66`: `LockedBuffer` 64 KiB, `LockedKey` 4 KiB usable, kilit best-effort; uzun ömürlü Identity/signing, Argon2id, shared_x/shared_ml/ikm ve bağımlılık kopyaları kilitli değil; kod/belge tutarlı |
| 17 | README(.tr) | **PASS** | vB-0.7 Beta (Ed), Lab **18 test**, dört DudeCT probu, SIDE_CHANNEL linki, release-notes linki, release names; test snapshot vB-0.7; binary görselde 1.375.744 B |
| 18 | CHANGELOG / ROADMAP / güvenlik belgeleri | **PASS (küçük eski ifade §3.2)** | CHANGELOG `[vB-0.7 Beta] (Ed)`; ROADMAP vB-0.7 satırı + Tamamlananlar + Ongoing yan kanal maddesi dört prob; SECURITY/ARCHITECTURE/THREAT_MODEL başlık/sürüm vB-0.7; `docs/SIDE_CHANNEL` TR/EN çifti; Bloo→Ed geçişi ve eski adlar korunmuş |
| 19 | Release-notes klasörleri | **PASS** | Ana `release-notes/` **34 dosya** = 32 not (16 sürüm × TR/EN) + 2 indeks; indeks **16 satır**; vB-0.7 TR/EN ve indeks satırı var. Lab `release-notes/` **16 dosya** = 14 not (7 beta × TR/EN) + 2 indeks; indeks **7 satır** |
| 20 | Ana link taraması (rapor öncesi) | **PASS/FAIL (beklenen)** | **74 `.md`**, 37 tam çift, 74/74 switcher, **798 göreli bağlantı**, **6 eksik** — hepsi henüz yazılmamış vB-0.7 rapor linkleri: README EN/TR (2) + vB-0.7 TR/EN notları (4) |
| 21 | Bu rapor sonrası ana linkler | **FAIL (düşük-orta, EN raporu bekleniyor)** | **75 `.md`**, 37 tam çift + 1 karşılıksız TR raporu; 798 göreli bağlantı, kalan **3 eksik**: `README.md:188`, `release-notes/RELEASE_NOTES_vB-0.7-beta.en.md:93,144` → EN rapor |
| 22 | Görseller | **PASS (bir düşük notla §3.3)** | `test-summary-vB-0.7.{en,tr}.png`, `fuzz-targets-vB-0.7.{en,tr}.png` var ve README'de bağlı; container SVG/PNG vB-0.7 rozetli; EN test görselinde Ed, 21 Dec 2026, 37/38, 43, 115, **18/18 Lab**, `1.375.744 B` doğru; fuzz haritası altı hedef |
| 23 | GitHub release durumu | **PASS (yayın sınırı)** | Ana repoda **15 release** (v0.1–v0.9 + vB-0.1–vB-0.6); 15 gövde güncel TR notlarıyla birebir; vB-0.6 release'inde 4 asset var, diğerlerinde 0; vB-0.7 yok. Lab'da vB-0.1–vB-0.6 altı beta yayını var |
| 24 | Lab vB-0.7 | **PASS** | `sl128` **0.2.2**; **7 kütüphane + 11 entegrasyon = 18/18**; Python **9/9**; fmt/clippy exit 0; link **72 md / 258 göreli link / 0 eksik**; yeni `byte_codecs_roundtrip_and_use_little_endian_words` doğru; README(.en) vB-0.7 (Ed), 18 test, release-notes linki; `main` `dd11617`, GitHub public/pushed |
| 25 | Tedarik zinciri CI'ının bozulmadığı | **PASS (statik; CI koşusu yok)** | `ci.yml` geçerli YAML; önceki SBOM şema/paketleme adımları ve `--allow-untagged` korunmuş; temiz ağaçta `package_release.py --tag ci --allow-untagged` exit 0, `working_tree_dirty=false`, `tag_commit_verified=false`; `--tag ci` (allow yok) exit 1. `windows-test` job'ı ve MSVC/GNU kapsam notu duruyor |

## 2. Yan kanal probları — teknik inceleme

### 2.1 AES-256-GCM probu

`examples/timing_probe.rs:87-115` `aes256gcm_tag_valid_vs_invalid`: `Aes256Gcm::new_from_slice(&[0x42u8; 32])` sabit anahtar; nonce `[0x11;12]`, AAD `sable/timing-probe/aead`, 64 B `sealed` sabit; `encrypt_in_place_detached` ile geçerli tag üretiliyor. `invalid = tag; invalid[0] ^= 0x01;` yalnız ilk etiket baytının ilk biti değişiyor; iki sınıf da 16 B etiket, aynı ciphertext/nonce/AAD/anahtar. 20.000 girdi önceden sınıf etiketiyle üretiliyor; her iterasyon `sealed.clone()` üzerinde `decrypt_in_place_detached` çalışıyor; `black_box(result.is_ok())` var. Bu, geçerli/geçersiz **açık** etiketin doğrulama yolunu karşılaştırır; gizli anahtar/mesaj farkı değildir. Kod doğru ve yalnız hedef değişkeni (etiket) farklıdır.

### 2.2 Ed25519 probu

`examples/timing_probe.rs:121-148` `ed25519_verify_valid_vs_invalid`: `EdSigningKey::from_bytes(&[0x24u8; 32])`, sabit mesaj `sable/timing-probe/ed25519`; `signing.sign(message)` geçerli imza; `invalid_bytes = valid.to_bytes(); invalid_bytes[0] ^= 0x01;` yalnız ilk imza baytının ilk biti farklı; `EdSignature::from_bytes` ile aynı 64 B uzunluk. `verifying.verify_strict(black_box(message), black_box(&signature))`; `black_box(ok)`. Aynı anahtar/mesaj, yalnız imza biti farklı; geçerli/geçersiz açık veridir. Kod doğru.

### 2.3 Çalıştırma ve dürüstlük

Dört prob `ctbench_main!` içinde: `x25519_scalar_bit3`, `mlkem_decapsulation_valid_vs_invalid`, `aes256gcm_tag_valid_vs_invalid`, `ed25519_verify_valid_vs_invalid`. Release example derlendi; yeni iki prob ve mevcut iki prob toplam dört filtreyle exit 0 çalıştı. `SIDE_CHANNEL.md/.en.md` dört probun sınıflarını, doğru komutları (`--filter aes256gcm`, `--filter ed25519`), üçer çalıştırmanın t/tau/n değerlerini tablolarla veriyor; "kanıt değil", "sabit zamanlılık iddiası için kullanılamaz", "açık veri / gizli anahtar değil", "CI'da koşmaz", güç/EM/önbellek/spekülatif yürütme kapsam dışı ve bağımsız uzman incelemesi yok ifadeleri açık. Ton aşırı iddialı değil; Ed25519 farkını doğrulama sonucu hata yoluna/geçersiz imza kod çözümüne bağlayabileceğini, AES-GCM t değerlerinin çalıştırmalar arasında değiştiğini dürüstçe söylüyor. Benim bağımsız çalıştırmalarımda AES t `+16.80/+16.25/+6.04` (tau `0.119/0.115/0.043`, n ~0.020M), Ed25519 t `+87.82/+88.87/+86.90` (tau `0.81–0.92`, n ~0.009–0.012M) çıktı; Ed için büyük etki, AES için oynak t aynı nitelikte; dokümandaki kesin sayılar farklı bir oturumun gözlemi olarak makul. Bu, tek makine/derleyici/seed/gürültüyle sınırlıdır.

## 3. Bulgular (önem sırasıyla)

### 3.1 DÜŞÜK — `examples/timing_probe.rs` modül yorumundaki filtre adı yanlış: `--filter aead`

`examples/timing_probe.rs:6` üst yorumda `cargo run --release --example timing_probe -- --filter aead` yazıyor; oysa ctbench fonksiyonunun adı `aes256gcm_tag_valid_vs_invalid` ve `--filter` bu adla eşleşiyor. Gerçek deneme: `--filter aead` → **`running 0 benches`**, exit 0; `--filter aes256gcm` → ilgili prob çalışıyor. `SIDE_CHANNEL.md/.en.md` ve README doğru filtresi (`aes256gcm`) kullanıyor; yalnız kaynak dosyanın run-comment'i yanıltıcı. Düzeltme: üst yorumdaki komutu `--filter aes256gcm` yapmak. (Düşük, belge/örnek kullanım hatası; kodun ölçümü doğru.)

### 3.2 DÜŞÜK — `docs/THREAT_MODEL.md` T7 hâlâ yalnız iki prob / tek çalıştırma diyor

`docs/THREAT_MODEL.md:73` ve `docs/THREAT_MODEL.en.md:75` T7 “ayrıntılı hata sızdırma/oracle” satırının art kısmında: “Yalnızca keşifsel DudeCT probu var (**X25519 ve ML-KEM; tek çalıştırma**); kapsamlı yan kanal incelemesi veya sabit zamanlılık kanıtı yok.” vB-0.7'de artık **dört** prob (`aes256gcm_tag_valid_vs_invalid`, `ed25519_verify_valid_vs_invalid` dahil) ve yeni iki prob için üçer yerel çalıştırma belgelendi (`SIDE_CHANNEL`, README, release notları). Tehdit modelinin bu satırı güncellenmemiş; “dört keşifsel prob, iki yeni prob üçer kez yerel, tek makine; kanıt değil” biçiminde düzeltilmeli. Bu, tehdit modeli ile yeni SIDE_CHANNEL anlatısı arasında bir belge tutarsızlığıdır; kod hatası değildir.

### 3.3 DÜŞÜK — vB-0.7 test snapshot görseli “CI results / 0 broken relative links” diyor, CI ve raporlar henüz yok

`docs/assets/test-summary-vB-0.7.en.png` (ve TR görseli) “RELEASE GATES / vB-0.7 · CI results” altında `links — 0 broken relative links` ve `test PASS ...` gösteriyor; üst satırda “what the published tree passed” yazıyor. Oysa commit `342960b` push/tag edilmedi, CI koşusu yok ve vB-0.7 doğrulama raporları henüz bulunmadığı için ana taramada **6 eksik link** vardı (`README.md:188`, `README.tr.md:189`, vB-0.7 TR/EN notları; bu raporla TR tarafı kapandı, EN 3 eksik kaldı). Görseldeki sayısal değerler (37/38, 43, 115, 18/18, 1.375.744 B) doğru; ancak “CI results / 0 broken links / published tree” ifadeleri şu anki durumla uyumlu değil. Ya CI ve her iki rapor tamamlandıktan sonra güncellenmeli ya da “expected gates / pre-publication snapshot” olarak etiketlenmeli.

### 3.4 Bilgi notu — örnek sayısı etiketi

`SIDE_CHANNEL.md` tablosunda “Örnek/Samples” sütunu dört prob için de 20.000 yazıyor; oysa aynı belgenin ölçüm tablosundaki DudeCT `n` değeri AES için ~0,020M, Ed25519 için ~0,007–0,008M (benim çalıştırmalarım ~0,009–0,012M). Bu bir çelişki değil: 20.000 önceden üretilen girdi havuzu, `n` ise DudeCT'nin ölçümde kullandığı efektif örnek sayısıdır; yine de okuyucunun karıştırmaması için sütun başlığı “üretilen girdi/planned inputs” olarak netleştirilebilir. Düşük öncelikli açıklık notu; ölçüm iddiası değildir.

## 4. Sürüm, belge ve görsel tutarlılığı

- **Ed** (*Ed, Edd n Eddy*) gerçek/popüler bir Cartoon Network karakteridir. README(.tr) vB-0.7 Beta (Ed), 18 Lab testi, dört DudeCT probu, `docs/SIDE_CHANNEL` linki, release-notes linki ve release names tablosu; CHANGELOG `[vB-0.7 Beta] (Ed)`; ROADMAP vB-0.7 satırı + Tamamlananlar + Ongoing yan kanal maddesi; SECURITY/ARCHITECTURE/THREAT_MODEL vB-0.7 başlıkları; v0.1–v0.9 + vB-0.1–vB-0.6 adları korunmuş.
- `docs/SIDE_CHANNEL.md` ve `.en.md` yeni ve iki dilde aynı yapıda; README(.tr) dört probu sayıyor; release notları dört probu, bellek kapsamını, Lab 18 testi, CI kapsamını ve BETA/kanıt değil sınırlarını doğru sayıyor. Release notlarında ciddi typo/yanlış ifade bulmadım; “vB-0.7 yayınına ... eklenir” cümlesi “to the release” anlamında gramer olarak doğru ve assetlerin henüz eklenmediğini okuyucuya yanlış söylemiyor (yayınla birlikte eklenir).
- Ana `release-notes/` 34 dosya/16 satır, Lab 16 dosya/7 satır. Bağlantılar rapor öncesi **74 md/37 tam çift/798 göreli link/6 eksik**, hepsi vB-0.7 raporuna ait; bu TR rapor sonrası 75 md, 37 tam çift + 1 karşılıksız TR, 798 link, EN için 3 eksik. Rapor öncesi/başka eski sürümlerde kırık link yok.
- Görseller: vB-0.7 `test-summary` ve `fuzz-targets` PNG'leri mevcut; README bağlantıları çalışıyor; container SVG/PNG vB-0.7 rozetli; test görselinde Ed, 21 Dec 2026, 37/38, 43, 115, 18/18 ve 1.375.744 B doğru. Tek düşük not §3.3'teki “CI results/0 broken links” öncesi durumdur.
- GitHub: Ana repoda 15 release (v0.1–v0.9 + vB-0.1–vB-0.6); 15 gövde güncel TR notlarıyla birebir; başlıklar korunmuş; vB-0.6 release'inde 4 asset (SBOM, manifest, checksum, zip) var, diğer 14'te asset yok; vB-0.7 release/tag yok. Lab'da vB-0.1–vB-0.6 altı beta yayını var, vB-0.7 yok. Tag + paketleme + asset yükleme yayın adımındadır; CI koşusu bekleniyor.

## 5. Lab vB-0.7

`byte_codecs_roundtrip_and_use_little_endian_words` (`sl128/tests/sl128.rs:398+`) 16 baytlık bloğu `[0x3322_1100, 0x7766_5544, 0xbbaa_9988, 0xffeeddcc]` beklenen küçük-endian kelimelerle karşılaştırıyor; `block_to_bytes` ile aynı baytlara dönüşü doğruluyor. 32 baytlık anahtar için `key_from_bytes` sonucunun `key[0]` = ilk 4 bayt LE ve `key[7]` = 28..32 bayt LE olduğunu, `key_to_bytes` ile aynı baytlara döndüğünü kontrol ediyor. Test doğru ve gerçekten LE düzenini + gidiş-dönüşü kapsıyor; 7 kütüphane + 11 entegrasyon = **18/18** test geçti. Python referansı **9/9**, fmt/clippy temiz, link **72 md / 258 göreli link / 0 eksik**. README(.en) vB-0.7 (Ed), 18 test, release-notes linki doğru; `sl128` crate sürümü **0.2.2** değişmemiş; `git rev-parse HEAD` ve GitHub `main` `dd11617`; public/pushed. Lab CI koşusu burada gözlemlenmedi; Lab hâlâ deneysel araştırma kodu, güvenlik iddiası yok.

## 6. Tedarik zinciri / sürüm kontrolü

- `Cargo.toml`, kök `Cargo.lock`, `fuzz/Cargo.lock` → `0.7.0-beta.1`; metadata `--offline --locked` kök+fuzz exit 0; fuzz altı bin; yeni bağımlılık yok. SBOM `sable@0.7.0-beta.1`, 139/140, deterministik `f427af…`, `validate_sbom.py --schema` exit 0; reproducibility iki build `27f5406f…`, 1.375.744 B.
- vB-0.7 commit'inde `src/` ve `src/mem.rs` değişmedi (yalnız examples/docs/version/SBOM); dolayısıyla yeni kilit iddiası yok, önceki LockedBuffer/LockedKey kapsamı ve zeroize sınırları geçerli.
- `ci.yml` geçerli; SBOM üret/diff/şema adımları, `jsonschema==4.23.0`, paketleme smoke `--allow-untagged`, `sha256sum -c`, `windows-test` job'ı ve MSVC/GNU kapsam notu korunmuş. Temiz ağaçta `package_release.py --tag ci --allow-untagged` exit 0, `tag_commit_verified=false`, `working_tree_dirty=false`, binary `ab334928…`/1.375.744 B; `--tag ci` bayraksız exit 1 (tag yok). CI koşuları gözlemlenmedi.

## 7. Kalan riskler

- BETA, dış bağımsız denetim yok; SIDE_CHANNEL probları keşifseldir; uzun/çoklu ölçüm, bağımsız donanım, güç/EM/önbellek/spekülatif yürütme ve uzman incelemesi yok. DudeCT sonuçları sabit zamanlılık kanıtı değildir.
- vB-0.7 tag/release/asset yüklemesi henüz yapılmadı; GitHub assetleri yayın adımından sonra ayrıca doğrulanmalı; CI koşuları bekleniyor.
- Kod imzası, imzalı checksum, SLSA/build provenance yok; SHA256SUMS yalnız bütünlük kontrolüdür. Action'lar commit SHA'sına pinli değil, `cargo-fuzz` sürümü sabit değil (#19); lisans seçilmedi / `LICENSE` yok (#26). Uzun fuzz/SMT yok; LockedKey yalnız usable payload'ı sıfırlar; uzun ömürlü Identity/signing anahtarları, Argon2id belleği, shared_x/shared_ml/ikm ve bağımlılık kopyaları kilitli değil; `verify` yalnız imza transkriptini doğrular; Lab `sl128` üretim dışıdır.
- Bu rapor yerel kod/test/ölçüm doğrulamasıdır; bağımsız dış güvenlik denetimi değildir. Raporlanan yeni probe t değerleri tek makine/seed/gürültüyle sınırlıdır.

**Sonuç:** vB-0.7'nin iki yeni DudeCT probu kod ve çalıştırma açısından doğru; AES/Ed25519 açık veri sınıfları aynı uzunluk ve sabit anahtar/mesaj/AAD ile yalnız etiket/imza biti farklı; dört probun tamamı release'te çalışıyor. `SIDE_CHANNEL` belgesi sayıları, sınırları ve “kanıt değil / açık veri” çerçevesini dürüstçe veriyor; bağımsız çalıştırmalarım aynı yön/büyüklük sınıfını gösterdi. Sürüm 0.7.0-beta.1, SBOM `f427af…` 139/140 + şema 0 hata, repro `27f5406f…` / 1.375.744 B, Test Me 43 ve Lab 18/18 geçti; belge/link/görsel tutarlılığı güçlü. Bulgular düşük önemli: `--filter aead` modül yorumu yanlış (§3.1), THREAT_MODEL T7'de yalnız iki prob/tek çalıştırma kalmış (§3.2), test snapshot görselinin “CI results / 0 broken links / published tree” ifadeleri güncel durumdan önce (§3.3); ayrıca §3.4 örnek sayısı etiketi netlik notu. Kritik veya yüksek önemli yeni bir kod/kriptografik güvenlik hatası bulmadım.

---

## Addendum — düzeltme doğrulaması (2026-12-21, 00:52 +03:00)

**Durum:** Ana depo `main` hâlâ `HEAD = 342960b`; düzeltmeler commit edilmemiş çalışma ağacında. Lab `dd11617` değişmedi. Bu addendum'da yalnızca bu rapor dosyası değiştirildi; EN vB-0.7 raporu henüz gelmedi, TR rapora EN switcher eklendi.

| Önceki düşük bulgu | Son hâlin doğrulaması | Sonuç |
|---|---|---|
| §3.1 `timing_probe.rs` modül yorumu `--filter aead` | `examples/timing_probe.rs:6` artık `--filter aes256gcm`; gerçek window adı ve SIDE_CHANNEL komutlarıyla uyumlu. Önceki turda `--filter aead`'ın 0 bench, `--filter aes256gcm`'in ilgili probu çalıştırdığı doğrulanmıştı; değişiklik yalnız yorum. | **PASS** |
| §3.2 THREAT_MODEL T7 yalnız iki prob / tek çalıştırma diyordu | `docs/THREAT_MODEL.md:73` / `.en.md:75`: T7 artık **dört** keşifsel DudeCT probunu (X25519, ML-KEM, AES-GCM etiketi, Ed25519 doğrulama), yeni ikisinin vB-0.7'de üçer yerel çalıştırmasını, açık veri farkı olduğunu ve kanıt olmadığını söylüyor. SIDE_CHANNEL/README ile tutarlı. | **PASS** |
| §3.4 SIDE_CHANNEL “Örnek/Samples” başlığı DudeCT n'iyle karışabiliyordu | `docs/SIDE_CHANNEL.md:11` başlığı **“Girdi havuzu”**, `.en.md:11` **“Input pool”** olmuş; sayısal değerler ve ölçüm `n` sütunu değişmemiş. Belirsizlik kalkmış. | **PASS** |
| §3.3 Test snapshot görselleri “published tree / CI results / 0 broken links” diyordu | `docs/assets/test-summary-vB-0.7.en.png` ve `.tr.png` yeniden üretilmiş: “what the release candidate is checked for” / “yayın adayının kontrol edildiği alanlar”, “CI gate” / “CI kapısı”, “relative link check” / “göreli bağlantı kontrolü”. Değerler aynı ve doğru: 37/38 Rust, 43 Test Me, 115 ACVP, 18/18 Lab, 1.375.744 B. Her iki görseli de açıp doğruladım. | **PASS** |

**Bağlantı durumu:** TR raporda EN switcher var; `docs/research/independent-verification-vB-0.7.en.md` henüz yok. İnceleme anında beklenen durum: **75 `.md`**, 37 tam çift + 1 karşılıksız TR raporu, **799 göreli bağlantı**, **4 eksik** — `README.md:188`, `release-notes/RELEASE_NOTES_vB-0.7-beta.en.md:93,144` ve TR raporun EN switcher'ı. EN rapor gelince beklenen **76 `.md` / 38 tam çift / 800 göreli bağlantı / 0 eksik**.

**Doğrulama kapsamı:** Rust kodu (`examples/` yorumu hariç), CLI, testler, Lab ve SBOM değişmedi; önceki **37/37**, Test Me **43**, repro **27f5406f… / 1.375.744 B**, SBOM **f427af… 139/140 + şema 0 hata**, Lab **18/18** sonuçları geçerli. Gerçek vB-0.7 tag/release/asset yüklemesi ve CI koşusu yayın adımında bekliyor; #19/#26 ve diğer BETA sınırları değişmedi. Kalan önemli bulgu yoktur.
