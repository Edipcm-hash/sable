# Sable v1.0 Stable Untested — Bağımsız Doğrulama ve Giriş Kapısı Raporu

> **Türkçe** | [English](independent-verification-v1.0.en.md)

- **Tarih:** 2026-12-21, 15:53–16:04 (+03:00)
- **Nihai denetim baseline'ı:** Ana depo `C:\Users\Administrator\Desktop\DigEngine`, `main`, `HEAD = ea3e0b749ce91a2d4368f17cb4a8aced974446f6` (`tests: avoid unused symlink assignment on Unix`); çalışma ağacı temiz, commit henüz push/tag edilmedi. Lab deposu `C:\Users\Administrator\Desktop\sable-lab`, `main`, `HEAD = 12507beab6a9bb437145287e20668a1b6a4136a3`; GitHub `main` aynı SHA, public/pushed.
- **Drift notu:** Denetim `5f8b6cd` temizliğiyle başladı; lead bu sırada güvenlik-inceleme kapanış düzeltmelerini `730e9ac`, ardından yalnız `tests/cli.rs` symlink testini düzelten `ea3e0b7`'yi push etti. Nihai PASS/FAIL tablosu ve tüm ölçümler `ea3e0b7` içindir. `5f8b6cd`'de ölçülen `87cb06b3…` / 1.379.328 B değeri, CLI uyarı metni değişikliğinden sonra geçersizdir; güncel değer `a14bdafe…` / 1.379.840 B'dir.
- **Kapsam:** Yalnızca bu yeni rapor dosyası oluşturuldu; başka dosya değiştirilmedi. Test/paketleme çıktıları `target/` altındadır. Uzun fuzz/SMT/yan kanal kampanyası yapılmadı; CI koşuları burada gözlemlenemedi; v1.0.0 tag/release/assetleri henüz yok.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Baseline ve depolar | **PASS (drift notu ile)** | Ana `ea3e0b7`, temiz; Lab `12507be`, temiz, GitHub `main` aynı; v1.0.0 tag/release yok |
| 2 | Kök testleri (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 12 birim + 5 ACVP + 4 CLI + 1 known_answer + 1 json_contract + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **38/38**, exit 0 |
| 3 | Doküman testleri | **PASS** | `cargo test --doc --offline --locked`: **1/1**, exit 0 |
| 4 | Windows clippy + fmt | **PASS** | `clippy --all-targets -DenyWarnings` exit 0; `cargo fmt --check` exit 0 |
| 5 | **Linux/CI clippy kapısı** | **PASS (ea3e0b7'de kapatıldı §3.1)** | `cargo clippy --all-targets --target x86_64-unknown-linux-gnu --offline -- -D warnings` → **exit 0**; `tests/cli.rs:366-375` `linked` artık cfg'e göre tek kez tanımlanıyor; uyarı yok |
| 6 | Linux hedefi `cargo check` | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0, uyarı yok |
| 7 | `cargo deny check` | **PASS** | advisories/bans/licenses/sources ok; yalnız **12 duplicate** uyarısı |
| 8 | Test Me v2 | **PASS** | `sable 1.0.0` release binary ile `PASS: 43 checks in 0.1s`, exit 0; geçici klasör kalmadı |
| 9 | Reprodüksiyon — final hash | **PASS (kontrollü ortam)** | `check_reproducible.py --offline` exit 0; iki build de **`a14bdafe0e8c91027d1d92439b012153971ab05b73c665408b04bf32dbb80485`**, **1.379.840 bayt** |
| 10 | Reprodüksiyon — `--bundle-dir` | **PASS** | `check_reproducible.py --offline --bundle-dir target/release-artifacts-v1final` exit 0: `bundle check OK (LF sums, manifest, archive binary/SBOM/manifest)` + iki build byte-identical; bundle `SHA256SUMS`’daki arşiv/SBOM/manifest satırları LF ve doğru |
| 11 | Bundle negatif kapsam testleri | **PASS** | `SHA256SUMS`’tan `sbom.cdx.json` veya `RELEASE_MANIFEST.json` satırı çıkarıldığında `verify_bundle` sırasıyla **“SHA256SUMS is missing: sbom.cdx.json”** / **“...RELEASE_MANIFEST.json”** ile reddetti; manifest alanları/SBOM hash doğrulaması ve arşiv-tek eşleşmesi kodda mevcut |
| 12 | `package_release.py` smoke | **PASS** | `--tag ci --allow-untagged --allow-dirty --binary target/repro-a/release/sable.exe`: exit 0; manifest `binary_sha256=a14bdafe…`, `binary_bytes=1379840`, `warning="Stable Untested - not independently audited; not for production use"`, `working_tree_dirty=false`, `tag_commit_verified=false`; arşiv `a9d86580…`, SBOM `642ae089…`, manifest `28292956…`; bağımsız bundle doğrulaması geçti |
| 13 | `package_release.py` final-tag provası | **PASS** | Ayrı geçici klonda `v1.0.0` annotated tag'i oluşturulup aynı `target/repro-a` binary'si ile paketlendi: exit 0; manifest `tag=v1.0.0`, `tag_commit_verified=true`, `working_tree_dirty=false`, warning Stable Untested; ZIP içeriğinde `RELEASE_NOTES.tr.md` ve `RELEASE_NOTES.en.md` **var**; `SHA256SUMS` 3 satır LF. Geçici klon silindi. Tagsız ana depoda `--tag v1.0.0` → **exit 1** “tag v1.0.0 does not exist” |
| 14 | Tag/version eşlemesi | **PASS** | `v1.0.0` ↔ Cargo `1.0.0`; beta `vB-0.N-beta` eşlemesi korunmuş; final-tag lookup `RELEASE_NOTES_v1.0(.en).md` dosyasını buluyor; final not yoksa (allow-untagged dışında) hata veriyor |
| 15 | SBOM pozitif | **PASS** | Commit'li + yeni üretim bayt-özdeş SHA-256 `642ae089fbb97c4b126b6933ae49462610424e6a5ec2059f5a7ba1d103f53ca7`; kök `sable@1.0.0`, **139 bileşen / 140 node**; yapısal + `--schema target/bom-1.5.schema.json` exit 0, **0 hata** |
| 16 | SBOM negatif fixture'ları | **PASS** | `root-only` (bileşensiz) → exit 1; bozuk JSON → exit 1, kontrollü hata (traceback yok); kökten ulaşılamayan fake bileşen → exit 1, `unreachable components: [...]`; `validate_sbom.py` tip/şekil, boş bileşen reddi ve BFS ulaşılabilirlik kontrolü çalışıyor |
| 17 | Metadata / lock / fuzz / scriptler | **PASS** | Cargo.toml + kök `Cargo.lock` + `fuzz/Cargo.lock` → `1.0.0`; kök + fuzz metadata `--offline --locked` exit 0; fuzz altı bin; yeni paket yok (yalnız `aes`, `aes-gcm`, `argon2` zeroize feature'ları); `py_compile` 5 script exit 0 |
| 18 | Hot-path bellek/format eşdeğerliği | **PASS (test + kod incelemesi)** | `tests/known_answer.rs` deterministik hash'leri geçti; 38/38 test, roundtrip sınır/çok parçalı/imza/tamper/kesme testleri; `decrypt` bozuk ilk parçada çıktı üretmedi, bozuk son parçada doğrulanmış ilk iki parçayı yazıp son parçayı yazmadı (§2) |
| 19 | Bellek hijyeni / Argon2id / AES zeroize | **PASS (belgelenmiş sınırlarla)** | `identity.rs`: `Vec<Block>` + `hash_password_into_with_memory`, başarı/hata öncesi tüm block'lar `zeroize`; `lib.rs` compile-time `aes::Aes256: ZeroizeOnDrop` assert'i derlendi; `aes-gcm`/`argon2` zeroize feature'ları Cargo.lock'ta var; GHASH/Polyval/HKDF/HMAC sınırı belgelerde doğru |
| 20 | `--force` dizin/bağlantı davranışı | **PASS** | `tests/cli.rs` encrypt+decrypt dizin çıktısını sentinel içeriği ve backup yokluğuyla sınıyor; symlink testi OS izin verirse çalışıyor. Bağımsız denemede normal dosyaya symlink ve dangling symlink `--force` ile reddedildi; hedef dosya `KEEP` kaldı; hata mesajı “normal dosya değil”/“persist başarısız” |
| 21 | `persist_noclobber` anahtar yazıcıları | **PASS (bir test notu §3.5)** | `write_identity_file`, `write_public_key_file`, `write_signer_public_file` `persist_noclobber` kullanıyor; roundtrip testi secret/public mevcut dosyanın içeriğini koruduğunu doğruluyor; CLI keygen mevcut yolları reddediyor. `write_signer_public_file` için doğrudan overwrite regresyon testi yok |
| 22 | Performans ham verisi | **PASS** | 14 dosyadan 7'şer baseline/optimize değerlerle medyanlar ve yüzdeler birebir: encrypt +3,5–10,1%; decrypt +33,3–135,3%. `transform_bench` v1.0 binary ile sanity: 1 MiB enc/dec `1505.8/1466.7`, 4 MiB `1755.5/1761.0`, 32 MiB `1730.2/1713.2` MiB/s; ciphertext boyutları raw veriyle aynı. Tek run, kanıt değil; yön makul |
| 23 | CLI uyarısı / help | **PASS** | `sable --help` artık “UYARI: Bu Stable Untested'dır; dışarıdan test edilmemiş veya bağımsız denetlenmemiştir; üretimde kullanmayın.”; `--version` `sable 1.0.0`; BETA ifadesi kalmamış |
| 24 | README(.tr) | **PASS** | v1.0 Stable Untested, formats/APIs frozen, not independently audited/externally tested; V1_RELEASE_CHECKLIST ve performance linkleri, v1.0 release-notes, 38/39, 19 Lab, `a14bdafe…` / 1.379.840 B; lisans seçilmedi açıkça yazılı |
| 25 | CHANGELOG / ROADMAP / güvenlik belgeleri | **PASS (bir kapı-iddiası §3.2)** | CHANGELOG `[v1.0.0]`; ROADMAP v1.0 satırı/Tamamlananlar/performans/güvenlik; SECURITY/ARCHITECTURE/THREAT_MODEL v1.0 başlıkları; `COMPATIBILITY`/`JSON_CONTRACT` “frozen v1.0” dili; `RELEASE_PROCESS` v1.0.0/v1.0.0 release-notes/proses; `TEST_ME` v1.0 Stable Untested; Johnny Bravo önceki adlar korunmuş |
| 26 | v1.0 belge/görsel iddiaları | **FAIL — DÜŞÜK-ORTA (§3.2–§3.4)** | `V1_RELEASE_CHECKLIST` bağımsız doğrulama/link maddelerini nötr bırakmış (iyi), ancak `[x]` manifest/checksum belgelemesi henüz dosyalar yokken; v1.0 roadmap “yayınlandı/released” ve giriş kapısı [x]'leri; test-summary görselleri BETA + yanlış kaynak adı; container rozeti klipsli/tekrarlı |
| 27 | Ana release-notes / indeks | **PASS** | Ana `release-notes/` **40 dosya** = 38 not (19 sürüm × TR/EN) + 2 indeks; indeks **19 satır**; v1.0 TR/EN ve satırı var. Lab **22 dosya** = 20 not + 2 indeks; indeks **10 satır**; v1.0 Lab notu ve satırı var |
| 28 | Görsel varlıkları | **PASS (dosya varlığı)** | `test-summary-v1.0.{en,tr}.png`, `fuzz-targets-v1.0.{en,tr}.png` var/bağlı; fuzz map “Stable Untested · v1.0.0”, altı hedef, `NEW` etiketi yok; EN/TR test-summary sayısal değerleri 38/39, 43, 115, 19/19, 1.379.840 B doğru; container SVG/PNG v1.0’a güncellenmiş — ancak §3.3–§3.4 görsel kusurları açık |
| 29 | Ana link taraması (rapor öncesi) | **FAIL (beklenen)** | **96 `.md`**, 48 tam çift, 96/96 switcher, **1094 göreli bağlantı**, **10 eksik** — hepsi henüz yazılmamış v1.0 raporu: README EN/TR (2), V1_RELEASE_CHECKLIST TR/EN (4), v1.0 TR/EN notları (4) |
| 30 | Bu rapor sonrası ana linkler | **FAIL (düşük-orta, EN raporu bekleniyor)** | **97 `.md`**, 48 tam çift + 1 karşılıksız TR raporu; 1094 bağlantı, kalan **5 eksik**: `README.md:201`, `docs/V1_RELEASE_CHECKLIST.en.md:53`, `docs/V1_RELEASE_CHECKLIST.md:49`, `release-notes/RELEASE_NOTES_v1.0.en.md:84,131` (EN rapor) — EN raporu gelince 98 md/49 tam çift/1095 bağlantı/0 beklenir |
| 31 | GitHub durumu | **PASS (yayın sınırı)** | Ana repoda **18 release** (v0.1–v0.9 + vB-0.1–vB-0.9); 18 gövde güncel TR notlarıyla birebir; vB-0.6–vB-0.9'da 4'er asset var, diğerlerinde 0; v1.0.0 yok. Lab'da vB-0.1–vB-0.9 **9 beta** yayını var; v1.0.0 yok |
| 32 | Lab v1.0 | **PASS** | `sl128` **0.2.2**; **7+12=19/19** test; Python **9/9**; fmt/clippy exit 0; link **78 md / 300 göreli link / 0 eksik**; README(.en) v1.0 Stable Untested, 19 test; Lab kaynak/test diff'i yok; GitHub main `12507be` public/pushed; CI koşusu gözlemlenmedi |

## 2. In-place AEAD / bellek optimizasyonu incelemesi

### 2.1 Encrypt

`src/container.rs:646-...` (`encrypt_inner`): okuma düz metni tek `LockedBuffer`'a yapılıyor; `fill_chunk_aad` tek `aad` Vec'ini `clear()` edip yeniden dolduruyor; AES-256-GCM `encrypt_in_place_detached` aynı kilitli tamponun `buffer[..n]` dilimi üzerinde çalışıyor. Eski ciphertext `Vec`'i kaldırılmış. Çıktı sırası:

1. 5 baytlık `frame` (`ct_len` little-endian 4 B + final flag 1 B),
2. `buffer[..n]` ciphertext,
3. 16 baytlık `tag`.

Eski kod `ciphertext` içine önce ciphertext'i koyup sonuna tag ekliyor, ardından `ct_len||flag||ciphertext+tag` yazıyordu; yeni yazım byte sırası ve toplam uzunluk bakımından aynıdır. Sign hasher eski `frame + ciphertext+tag` yerine `frame + ciphertext + tag` sırasıyla aynı baytları alıyor. Nonce (`chunk_nonce(prefix,counter)`), AAD alanı (`header || domain || counter BE || final`), tag boyutu ve sayaç artışı değişmemiş. `ct_len = n + TAG_LEN`; n ≤ 64 KiB olduğundan u32 taşması yok. `LockedBuffer` Drop eski/new yolda tüm payload'ı zeroize ediyor; writer hatası/erken dönüşte de sıfırlama olur.

### 2.2 Decrypt

`src/container.rs:845-985` (`decrypt_with_info`): `plaintext = LockedBuffer::zeroed(CHUNK_SIZE)` bir kez ayrılıyor; her parçada `plaintext_len = ct_len - TAG_LEN` doğrulanıyor (ct_len `[TAG_LEN, CHUNK_SIZE+TAG_LEN]`), ciphertext doğrudan `plaintext[..plaintext_len]` içine `read_exact` ile okunuyor; 16 B tag ayrı `tag_storage` dizisine okunuyor; sign hasher`frame + ciphertext + tag` sırasıyla güncelleniyor; `decrypt_in_place_detached` aynı buffer üzerinde çalışıyor; başarıda `output.write_all(message)` yapılıyor. Tag ayrı okunup aynı sırayla yazıldığı için eski `ciphertext.split_at_mut(tag_start)` davranışı ve GCM AAD/nonce/transcript eşdeğerliği korunmuş.

Kanıt: 38/38 test (deterministik `known_answer` sabitleri dâhil) geçti; roundtrip testleri kısa/büyük parça, çok parçalı, imzalı/imzasız, bozuk ilk/son parça, truncation ve signature/footer hatalarını kapsıyor. `tests/roundtrip.rs:216-245` yeni `out` uzunluk kontrolleri:

- ilk parça bozulunca `out.is_empty()` — doğrulanmamış ilk parça **hiç yazılmıyor**;
- son parça tag'i bozulunca `out.len() == 2*chunk` ve ilk iki parçanın plaintext'i — doğrulanmış önceki parçalar yazılmış, bozuk son parça yazılmamış;
- başarısız decrypt sonrası aynı identity ile normal çözüm yeniden başarıyor (buffer reuse state kirlenmiyor).

Bu davranış belgeyle tutarlı: kütüphane API'si doğrulanmış parçaları akış sırasında output'a yazabilir; CLI çıktıyı geçici dosyada tutup yalnız başarıda hedefe taşır. In-place decrypt başarısızlığında `plaintext` `LockedBuffer` Drop ile tümü sıfırlanır; ayrıca doğrulanmamış parça için `write_all` çağrılmaz. `decrypt`'in bozuk son parça/eksik footer durumunda önceki doğrulanmış parçaları yazması yeni değil, mevcut sözleşmedir; CLI bu nedenle güvenlidir.

### 2.3 `verify_signature` ve `fill_chunk_aad`

`fill_chunk_aad` yalnız `aad.clear()` edip aynı Vec'i dolduruyor; her parçada önceki AAD kalıntısı yok (clear + tüm alanlar aynı sırayla yazılıyor). `verify_signature` `vec![0u8; max_ct_len]` tamponunu bir kez ayırıyor, `current = &mut ciphertext[..ct_len]` dilimine okuyor; hasher eski `frame + ciphertext` sırasıyla aynı byte'ları alıyor. Footer doğrulaması, `extra` EOF kontrolü ve hata sıralaması değişmemiş. `decrypt`'in yeni buffer re-use'u, imza hesabının tag'i ciphertext'e eklenmiş sırasıyla doğru tutulmasını sağlıyor; KAT hash'leri bunu doğruluyor.

## 3. Bulgular (önem sırasıyla)

### 3.1 KAPANDI — Linux/Unix CI clippy bulgusu (`730e9ac` → `ea3e0b7`)

`730e9ac`de `tests/cli.rs:366` `let mut linked = false;` Unix'te `linked = true` ile okunmadan eziliyordu; `cargo clippy --all-targets --target x86_64-unknown-linux-gnu --offline -- -D warnings` **exit 101** ve `unused_assignments` hatası veriyordu. `ea3e0b7` yalnız `tests/cli.rs` içinde `linked`'i `#[cfg(unix)] let linked = { symlink...; true };`, `#[cfg(windows)] let linked = ...is_ok();`, `#[cfg(not(any(unix,windows)))] let linked = false;` olarak cfg'e göre tek kez tanımlıyor. Aynı Linux clippy komutu şimdi **exit 0**, uyarı yok; Windows `build.ps1 test` yeniden **38/38**, fmt temiz. `ea3e0b7` diff'i yalnız bu 1 dosya; binary/repro hash değişmedi. **Bulgu kapandı.**

### 3.2 DÜŞÜK-ORTA — v1.0 giriş kapısı belgeleri henüz yapılmamış doğrulama/yayın adımlarını tamamlanmış gösteriyor

`docs/V1_RELEASE_CHECKLIST.md` ve `.en.md` bağımsız doğrulama/link maddelerini nötr yapmış (bu iyi), ancak aşağıdaki ifadeler hâlâ gerçek durumu aşıyor:

- `docs/ROADMAP_v1.0_STABLE_UNTESTED.md:7` / `.en.md:7`: **“v1.0 Stable Untested yayınlandı / released”**. Bu denetim anında `v1.0.0` tag/release'i yoktur (GitHub'da 18 release, en yeni vB-0.9-beta; v1.0 yok). Doğru ifade “sürüm adayı; yayın adımında etiketlenecek” olmalıdır.
- `docs/ROADMAP_v1.0_STABLE_UNTESTED.md:33-56` / `.en.md:35-58` giriş kapısındaki **tüm maddeler `[x]`** — bunların arasında “Bağımsız doğrulama raporu ... sürüm notlarında” ve “göreli bağlantılar 0 eksik” de var. Baseline'da v1.0 raporu yoktu ve link taraması **10 eksik** veriyordu (bu TR rapor sonrası EN için 5 eksik); dolayısıyla `[x]` doğru değil. Yayın başlığı/gövdesi de henüz oluşturulmamışken `[x]` işaretli. Bu kapı koşulları `[ ]` veya “yayın adımında doğrulanacak” nötr metne çevrilmeli.
- `docs/V1_RELEASE_CHECKLIST.md:64-65` / `.en.md:69-70`: `[x]` “binary/arşiv/SBOM/manifest SHA-256 değerleri `RELEASE_MANIFEST.json` ve `SHA256SUMS` ile belgeli.” Bu iki dosya commit'te **yoktur** (`git ls-files` eşleşmesi yok); yalnız yayın adımında `package_release.py` ile üretilir. İfade yayın gününe/koşullu hâle getirilmelidir; bugün yalnız binary hash/boyut release notlarında belgeli.

Checklist'in §4/§5 yayın günü adımları numaralı/gelecek zamanlıdır ve “yapıldı” demiyor — bu yön dürüsttür; sorun ROADMAP_v1.0'daki `[x]` kapı/“released” dili ve README/V1 checklist'in manifest maddesidir. v1.0 otomatik değil / güvenlik onayı değil / lisans yok sınırları belgelerde açık ve doğrudur.

### 3.3 DÜŞÜK-ORTA — v1.0 test-summary görselleri hâlâ “BETA” diyor ve yanlış sürüm-notu dosya adına bağlanıyor

`docs/assets/test-summary-v1.0.en.png` ve `.tr.png` üst sağ rozeti **“BETA · unaudited” / “BETA · denetlenmedi”**, alt koyu bant da **“BETA · not independently audited · not for production” / “BETA · bağımsız denetim yok...”** diyor. Oysa başlık “Sable v1.0 Stable Untested” ve proje adı Stable Untested'dır; BETA etiketi vB-0.9'dan kalmadır. Görselin alt kaynak satırı da `release-notes/RELEASE_NOTES_v1.0-beta.en.md` / `...v1.0-beta.md` yazıyor; gerçek dosyalar `release-notes/RELEASE_NOTES_v1.0.en.md` / `...v1.0.md` (bu adda dosya yok). Sayısal değerler (38/39, 43, 115, 19/19, 1,379,840 B) doğru; yalnız BETA etiketi ve kaynak yol/adı hatalı. Görsellerin `Stable Untested` rozetine güncellenmesi ve kaynak adının düzeltilmesi gerekir.

### 3.4 DÜŞÜK — Container SVG/PNG rozeti taşmış ve “v1.0 Stable Untested (Stable Untested)” tekrarı var

`docs/assets/sable-container-v2.en.svg:8,69` ve `.tr.svg:8,69` (PNG'lere de yansıyor) “**v1.0 Stable Untested (Stable Untested)**” ifadesini taşıyor: parantez içi takma ad yok, aynı ifade iki kez yazılmış. EN PNG'de üst sağ rozet uzun metin nedeniyle **kırpılmış**: görünen `rrent: v1.0 Stable Untested (Stable Untested) · 21 Dec 202…`; PNG'de rozet kenarlarından taşıp kesiliyor. Doğru görsel metin yalnız `v1.0 Stable Untested` olmalı (nickname parçası çıkarılmalı) ve rozet sığmalıdır. İşlevsel/format hatası değil, düşük önemli görsel kusurdur.

### 3.5 DÜŞÜK — `write_signer_public_file` için doğrudan no-clobber testi yok

`tests/roundtrip.rs` `write_identity_file` ve `write_public_key_file` için mevcut dosyayı koruma testlerini içeriyor; `write_signer_public_file` aynı `persist_noclobber` yolunu kullanıyor olsa da doğrudan “mevcut `.sigpub` üzerine yazmaz” regresyon testi testlerde görünmüyor. Kod incelemesi doğru; CLI keygen mevcut yolları reddediyor. Düşük test kapsamı notudur; istenirse roundtrip testine üçüncü writer için tek assert eklenebilir.

## 4. Release/paket/SBOM/repro kapıları — doğrulananlar

- **Paketleme:** binary tek okuma (`binary.read_bytes()`), arşiv `io.BytesIO` içinde kurulup yazılan `archive_data`'dan hash alınıyor; manifest binary/SBOM hash'leri aynı okunan baytlardan; `SHA256SUMS` LF/ASCII. Tüm hash'ler bağımsız Python + `sha256sum` mantığıyla doğrulandı; Windows'ta `sha256sum` yok, `hashlib`/PowerShell kullanıldı. `--tag ci --allow-untagged --allow-dirty` smoke exit 0; final tag provası exit 0 ve notes iki dosya da arşivde.
- **Bundle:** `check_reproducible.py --offline --bundle-dir target/release-artifacts-v1final` exit 0; paket arşivi manifestteki `tag`/`target` ile seçiliyor, üç SHA satırı zorunlu, manifest alanları (tag,target,cargo_version,git_commit,warning), binary hash/size ve SBOM hash doğrulanıyor, arşiv binary/SBOM/manifest bayt-eşitliği kontrol ediliyor. Eski zip'lerin bulunduğu dizinde manifestteki archive adı seçildiği için karışmıyor; missing-SBOM/missing-manifest SHA satırları reddedildi. **Düzeltilmiş haliyle bu kapı iyi.**
- **SBOM:** pozitif root 1.0.0 139/140 + şema 0 hata; root-only/malformed/unreachable negative'leri exit 1. Yapısal validator'ın BFS ulaşılabilirlik/tip/boş bileşen mantığı çalışıyor.
- **Reprodüksiyon:** final iki build `a14bdafe0e8c91027d1d92439b012153971ab05b73c665408b04bf32dbb80485`, 1.379.840 B; tüm docs (README, release notes, V1 checklist, ROADMAP, visuals) bu hash/boyutu gösteriyor. `5f8b6cd` hash'i `87cb…`/1.379.328 B yalnız drift notunda tarihsel; final baseline'da kalmamış.
- **Test Me v2:** final release binary ile 43 checks PASS; warning/about `Stable Untested`; CLI help/`--version` doğru.

## 5. Performans ve bellek değerlendirmesi

- Ham veri `docs/research/data/v1.0-perf/round{1..7}-{baseline,optimized}.txt`: her boyut için 7 baseline + 7 optimize değer var. Medianlar ve yüzdeler tabloyla birebir doğrulandı: 1 MiB enc `1445.6→1591.8` (+10.1%), dec `1186.4→1582.0` (+33.3%); 4 MiB enc `1747.3→1865.7` (+6.8%), dec `786.1→1849.8` (+135.3%); 16 MiB enc `1744.9→1805.7` (+3.5%), dec `1054.7→1802.7` (+70.9%); 32 MiB enc `1749.0→1815.6` (+3.8%), dec `1151.7→1806.5` (+56.9%). Baseline decrypt'in 4 MiB medyanı `786.1` (diğer değerler 750–1325 aralığında) dalgalanıyor; not bunu ve gürültüyü açıkça yazıyor. 14 raw dosya, baseline `c86adcd`, optimize ikili hash'leri (`3d50301e…`, `65149101…`) notta var; baseline/optimize ikililerini yeniden üretmedim, yalnız ham sayı/medyan ve final binary sanity ölçümü yaptım.
- **Final sanity:** mevcut v1.0 binary ile `transform_bench 1 4 32` tek run: 1 MiB enc/dec `1505.8/1466.7`, 4 MiB `1755.5/1761.0`, 32 MiB `1730.2/1713.2` MiB/s; ciphertext boyutları `1050147/4196883/33566419` raw veriyle aynı. Yön (decrypt ~encrypt hızında, optimize baseline'a göre yüksek) makul; tek run/gürültülü sanity'dir, resmi benchmark değildir.
- **Bellek hijyeni:** Decrypt'te plaintext yalnız `LockedBuffer` içinde, doğrulanan parça output'a yazılıyor; başarısız parça yazılmıyor; buffer reuse öncesi/sonrası hatalı yollar Drop'ta tüm payload'ı zeroize ediyor. Argon2id `Vec<Block>` başarı/hata öncesi sıfırlanıyor; AES round key `ZeroizeOnDrop` compile-time assert'i gerçekten derleniyor; GHASH/Polyval/HKDF/HMAC ve bağımlılık kopyaları için garanti verilmediği SECURITY/README/THREAT_MODEL'de doğru yazılı. Uzun ömürlü anahtarlar/Argon2id çalışma belleği `LockedBuffer` değil, bu sınırlar belgeli.

## 6. Kalan riskler ve yayın öncesi notlar

1. **Belge dürüstlüğü:** §3.2'deki `ROADMAP_v1.0` “released”/`[x]` kapılar ve V1 checklist manifest/checksum `[x]`'i yayın/rapor/EN çeviri gerçekleşmeden kapatılmamalı.
2. **Görseller:** §3.3 test-summary BETA etiketi + yanlış release-note dosya adı; §3.4 container rozeti kırpma/duplicate “(Stable Untested)”. Yayın görselleri bunlarla yayımlanmamalı.
3. **Yayın sınırı:** v1.0.0 tag/release/asset yükleme henüz yok; CI koşuları burada gözlemlenemedi (730e9ac Linux clippy bulgusu ea3e0b7'de kapandı); `v1.0` entry gate ve `stable` etiketi bağımsız dış test/denetim değildir. Lisans seçilmemiştir (`LICENSE` yok, `publish=false`); ticari/kamu kullanımı için açık risk.
4. **Değişmeyen riskler:** dış bağımsız güvenlik incelemesi yok; uzun/çoklu ortam fuzz, SMT/formel doğrulama, kapsamlı yan kanal/ölçüm ve maskeleme yok; kod imzası/imzalı checksum/SLSA provenance yok; yalnız Windows x86_64 GNU artefaktı; GHASH/Polyval, HKDF/HMAC iç durumu ve bağımlılık kopyaları wipe garanti dışı; Argon2id/performans tek makine; `verify` yalnız imza transkriptini doğrular; Lab `sl128` deneysel araştırma kodu, güvenlik iddiası yok. Action SHA pinleri (17/17) ve cargo-fuzz 0.13.2 pini vB-0.9'da doğrulanmıştı ve bu baseline'da korunuyor.

**Sonuç:** `ea3e0b7` final adayında hot-path in-place AEAD’si, KAT/testler ve bellek hijyeni açısından doğru; 38/38 Windows testi, doc 1/1, Windows ve Linux hedefi clippy `-D warnings` / fmt, `cargo deny` (12 duplicate), Test Me v2 43, SBOM `642ae089…` 139/140 + şema 0 hata, final repro `a14bdafe…` / 1.379.840 B, bundle doğrulaması ve Lab 19/19 geçti. Önceki `730e9ac` Linux clippy bulgusu `ea3e0b7`'de kapandı (Linux clippy exit 0, uyarı yok). Kalan bulgular düşük-orta belge/görseldir: v1.0 roadmap/kapı işaretlerinin yayından önce tamamlanmış gösterilmesi, test-summary görsellerinde BETA etiketi ve yanlış `RELEASE_NOTES_v1.0-beta*.md` kaynağı, container rozetinin `(Stable Untested)` tekrarı/kırpılması. Kritik veya yüksek önemli başka bir kod/kriptografik güvenlik hatası bulmadım; bu rapor bir dış denetim değildir.

---

## Addendum — düzeltme doğrulaması (2026-12-21, 16:05 +03:00)

**Durum:** `HEAD` hâlâ `ea3e0b7`; aşağıdaki düzeltmeler commit edilmemiş çalışma ağacında (docs/görseller ve `src/signing.rs` test modülü). Bu addendum'da yalnızca bu rapor dosyası değiştirildi. EN v1.0 raporu 16:06'da geldi; TR raporda EN switcher var.

| Önceki bulgu | Son hâlin doğrulaması | Sonuç |
|---|---|---|
| §3.2 `ROADMAP_v1.0` “yayınlandı/released” diyordu ve giriş kapısı maddeleri `[x]` idi | `docs/ROADMAP_v1.0_STABLE_UNTESTED.md:7` / `.en.md:7` artık **“sürüm adayı / release candidate”** diyor; yayın günü adımlarına atıf var. **Ancak** aynı dosyanın §2 giriş kapısı `docs/ROADMAP_v1.0_STABLE_UNTESTED.md:33-56` / `.en.md:35-58` hâlâ tümüyle `[x]`; bağımsız doğrulama raporu, 0 eksik link ve release başlığı/gövdesi gibi henüz yayınlanmamış maddeler de işaretli. Bu yönü **kısmen açık**; yayın adımına kadar `[ ]`/nötr olmalı. | **KISMEN** |
| §3.2 `V1_RELEASE_CHECKLIST` SHA-256/manifest/checksum `[x]` maddesi | `docs/V1_RELEASE_CHECKLIST.md:64-67` / `.en.md:69-72`: `[x]` kaldırılmış; yeni madde “kontrollü tekrarlanabilir derleme geçti; arşiv/SBOM/manifest SHA-256 değerleri **yayın günü** `RELEASE_MANIFEST.json` ve `SHA256SUMS` ile belgelenir.” | **PASS** |
| §3.3 test-summary görselleri BETA diyor ve yanlış kaynak adı veriyordu | `docs/assets/test-summary-v1.0.en.png` / `.tr.png` yeniden üretilmiş: üst rozet **Stable Untested**; alt bant **Stable Untested · not independently audited · not for production** / **Stable Untested · bağımsız denetim yok · üretim için değil**; alt kaynak **`RELEASE_NOTES_v1.0.en.md` / `RELEASE_NOTES_v1.0.md`** (artık `-beta` yok). İki PNG'yi de açıp doğruladım; sayısal değerler (38/39, 43, 115, 19/19, 1.379.840 B) korunmuş. | **PASS** |
| §3.4 container rozeti `(Stable Untested)` tekrarı/kırpılması | `docs/assets/sable-container-v2.en.svg:8,69` / `.tr.svg:8,69` artık yalnız **`v1.0 Stable Untested`**; EN ve TR PNG'leri yeniden üretilmiş. İki PNG'yi de açtım: rozet tam sığıyor, kırpma yok, alt bilgi doğru. | **PASS** |
| §3.5 `write_signer_public_file` doğrudan overwrite testi yoktu | `src/signing.rs:375-384` mevcut test içinde `.sigpub` için `write_signer_public_file(&path, &public).unwrap()` + ikinci çağrının `Err(Error::Io(_))` ve dosya baytlarının değişmemesi assert'leri eklendi; `build.ps1 test --offline --locked --quiet` yeniden **38/38**, native clippy `-DenyWarnings` ve fmt exit 0. Test-only değişiklik; release binary/repro hash'i değişmedi. | **PASS** |

**Ek doğrulama:** `check_reproducible.py --offline` bu son test-only değişiklikten sonra yeniden exit 0; iki build de **`a14bdafe0e8c91027d1d92439b012153971ab05b73c665408b04bf32dbb80485`**, **1.379.840 bayt** (değişmedi). Test Me v2 daha önceki final binary ile 43 checks PASS; SBOM/bundle/pin/performans sonuçları geçerli. 

**Bağlantı durumu:** EN v1.0 raporu geldi (16:06); TR raporda EN switcher var. Güncel tarama: **98 `.md`**, **49 tam çift**, **1096 göreli bağlantı**, **0 eksik**. Önceki EN rapor eksiklikleri (6 link) kapandı; yeni kırık bağlantı yok.

**Kalan durum:** Görsel bulgular, V1 checklist SHA-256 maddesi ve imza yazıcı testi kapandı. `ROADMAP_v1.0` başlığı düzeltildi fakat §2 giriş kapısının tamamı hâlâ `[x]` (yukarıda KISMEN); bu, yayın/EN rapor öncesi tek kalan düşük-orta belge tutarsızlığıdır. Gerçek v1.0.0 tag/release/asset yüklemesi ve CI koşusu yayın adımında bekliyor; lisans, dış bağımsız test/denetim, uzun fuzz/SMT/yan kanal, kod imzası/SLSA yok riskleri değişmedi.
