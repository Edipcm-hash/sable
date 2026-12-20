# Sable v0.8.0-alpha.1 — Bağımsız Doğrulama Raporu (v0.8 turu)

> **Türkçe** | [English](independent-verification-v0.8.en.md)

- **Tarih:** 2026-12-20, 15:41–15:47 (+03:00)
- **Dal / commit:** `main`; `HEAD = b45dc367604a49ff9f6a892af45578ec19c7590c` (`release: Sable v0.7.0-alpha.1 (Steven Universe) - inspect --json and release nicknames`). v0.8 değişiklikleri commit edilmemiş çalışma ağacında.
- **Durum:** 20 izlenen dosya değişmiş; yeni: `RELEASE_NOTES_v0.8.0-alpha.1.{md,en.md}`. `src/container.rs` yeni `verify_signature`; `src/main.rs` yeni `verify` komutu; `tests/cli.rs` ve `tests/signing.rs` doğrulama assertion'ları; `Cargo.toml`/`Cargo.lock`/`fuzz/Cargo.lock` yalnız sürüm; `sbom.cdx.json` ve belgeler sürüm 0.8 / Jake the Dog için güncellenmiş. Yeni bağımlılık yok.
- **Yöntem:** Salt okuma, kod/veri incelemesi, test/lint, SBOM'un iki kez geçici dosyaya üretimi, iki gerçek release derlemesi, GitHub releases API'sinden başlık/gövde kontrolü. Yalnızca bu rapor oluşturuldu; build çıktıları `target/` altındadır, geçici SBOM dosyaları silindi. Testlerin geçmesi güvenlik kanıtı değildir.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Dal/commit ve çalışma ağacı tespiti | PASS | `main`, `b45dc36`, v0.8 değişiklikleri commit'siz |
| 2 | Kök testleri (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 11 birim + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **35/35**, exit 0 |
| 3 | Kök clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Lab testleri + clippy + fmt | **PASS** | 7 kütüphane + 7 entegrasyon = **14/14**; clippy `-D warnings` exit 0; fmt exit 0 |
| 5 | Linux hedefine derleme | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 6 | `cargo deny check` | **PASS** | cargo-deny 0.22.3: `advisories ok, bans ok, licenses ok, sources ok`; yalnız 12 `duplicate` uyarısı |
| 7 | `verify_signature` v2 kapsamı | **PASS** | `src/container.rs:957-1024`: yalnız v2; `SIGNATURE_DOMAIN || header.raw || her frame (5 B + ciphertext) || footer_prefix` encrypt/decrypt ile aynı; Ed25519 + ML-DSA-65 ikisi de `verify_digest` ile doğrulanıyor (§2) |
| 8 | v1 / bozuk / kesik / fazla veri davranışı | **PASS** (test kapsamı notu var) | Geçerli v1 başlık → `Error::Signature`; geçersiz çerçeve/uzunluk/bayrak/kesme/footer → `Format` veya `Unsupported`; footer sonrası ek bayt → `Format`; kod decrypt ile aynı kontrolleri yapıyor (§2.2) |
| 9 | Şifre çözme/CEK/plaintext kullanımı | **PASS** | `verify_signature` yalnız `Header::read_from`, çerçeve/başlık okuma, SHA-512 ve imza doğrulaması yapıyor; AES-GCM/CEK/HKDF/parola/alıcı çözme çağrısı yok. Bellek her parçada ≤ 65.552 bayt ciphertext + birkaç sabit buffer; toplam girdi streaming |
| 10 | İmza doğrulamasının atlanması | **PASS** | Branch yok: v2 için zorunlu footer okunur, `public.verify_digest(...)?` her iki imza için çağrılır; sonuç `?` ile döner, yalnız başarıda `Ok(public)`. `verify_digest` Ed25519 `verify_strict` ardından ML-DSA-65 `verify` başarısını şart koşar |
| 11 | v2 imzası geçerli fakat AEAD geçersiz | **PASS (doğal davranış; belge netliği notu)** | `verify` AEAD etiketi/alıcı çözülebilirliğini kontrol etmez; bilinmeyen alıcı anahtarı veya imzalayanın geçerli imzaladığı AEAD-geçersiz bir gövde de imza doğrulamasından geçer. Belgeler "şifre çözmez/alıcı anahtarı istemez" diyor; AEAD geçerliliğinin garanti edilmediğini açıkça yazmak iyileştirme olur (§2.3) |
| 12 | `sable verify` akışı / çıktı güvenilirliği | **PASS** | `src/main.rs:667-701`: dosya açılır, `verify_signature` çağrılır; `--from` varsa anahtar okunur ve SHA-256 parmak izi karşılaştırılır; tüm kontroller geçmeden stdout'a başarı satırı yazılmaz. Hata durumunda stdout boş kalır, hata stderr'e gider |
| 13 | `--from` / `read_signer_public_file` hataları | **PASS** | `--from` uyuşmazlığı `imzalayan beklenen anahtar değil`; okuma/çözme hatası `imza açık anahtarı okunamadı (...)`; ikisi de `println!` öncesi `return Err`. Parmak izi karşılaştırması `expected.fingerprint() != signer.fingerprint()` |
| 14 | CLI help/örnek ve yeni bağımlılık | **PASS** | `after_help` artık `sable verify belge.txt.sdr --from alice.sigpub` ve `sable inspect belge.txt.sdr --json` içeriyor; `VerifyArgs` doc'ları doğru. `Cargo.toml`/lock farkı yalnız sürüm; yeni normal/dev bağımlılık yok |
| 15 | Mevcut komut davranışı | **PASS** | `git diff src/main.rs`: yalnız verify import/variant/args/fonksiyonu ve `after_help` örnek satırı eklenmiş; mevcut komut fonksiyonları değişmemiş. `src/container.rs` yalnız `verify_signature` ekliyor; decrypt/encrypt/inspect gövdeleri aynı |
| 16 | Testler (CLI + signing) | **PASS** (kapsam notu var) | `tests/signing.rs:51,77`: çoklu alıcı, sınır uzunlukları (0,1,1000,65535,65536,65537,131195) için `verify_signature == signer_public`; v1 → `Error::Signature`. `tests/cli.rs:540-...`: geçerli, `--from` eşleşmesi, yanlış imzalayan, unsigned v1, tampered (§4) |
| 17 | Yeni test fonksiyonu / sayaç | **PASS** | Yeni test fonksiyonu eklenmemiş; yalnız mevcut signing/CLI testlerine assertion eklenmiş. Windows **35**, Unix **36**, **11 birim** değişmemiş; 115 ACVP, 14 lab |
| 18 | Sürüm/lock/SBOM | **PASS** | Cargo.toml, kök+fuzz lock → `0.8.0-alpha.1`; iki metadata `--offline --locked` exit 0. SBOM kök `sable@0.8.0-alpha.1`, **139 bileşen / 140 node**, 263 kenar, 0 sarkan, 140/140 erişilebilir, 139/139 lisans; şema **0 hata** |
| 19 | SBOM determinizmi | **PASS** | İki üretim + commit'li dosya bayt-özdeş: SHA-256 `adb80b70a92e59df21242fcd2506d1020910687b24cd9478bd7135fc62c0f639` |
| 20 | Reprodüksiyon | **PASS** | `python scripts/check_reproducible.py --offline` varsayılan ortamda exit 0; iki build de `8f3137819f767f8be6c486408ed1d08226d15b5d29ac0f92f814b51a1574f74e`, **1.363.968 bayt** |
| 21 | Adlandırma ve belge tutarlılığı | **PASS** | v0.8 → **Jake the Dog** (Adventure Time, gerçek/popüler CN karakteri) README/tr, CHANGELOG, ROADMAP, SECURITY/ARCHITECTURE/THREAT_MODEL ve RELEASE_NOTES tr/en'de tutarlı; v0.1–v0.7 adları korunmuş (§5) |
| 22 | GitHub releases | **PASS (v0.8 henüz yayınlanmadı — sınır)** | API'de **7** release (v0.1.0-alpha.1…v0.7.0-alpha.1) var; başlıklar `Sable vX (Karakter) — ALPHA (unaudited)` ve gövdeler yerel TR release notes ile birebir; v0.8 release'i henüz yok |
| 23 | Dil/bağlantılar (rapor öncesi) | **PASS** | 76 `.md` = **38 tam çift**, 76/76 switcher doğru; 482 göreli bağlantıda 4 eksik yalnız TR+EN v0.8 rapor bağlantıları |
| 24 | Bu rapor eklendikten sonra bağlantılar | **FAIL (düşük-orta, yayın öncesi)** | 77 `.md`, 38 tam çift + 1 karşılıksız TR raporu; 482 göreli bağlantı, kalan 2 eksik: `RELEASE_NOTES_v0.8.0-alpha.1.en.md:69,114` → `lab/docs/research/independent-verification-v0.8.en.md` (§5.3) |

**Genel:** `verify_signature` transcript kapsamı ve doğrulama bütünlüğü doğru; v1/bozuk/kesik/fazla veri davranışı decrypt ile tutarlı ve kod incelemesiyle doğrulandı; CLI başarı çıktısı yalnız tüm kontrollerden sonra yazılıyor. Takma adlar, sürüm/lock/SBOM ve reprodüksiyon tutarlı. Kritik veya orta-yüksek kod hatası bulmadım. Kalan işler: EN v0.8 raporunun eklenmesi ve düşük önemli belge/test netleştirmeleri.

## 2. `verify_signature` incelemesi

### 2.1 Transcript ve imza doğrulaması

`src/container.rs:957`: `pub fn verify_signature<R: Read>(input: &mut R) -> Result<SignerPublic>`. `Header::read_from` tüm sabit başlığı, sihir/sürüm/suite/chunk_size/ayrılmış bayt/alıcı sayısını ve alıcı girdilerini doğrular. Hemen ardından sürüm `SIGNED_FORMAT_VERSION` değilse `Error::Signature("v1 imzasız konteynerde doğrulanacak imza yok")` döner.

SHA-512 hasher'a sırasıyla `SIGNATURE_DOMAIN` (`b"sable/v2/signature"`), `header.raw`, her parça için okunan 5 baytlık çerçeve (`ct_len` little-endian u32 + `final_flag`) ve ciphertext, son olarak `read_signature_footer`'ın döndürdüğü `footer_prefix` ekleniyor (`:968-969,1004-1011`). Bu, `encrypt_inner`'ın `sign_hasher` güncellemeleriyle birebir aynıdır (`encrypt`: `ct_len_bytes`, `final_byte`, `ciphertext`, `signature_footer_prefix`). `footer_prefix` sihir, footer sürümü, imza suite'i ve gömülü açık anahtarı içerir. `public.verify_digest(&digest, &signatures.ed25519, &signatures.ml_dsa)?` çağrısı **iki imzayı da** zorunlu kılar: `verify_digest` önce Ed25519 `verify_strict`, sonra ML-DSA-65 `verify` çalıştırır; herhangi biri başarısızsa `Error::Signature` döner. Başarıda `Ok(public)` döner. İmza doğrulamasını atlayan bir `if`, `unwrap_or`, yedek yol veya yalnız bir algoritmayı çağıran yol yok.

v1 başlıkta `Error::Signature`; desteklenmeyen sürüm/suite/chunk_size'da `Header::read_from` `Error::Unsupported`; biçim hatalarında `Error::Format`; G/Ç hatalarında `Error::Io` döner. Bu, release notes §2'deki hata türleriyle uyumludur.

### 2.2 Çerçeve/kesme kontrolleri ve bellek

`verify_signature` decrypt döngüsüyle aynı kuralları uygular: her parça için 5 bayt `read_exact` (EOF → `Format("şifreli gövde beklenmedik şekilde kesilmiş")`); `final_flag > 1` → `Format`; `ct_len < TAG_LEN (16)` veya `ct_len > CHUNK_SIZE + TAG_LEN (65.552)` → `Format`; `!is_final && plaintext_len != 65.536` → `Format`; ciphertext `read_exact` kesilirse `Format("şifreli parça beklenmedik şekilde kesilmiş")`. `is_final` görülünce footer okunur; footer eksik/kesikse `read_signature_footer` `Format("imza alanı eksik veya kesilmiş (v2 imzalı konteyner)")` verir; sihir/sürüm/suite hataları `Format`/`Unsupported`; açık anahtar kodlaması bozuksa `Signature`. Footer doğrulamasından sonra `input.read(&mut extra)` ile bir bayt daha okunur; dönen değer 0 değilse `Format("son parçadan sonra fazladan veri var")`. Bu kontroller `decrypt_with_info`'daki (`:864-940`) kurallarla aynıdır.

`counter` yalnız `u32` taşma koruması için kullanılır: her non-final parçadan sonra `checked_add(1)`, tükenirse `Format("parça sayacı tükendi; dosya çok büyük")`; decrypt/encrypt ile aynı sınır. Toplam dosya boyutu için ayrı bir sabit sınır yoktur; girdi akış olarak okunur. Bellek: parça başına en fazla 65.552 baytlık ciphertext `Vec` + 5 baytlık çerçeve + hasher; tüm dosya belleğe alınmaz. İmza doğrulaması (Ed25519 + ML-DSA-65) yalnız son parçadan sonra bir kez yapılır. Bu, şifre çözmeden doğrulama için beklenen doğrusal iş yüküdür; rastgele/çok büyük dosya disk/CPU tüketimi bakımından şifre çözme ile aynı sınıftadır.

### 2.3 AEAD-geçersiz ama imzası geçerli dosya

`verify_signature` AES-256-GCM etiketini kontrol etmez, alıcı anahtarını çözmez, HKDF/CEK türetmez; yalnız başlık/çerçeve/footer yapısını ve imzayı doğrular. Bu nedenle:

- Bilinmeyen bir alıcı anahtarına şifrelenmiş (sizin çözemeyeceğiniz) ama geçerli imzalanmış bir v2 dosya **doğrulanır** — istenen davranıştır; imza "bu ciphertext'i bu anahtar imzaladı" der, "bu ciphertext'i siz açabilirsiniz" demez.
- İmzalayanın bilinçli olarak geçerli imza attığı, AEAD etiketi bozuk veya biçimsel olarak geçerli olup yanlış anahtarla şifrelenmiş bir gövde de **doğrulanır**. İmza, imzalanan baytların bütünlüğünü kanıtlar; şifrelemenin doğru/çözülebilir olduğunu kanıtlamaz.

Release notes `:37-40` (TR) / `:37-40` (EN) "şifre çözmez, alıcı kimlik dosyası istemez, şifreli içeriği açmaz; footer'daki anahtarın konteyneri imzaladığını kanıtlar" diyor; README `:50-53` / TR `:48-51` da doğrulamanın anahtar sahipliğini kanıtlamadığını belirtiyor. Bu, davranışı yanlış tanımlamıyor; ancak "geçerli imza AEAD geçerliliği/çözülebilirlik anlamına gelmez" cümlesi belgelerde açıkça yok. Düşük önemli belge netleştirmesi olarak eklenmesi önerilir.

## 3. `sable verify` CLI incelemesi

`src/main.rs:145-151` `VerifyArgs { input, from: Option<PathBuf> }`; `:667-701` `cmd_verify`: dosyayı açar (`konteyner açılamadı (...)` hatası), `BufReader` üzerinden `verify_signature` çağırır; hata `gönderen imzası doğrulanamadı: {e}` olarak döner. `--from` varsa `read_signer_public_file` ile beklenen `.sigpub` okunur (hata `imza açık anahtarı okunamadı (...)`); `expected.fingerprint() != signer.fingerprint()` ise `imzalayan beklenen anahtar değil` hatası döner. Tüm bunlar başarı `println!` satırlarından **önce** olduğu için yanlış/eksik `--from`, geçersiz dosya, v1 veya bozuk imzada stdout'a başarı metni yazılmaz; hata ana `CliError` yolundan stderr'e gider. Başarıda stdout: doğrulandı satırı, SHA-256 imza parmak izi, `--from` verilmişse "Beklenen imza anahtarıyla eşleşiyor.", verilmemişse güvenilir kanaldan doğrulama/`--from` uyarısı. Parmak izi karşılaştırması `SignerPublic::fingerprint` (SHA-256) üzerinden yapılır; çakışma pratikte imkânsızdır.

`after_help` (`src/main.rs:43`) verify örneğini ve `inspect --json` örneğini içeriyor; `VerifyArgs` doc'ları input/from'u açıklıyor. Yeni komut `sable verify <dosya> [--from <sigpub>]` release notes ve README ile uyumlu. `src/main.rs` ve `src/container.rs` diffleri mevcut komutların gövdelerine dokunmuyor; yalnız `after_help` örnek metnine verify ve inspect --json satırları eklenmiş (yardım metni değişikliği, davranış değişikliği değil). Yeni normal/dev bağımlılık yoktur; `Cargo.lock`/`fuzz/Cargo.lock` farkı yalnız `sable` sürümüdür.

## 4. Testler

Kök `build.ps1 test --offline --locked --quiet`: 11 birim, 5 ACVP, 4 CLI, 2 robustness, 9 roundtrip, 3 signing, 1 doküman → **35/35** exit 0. Clippy `-DenyWarnings` ve fmt exit 0. Lab 14/14; clippy/fmt exit 0. Linux hedefi `cargo check --all-targets` exit 0. `cargo deny check` exit 0 (yalnız 12 duplicate uyarısı).

`tests/signing.rs`: `signed_roundtrip_boundaries_and_signer_info` içinde sınır uzunlukları listesindeki her container için `verify_signature(&mut &container[..]).unwrap() == signer_public` (`:51`); `unsigned_container_has_no_signer` içinde v1 için `matches!(..., Err(Error::Signature(_)))` (`:77`). Bu, çoklu alıcı (2) ve 0/1/1000/65535/65536/65537/131195 baytlık sınırları kapsar. Yeni test fonksiyonu eklenmemiş; test sayısı değişmemiştir.

`tests/cli.rs` (mevcut `cli_signed_container_verify_from_and_tamper` içine eklenmiş): `verify` (parmak izi + güvenilir kanal uyarısı), `verify --from` (eşleşme), yanlış `--from` anahtarı (stderr `imzalayan beklenen anahtar değil`), unsigned v1 (`imzasız`), tampered imza (`gönderen imzası doğrulanamadı`) — hepsi exit/çıktı assertion'larıyla sınanıyor (`:540,548,635,674,700`). **Kapsam notu:** verify için kesik footer, kesik parça, geçersiz `final_flag`/uzunluk ve footer sonrası fazladan veri senaryoları doğrudan CLI assertion'ı olarak yoktur; bu yollar kod incelemesiyle decrypt ile aynı bulundu, ancak otomatik regresyon için eklenmeleri faydalıdır. Mevcut "kesik footer" CLI testi yalnız `decrypt`'i çalıştırır; release notes `:78-79` / EN `:79-80` "bozuk imza/kesik footer reddi" ifadesi `verify` testleri için bu yönüyle biraz geniştir.

## 5. Sürüm, adlandırma, SBOM ve belgeler

### 5.1 Adlandırma

**Jake the Dog**, *Adventure Time*'ın gerçek ve popüler Cartoon Network karakteridir; diğer sürüm adları (Finn the Human, Samurai Jack, Dexter, Gumball Watterson, Garnet, Ben Tennyson, Steven Universe) korunmuş ve gerçektir. README.md/.tr.md durum satırı, sürüm notu bağlantıları ve Release names tablosu; CHANGELOG/.en `.8` başlığı; ROADMAP/.en durum tablosu + "Tamamlananlar/Completed" başlığı; SECURITY/ARCHITECTURE/THREAT_MODEL güncel sürüm satırları; RELEASE_NOTES v0.8 TR/EN H1'i **v0.8.0-alpha.1 (Jake the Dog)** diyor. Eski v0.1–v0.7 başlıkları/adları değiştirilmemiş; takma adların hayran seçimi olduğu ve Cartoon Network/Warner Bros. Discovery ile ortaklık/onay ima edilmediği README ve v0.8 release notes'ta belirtilmiş. GitHub API'de v0.1.0-alpha.1…v0.7.0-alpha.1 olmak üzere **7 release** var; başlıklar `Sable vX (Karakter) — ALPHA (unaudited)` ve gövdeler yerel Türkçe release notes'la birebir. v0.8 release'i henüz oluşturulmamıştır (bu inceleme sınırıdır; yayın adımında eklenecek).

### 5.2 SBOM, sürüm ve release notes iddiaları

`Cargo.toml:3`, kök `Cargo.lock`, `fuzz/Cargo.lock` → `sable 0.8.0-alpha.1`; iki `cargo metadata --offline --locked` exit 0; lock farkları yalnız sürüm. SBOM: CycloneDX 1.5, kök `pkg:cargo/sable@0.8.0-alpha.1`, **139 bileşen / 140 node**, 263 kenar, 0 sarkan, 140/140 erişilebilir, 139/139 lisans; `serialNumber=urn:uuid:cc1db8d3-df72-5c19-8697-f072d5a541cf`, timestamp yok; resmi `bom-1.5.schema.json` + jsonschema 4.26.0 → **0 hata**. İki üretim + commit'li dosya bayt-özdeş: SHA-256 `adb80b70a92e59df21242fcd2506d1020910687b24cd9478bd7135fc62c0f639`. Yeni normal/dev bağımlılık yoktur.

Release notes iddiaları: 35 Windows / 36 Unix, 11 birim, 115 ACVP, 14 lab, 139/140 SBOM doğrulandı; "mevcut komut davranışı değişmedi" mevcut komut gövdelerinin değişmediği anlamında doğru (yardım örneği metni yeni komut için güncellenmiş); "yeni runtime bağımlılığı yok" doğru; doğrulamanın ne yaptığı/ne yapmadığı, v1 reddi, `--from` sahiplik uyarısı, hata türleri, parmak izi çıktısı ve JSON/inspect çekinceleri (README ve release notes) kod/docs ile uyumlu. §2.3'teki AEAD-geçersizlik netliği dışında belge iddiası yanlış değil.

### 5.3 Bağlantılar

İnceleme başında 76 `.md` = **38 tam çift**, 76/76 switcher doğru; 482 göreli bağlantıda 4 eksik vardı: `RELEASE_NOTES_v0.8.0-alpha.1.md:68,112` → TR rapor ve `RELEASE_NOTES_v0.8.0-alpha.1.en.md:69,114` → EN rapor. Bu TR raporu oluşturulunca TR hedefleri çözülür. **Son durum: 77 `.md`, 38 tam çift + 1 karşılıksız TR raporu, 482 göreli bağlantı, 2 eksik** — `RELEASE_NOTES_v0.8.0-alpha.1.en.md:69,114` içindeki `lab/docs/research/independent-verification-v0.8.en.md` yok. EN karşılık (dil değiştiricisiyle) eklenmeli, ardından bu TR rapora İngilizce switcher konmalıdır (**78 `.md` / 39 çift**). Yanlış dile giden gerçek bağlantı yoktur; otomatik taramada kalan adaylar sürüm notlarındaki kasıtlı iki dilli bağlantı listeleridir.

## 6. Reprodüksiyon

`python scripts/check_reproducible.py --offline` varsayılan ortamda (script Windows'ta `pwsh -NoProfile -File scripts/build.ps1` kullanıyor) **exit 0** (26 s):

```text
target\repro-a\release\sable.exe  sha256=8f3137819f767f8be6c486408ed1d08226d15b5d29ac0f92f814b51a1574f74e  bytes=1363968
target\repro-b\release\sable.exe  sha256=8f3137819f767f8be6c486408ed1d08226d15b5d29ac0f92f814b51a1574f74e  bytes=1363968
reproducibility check OK: two release builds are byte-identical
```

Hash v0.7'den farklı (`8f3137…`, 1.363.968 bayt) — `src/container.rs`/`src/main.rs` değiştiği için beklenen. İki build bayt-özdeş. Kontrol aynı makine/araç zinciriyle sınırlıdır; CI `reproducible` işi bu ortamda çalıştırılmadı; uzun fuzz/SMT yapılmadı.

## 7. Bulgular (önem sırasıyla)

1. **[Düşük-orta — yayın öncesi] EN v0.8 doğrulama raporu eksik.** `RELEASE_NOTES_v0.8.0-alpha.1.en.md:69,114` → `lab/docs/research/independent-verification-v0.8.en.md` kırık; son durum 77 `.md`, 38 tam çift + 1 karşılıksız TR raporu, 482 göreli bağlantı, 2 eksik. EN rapor switcher'la eklenmeli, sonra TR rapora EN switcher konmalı (78 `.md`/39 çift).
2. **[Düşük — belge netliği] AEAD-geçersiz ama imzası geçerli dosyanın verify'dan geçebileceği açıkça yazılmıyor.** `src/container.rs:957-1024` AES-GCM/CEK/alıcı çözme yapmaz; bilinmeyen alıcı anahtarına şifrelenmiş veya imzalayanın geçerli imzayla imzaladığı AEAD-geçersiz gövde de doğrulanır. Release notes `:37-40` ve README `:50-53` "şifre çözmez / alıcı anahtarı istemez / anahtarın konteyneri imzaladığını kanıtlar" diyerek doğru çerçeveyi veriyor; "geçerli imza AEAD geçerliliği veya çözülebilirlik anlamına gelmez" cümlesi eklenmeli. Kod hatası değil, doğal ve doğru tasarım davranışıdır.
3. **[Düşük — test kapsamı] Verify'ın bozuk/kesik çerçeve ve fazladan veri reddi doğrudan test edilmiyor.** CLI testleri verify için yalnız geçerli imza, `--from` eşleşmesi/uyuşmazlığı, v1 ve tampered imzayı kapsıyor; tampered dosya imza bozulmasıdır, kesik footer/parça/geçersiz `final_flag`/uzunluk/fazla bayt değildir. Bu yollar kod incelemesiyle decrypt ile aynı bulundu (`src/container.rs:977-1014`), ancak regresyon testleri eklenmeli; release notes'taki "kesik footer reddi" test eklendi izlenimi bu yönüyle geniştir.
4. **[Düşük — bakım riski] Transcript oluşturma mantığı `encrypt_inner`, `decrypt_with_info` ve `verify_signature` içinde ayrı ayrı yazılmış.** Şu an üçü aynı byte sırasını kullanıyor (kod karşılaştırmasıyla doğrulandı), ancak gelecekte biçim değişirse birinin güncellenmemesi imza doğrulamasını sessizce kırabilir; ortak bir transcript helper'ına çıkarılması önerilir.

**Kalan riskler:** ALPHA ve bağımsız denetim yok; `verify_signature` yalnız imza/footer biçimini doğrular, AEAD/çözülebilirlik/anahtar sahipliği/tazelik/iptal sağlamaz; `--from` olmadan imzalayan anahtarın sahibi kanıtlanmaz; v0.8 GitHub release'i henüz yayınlanmadı (7 release v0.1–v0.7 doğrulandı); EN v0.8 raporu bekleniyor. Reprodüksiyon kontrollü aynı ortam kontrolüdür; CI koşuları burada gözlemlenmedi; kapsamlı fuzz/SMT/yan kanal çalışması yok; testlerin/ACVP'nin/SBOM'un geçmesi güvenlik kanıtı değildir.

**Sonuç:** v0.8'in odağı olan şifre çözmeden imza doğrulama doğru kurgulanmış: transcript encrypt/decrypt ile aynı, iki imza da zorunlu, v1 reddi ve bozuk çerçeve kontrolleri decrypt ile tutarlı, plaintext/CEK kullanılmıyor, CLI başarıyı ancak tüm doğrulamalardan sonra yazıyor. Adlandırma, sürüm/lock/SBOM, belge sayaçları ve iki release derlemesinin bayt-özdeşliği doğrulandı. Kritik veya orta-yüksek önemli kod hatası yoktur; kalanlar yukarıdaki düşük önemli belge/test/bakım notları ve EN raporudur.

---

## Addendum — düzeltme doğrulaması (2026-12-20, 15:46–15:47 +03:00)

**Durum:** `main`, `HEAD = b45dc36`; düzeltmeler commit edilmemiş çalışma ağacında. Bu addendum'da yalnızca bu rapor dosyası değiştirildi. Yukarıdaki ilk-tur bölümleri ilk inceleme anını kaydeder; güncel durum aşağıdaki gibidir.

| Önceki bulgu | Son hâlin doğrulaması | Sonuç |
|---|---|---|
| §7.2 AEAD-geçersiz/çözülemeyen dosyanın da doğrulanabileceği açıkça yazılmıyordu | `README.md:54-55` ve `README.tr.md:52-54`: "Geçerli bir imza, AEAD etiketinin geçerli veya içeriğin çözülebilir olduğu anlamına gelmez; verify yalnızca imza transcript'ini kontrol eder." Aynı cümle `RELEASE_NOTES_v0.8.0-alpha.1.md:41-42` ve `.en.md:41-42`'de de var. Davranış değişmedi: `verify_signature` yalnız imza transcript'ini kontrol ediyor; AEAD/alıcı çözme yapmıyor. | **PASS** |
| §7.4 Transcript başlangıcı üç yerde ayrı yazılıyordu | `src/container.rs:125-131` yeni `new_signature_hasher(header_raw: &[u8]) -> Sha512` (`SIGNATURE_DOMAIN` + `header_raw`). Kullanım: `:631` `encrypt_inner`, `:863` `decrypt_with_info`, `:968` `verify_signature`. `SIGNATURE_DOMAIN` artık yalnız yardımcı içinde güncelleniyor (`:129`); üç yol da aynı başlangıç hasher'ını kullanıyor. Transcript byte sırası değişmemiş; testler ve release derlemesi bunu doğruluyor. | **PASS** |
| §7.3 Verify için kesik footer/parça, fazladan veri, geçersiz bayrak/uzunluk doğrudan test edilmiyordu | `tests/cli.rs` mevcut `cli_signed_container_verify_from_and_tamper` içine eklendi: kesik footer (`verify` → "gönderen imzası doğrulanamadı"), footer sonrası 1 bayt ("fazladan veri"), ilk parça uzunluğu 0 ("uzunluğu geçersiz"), `final_flag=2` ("son-parça bayrağı geçersiz"), ilk parçanın gövdesi 8 bayta kesilmiş ("şifreli parça"). Dördü de gerçek `sable verify` sürecini çalıştırıp hata mesajını/stderr'i kontrol ediyor. Yeni test fonksiyonu eklenmemiş; CLI'da dört test fonksiyonu kaldı, toplam **35/36** ve **11 birim** değişmedi. | **PASS** |

**Yeniden çalıştırma:** `.\scripts\build.ps1 test --offline --locked --quiet` → 11 birim + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **35/35**, exit 0; clippy `-DenyWarnings` exit 0; `cargo fmt --check` exit 0. Yeni testlerin tamamı geçti. Release notes/README sayaçları (35/36, 11 birim, 115 ACVP, 14 lab, 139/140 SBOM) değişmemiş ve tutarlı.

**Bağlantı durumu:** TR rapora İngilizce dil değiştiricisi eklenmiş → dil değiştiricileri **77/77** doğru. İnceleme anında (15:46:37) `independent-verification-v0.8.en.md` henüz oluşmamıştı; bu nedenle 77 `.md`'de 483 göreli bağlantının **3'ü eksik**: `RELEASE_NOTES_v0.8.0-alpha.1.en.md:69,114` (EN rapor bağlantıları) ve TR raporun İngilizce switcher'ı. EN rapor eklendiğinde bu üç bağlantı da çözülür; beklenen son durum **78 `.md` / 39 tam çift / 484 göreli bağlantı / 0 eksik**. Bu, ilk turdaki "EN raporu bekleniyor" maddesinin devamıdır; yeni bir sorun değildir.

**Kalan durum:** İlk turdaki dört düşük bulgunun tamamı (AEAD belge netliği, transcript helper, verify bozuk-çerçeve testleri, EN raporu hariç) kapatıldı. Tek açık iş, talep edilmiş EN v0.8 raporunun gelmesidir. Değişmeyen sınırlar: `verify` yalnız imza/footer biçimini doğrular; AEAD/çözülebilirlik/anahtar sahipliği/tazelik/iptal sağlamaz; v0.8 GitHub release'i henüz yayınlanmadı; reproduksiyon kontrollü aynı ortam kontrolüdür, CI koşuları burada gözlemlenmedi; uzun fuzz/SMT/yan kanal çalışması yoktur ve testlerin geçmesi güvenlik kanıtı değildir.
