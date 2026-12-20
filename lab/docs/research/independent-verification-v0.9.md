# Sable v0.9.0-alpha.1 — Bağımsız Doğrulama Raporu (v0.9 turu)

> **Türkçe** | [English](independent-verification-v0.9.en.md)

- **Tarih:** 2026-12-20, 15:53–15:59 (+03:00)
- **Dal / commit:** `main`; `HEAD = 8b160e66faa16470368bda3e1fc8ff7fcf6d0b96` (`release: Sable v0.8.0-alpha.1 (Jake the Dog) - verify signatures without decryption`). v0.9 değişiklikleri commit edilmemiş çalışma ağacında.
- **Durum:** 22 izlenen dosya değişmiş; yeni: `RELEASE_NOTES_v0.9.0-alpha.1.{md,en.md}`, `fuzz/fuzz_targets/verify.rs`. `src/main.rs` (`verify --json`, `identity --json`), `tests/cli.rs`, fuzz manifest/workflow/README'leri, `Cargo.toml`/`Cargo.lock`/`fuzz/Cargo.lock` (yalnız sürüm), `sbom.cdx.json` ve belgeler güncellenmiş. Yeni bağımlılık yok.
- **Yöntem:** Salt okuma, kod/veri incelemesi, test/lint, SBOM'un iki kez geçici dosyaya üretimi, iki gerçek release derlemesi, GitHub releases API kontrolü. Yalnızca bu rapor oluşturuldu; build çıktıları `target/` altındadır, geçici SBOM dosyaları silindi. Testlerin geçmesi güvenlik kanıtı değildir.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Dal/commit ve çalışma ağacı tespiti | PASS | `main`, `8b160e6`, v0.9 değişiklikleri commit'siz |
| 2 | Kök testleri (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 11 birim + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **35/35**, exit 0 |
| 3 | Kök clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Lab testleri + clippy + fmt | **PASS** | 7 kütüphane + 7 entegrasyon = **14/14**; clippy `-D warnings` exit 0; fmt exit 0 |
| 5 | Linux hedefine derleme | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 6 | `cargo deny check` | **PASS** | cargo-deny 0.22.3: `advisories ok, bans ok, licenses ok, sources ok`; yalnız 12 `duplicate` uyarısı |
| 7 | `verify --json` alanları | **PASS** | `src/main.rs:673-720`: başarıda `format_version=2`, `signature_verified=true`, `signer_fingerprint_hex` (hex), `signer_pinned` (`--from` varsa ve eşleştiyse true, değilse false); JSON tek nesne, stdout yalnız JSON |
| 8 | `identity --json` alanları | **PASS** | `src/main.rs:722-750`: recipient → `kind="recipient"`, `recipient_id_hex`, `fingerprint_hex`, `size_bytes=1216`; signer → `kind="signer"`, `fingerprint_hex`, `size_bytes=1984`, **`recipient_id_hex` yok** |
| 9 | JSON kaçış/enjeksiyon riski | **PASS** | Enterpole edilen string'ler `fingerprint_hex()`, `recipient_id_hex()` (ikisi de `hex::encode` çıktısı) ve sabit `kind` değerleri; sayısal alanlar sabit tamsayılar, boolean'lar literal. Kullanıcı girdisi string olarak JSON'a girmiyor |
| 10 | Hata hâlinde JSON sızmıyor mu? | **PASS (kod incelemesi)** | `cmd_verify`: JSON bloğu `verify_signature` ve `--from` okuma/parmak izi karşılaştırmasından sonra (`main.rs:699`), tüm hatalar ondan önce `Err` döner. `cmd_identity`: her iki JSON bloğu dosya okuma/çözümlemeden sonra; hata `?`/`map_err` ile `main`'in stderr + `ExitCode::FAILURE` yoluna gider. `--json` hata senaryoları doğrudan test edilmemiştir (§4) |
| 11 | İnsan okunur çıktı korunuyor mu? | **PASS** | `src/main.rs` diff'i yalnız `json` alanları, `run` yönlendirmeleri, JSON `if` blokları ve `cmd_identity` imza parametresi ekliyor; human `println!` satırları değişmemiş. Mevcut insan-çıktı CLI assertion'ları geçiyor |
| 12 | CLI JSON testleri | **PASS** (kapsam notu var) | `tests/cli.rs:143-163` recipient; `:518-535` signer; `:588-600` verify unpinned; `:614-628` verify pinned. `serde_json` parse; alan değerleri; hex uzunluk/küçük-harf; pinned/unpinned; recipient/signer türleri. Yeni test fonksiyonu eklenmemiş |
| 13 | Fuzz `verify` hedefi | **PASS** | `fuzz/fuzz_targets/verify.rs`: `sable::container::verify_signature(&mut &data[..])`; `fuzz/Cargo.toml` `[[bin]] name="verify"`; `fuzz.yml` döngüsü `inspect decrypt public_keys identity verify` (beş hedef); EN/TR fuzz README'leri beş hedefi listeliyor |
| 14 | Fuzz hedefleri derleniyor mu? | **PASS** | `PATH`'e `C:\msys64\mingw64\bin` (g++ 16.2.0), `TEMP=TMP=target\tmp`, `CARGO_TARGET_DIR=target\fuzz-check` ile `cargo check --manifest-path fuzz/Cargo.toml --offline --bins` exit 0 (1 s; beş bin) |
| 15 | Adlandırma ve belge tutarlılığı | **PASS** | v0.9 → **Bubbles** (The Powerpuff Girls, gerçek/popüler CN karakteri) README/tr, CHANGELOG, ROADMAP, SECURITY/ARCHITECTURE/THREAT_MODEL ve RELEASE_NOTES v0.9 tr/en'de tutarlı; v0.1–v0.8 adları korunmuş; onay ima edilmediği yazılı (§5) |
| 16 | Sürüm/lock/metadata | **PASS** | `Cargo.toml:3`, kök `Cargo.lock`, `fuzz/Cargo.lock` → `0.9.0-alpha.1`; Cargo.lock farkları yalnız sürüm; kök+fuzz `cargo metadata --offline --locked` exit 0 |
| 17 | SBOM/sayaçlar/şema | **PASS** | SBOM kök `sable@0.9.0-alpha.1`, **139 bileşen / 140 node**, 263 kenar, 0 sarkan, 140/140 erişilebilir, 139/139 lisans; CycloneDX 1.5 şeması → **0 hata**. Belgeler: 35 Windows / 36 Unix, 11 birim, 115 ACVP, 14 lab, 139/140 SBOM |
| 18 | SBOM determinizmi | **PASS** | İki üretim + commit'li dosya bayt-özdeş: SHA-256 `1ea3e4236923f194389d76434eec59474ea97a77773aaee4ba42ce018fd447fc` |
| 19 | Reprodüksiyon | **PASS** | `python scripts/check_reproducible.py --offline` varsayılan ortamda exit 0; iki build de `01d5ba8ab2bd259578e447f7f6b0b5377d8c8de0d7914e462e5083aa822b5ae4`, **1.370.624 bayt** |
| 20 | GitHub releases | **PASS (v0.9 henüz yayınlanmadı — sınır)** | API'de **8** release (v0.1.0-alpha.1…v0.8.0-alpha.1); başlıklar `Sable vX (Karakter) — ALPHA (unaudited)`, gövdeler yerel TR release notes ile birebir. v0.9 release'i henüz yok |
| 21 | Dil/bağlantılar (rapor öncesi) | **PASS** | 80 `.md` = **40 tam çift**, 80/80 switcher doğru; 520 göreli bağlantıda 4 eksik yalnız TR+EN v0.9 rapor bağlantıları |
| 22 | Bu rapor eklendikten sonra bağlantılar | **FAIL (düşük-orta, yayın öncesi)** | 81 `.md`, 40 tam çift + 1 karşılıksız TR raporu; 520 göreli bağlantı, kalan 2 eksik: `RELEASE_NOTES_v0.9.0-alpha.1.en.md:78,122` → `lab/docs/research/independent-verification-v0.9.en.md` (§5.4) |

**Genel:** `verify --json` ve `identity --json` alanları doğru, JSON geçerli/kaçış güvenli ve yalnız başarıda yazılıyor; insan çıktısı değişmemiş. Verify fuzz hedefi dâhil beş hedef derleniyor. Bubbles adlandırması, sürüm/lock/SBOM, sayaçlar, GitHub release'leri ve replikasyon doğru. Kritik veya orta-yüksek kod hatası bulmadım. Kalan işler: EN v0.9 raporu ve düşük önemli test kapsamı netleştirmeleri.

## 2. JSON çıktıları

### 2.1 `verify --json`

`VerifyArgs` (`src/main.rs:145-157`) `input`, `from: Option<PathBuf>`, `json: bool` taşıyor; `run` `Command::Verify(args) => cmd_verify(args)` yönlendirmesi var. `cmd_verify` (`:673-720`) önce `verify_signature` çalıştırır, hata olursa `Err`; sonra `--from` verilmişse `read_signer_public_file` okur ve `expected.fingerprint() != signer.fingerprint()` ise hata döner. Ancak bundan sonra, `args.json` true ise `src/main.rs:699-708` şu alanları yazar:

- `format_version`: `SIGNED_FORMAT_VERSION` = **2** (sayı). `verify_signature` yalnız v2'yi kabul ettiğinden bu başarı için her zaman 2'dir.
- `signature_verified`: **true** (literal; yalnız `verify_signature` + `--from` kontrolleri başarıyla geçince bu koda ulaşılır).
- `signer_fingerprint_hex`: `signer.fingerprint_hex()` — `SignerPublic` SHA-256 parmak izinin küçük hex'i.
- `signer_pinned`: `expected.is_some()` — `--from` verilmiş ve eşleşmişse **true**, verilmemişse **false**. `--from` uyuşmazlığı/okuma hatası bu noktaya gelmeden hata döndürür.

JSON virgülleri/satırları doğru; çıktı tek nesne + trailing newline. JSON dalı `return Ok(())` yaptığından human çıktı yalnız `json == false` yolunda basılır. Bu dalda `signature_verified: false` üretilen bir durum yoktur; başarısız doğrulama JSON yazmadan hata döner. Bu bilinçli sözleşmedir (release notes §1).

**Hata/stdout davranışı:** `cmd_verify` içinde JSON veya başarı `println!` satırlarından önce hiçbir stdout yazımı yoktur. `File::open` hatası, `verify_signature` hatası (v1, bozuk/kesik veri, geçersiz imza), `read_signer_public_file` hatası ve `--from` parmak izi uyuşmazlığı hepsi `Err` döner; `main` bunu `eprintln!("hata: {e}")` ve `ExitCode::FAILURE` ile sonuçlandırır. Dolayısıyla bu yollarda stdout boş kalır, başarı JSON'u sızmaz. Kod incelemesi bunu doğruluyor; doğrudan `--json` hatalı senaryo testi yok (§4).

### 2.2 `identity --json`

`Identity` komutu (`src/main.rs:66-76`) artık `key` yanında `json: bool` taşıyor; `cmd_identity(key, json)` (`:722-750`) önce dosyayı okuyup `SIGNER_PUBLIC_TEXT_PREFIX` ile başlayan signer metnini dener:

- **signer:** `SignerPublic::decode_text(&text)` başarılıysa ve `json` ise `{"kind":"signer","fingerprint_hex":"<64 hex>","size_bytes":1984}` yazılır (`:728-735`). `recipient_id_hex` **yazılmaz** (signer anahtarının alıcı kimliği yoktur).
- **recipient:** Signer değilse `read_public_key_file(key)` ile ayrıştırılır; başarılıysa ve `json` ise `{"kind":"recipient","recipient_id_hex":"<32 hex>","fingerprint_hex":"<64 hex>","size_bytes":1216}` yazılır (`:743-750`).

`SIGNER_PUBLIC_LEN` = 32 (Ed25519) + 1952 (ML-DSA-65 açık anahtarı) = **1984**; `RECIPIENT_PUBLIC_LEN` = 32 (X25519) + 1184 (ML-KEM-768 ek) = **1216**. Testler de bu değerleri doğruluyor. String alanları `fingerprint_hex()`/`recipient_id_hex()` (`hex::encode`, küçük harf) ve sabit `kind` değerleri; başka kullanıcı kontrollü metin yok. Dosya açma/UTF-8 okuma/SignerPublic::decode_text/read_public_key_file hatalarının tamamı JSON `println!`'lerinden önce döner; hata stderr + `ExitCode::FAILURE`, stdout boş. İnsan okunur `cmd_identity` dalları (`json == false`) satır satır aynı kalmıştır.

### 2.3 Kaçış güvenliği ve bakım notu

Her iki komutta da JSON elle birleştiriliyor; ancak tüm string değerleri `hex::encode` çıktısı (yalnız `[0-9a-f]`) veya sabit `"recipient"`/`"signer"` literal'leri; sayılar sabit `usize`/`u16`; boolean'lar literal. Tırnak, ters bölü, kontrol karakteri, Unicode ayırıcı vb. içeren kullanıcı verisi JSON'a giremez; enjeksiyon riski yok. Gelecekte yeni bir string alan eklenirse elle birleştirmenin kırılgan olduğu unutulmamalıdır (serde_json yalnız dev-dependency olarak var; runtime bağımlılığı eklenmemiş).

## 3. İnsan çıktısı ve mevcut davranış

`git diff src/main.rs` yalnızca `--json` alanlarını, `run` yönlendirmelerini, JSON bloklarını ve `cmd_identity` parametresini ekliyor. `cmd_verify` ve `cmd_identity`'nin `json == false` yollarındaki mevcut `println!` insan çıktıları değişmemiş; mevcut CLI testlerindeki insan-çıktı assertion'ları geçmeye devam ediyor. Yeni `--json` seçenekleri `identity` ve `verify` komutlarına eklendi; mevcut komutların davranışı değişmemiş, yardım/örnek satırı yalnız ilgili seçeneklerle genişlemiş sayılabilir. Yeni normal/dev bağımlılığı yoktur: `Cargo.toml` ve lock farkı yalnız `0.9.0-alpha.1`.

## 4. Testler

Kök `build.ps1 test --offline --locked --quiet`: 11 birim, 5 ACVP, 4 CLI, 2 robustness, 9 roundtrip, 3 signing, 1 doküman → **35/35**, exit 0. Clippy `-DenyWarnings` ve fmt exit 0; lab 14/14, clippy/fmt exit 0; Linux hedefi `cargo check --all-targets` exit 0; `cargo deny check` exit 0 (yalnız 12 duplicate uyarısı).

`tests/cli.rs` eklemeleri (hepsi mevcut test fonksiyonlarında; yeni fonksiyon yok):

- `cli_keygen_encrypt_decrypt_inspect_workflow`: recipient `identity --json` → `kind=="recipient"`, `size_bytes==1216`, `recipient_id_hex` 32 karakter küçük hex, `fingerprint_hex` 64 karakter küçük hex (`:143-163`).
- `cli_signed_container_verify_from_and_tamper`: signer `identity --json` → `kind=="signer"`, `size_bytes==1984`, `fingerprint_hex` 64 karakter küçük hex (`:518-535`); `verify --json` unpinned → `format_version==2`, `signature_verified==true`, `signer_pinned==false`, fingerprint signer JSON'daki değerle aynı (`:588-600`); `verify --json --from` → `signature_verified==true`, `signer_pinned==true`, aynı fingerprint (`:614-628`).
- Mevcut testlerde `serde_json::from_slice` ile parse edildiğinden geçersiz JSON, ek stdout veya yanlış tip yakalanır. Toplam test sayısı değişmemiştir: CLI'da dört test fonksiyonu, tüm kökte 35 Windows / 36 Unix, 11 birim.

**Kapsam notu:** `verify --json` için yanlış `--from`, unsigned v1, tampered/kesik dosya gibi hata senaryolarında stdout'un boş/no-JSON kaldığı; `identity --json` için geçersiz/eksik dosyada JSON sızmadığı doğrudan assert edilmiyor (mevcut hata testleri `--json` olmadan çalışıyor). Kod incelemesi JSON'un yalnız başarıdan sonra yazıldığını doğruluyor; ancak bu sözleşme için regresyon testleri eklenmelidir. Ayrıca signer JSON testi `recipient_id_hex` alanının **yokluğunu** assert etmiyor; kod bu alanı signer dalında hiç yazmıyor.

## 5. Fuzz, adlandırma, SBOM, belgeler

### 5.1 Fuzz hedefi

`fuzz/fuzz_targets/verify.rs`: `#![no_main]`, `libfuzzer_sys::fuzz_target!(|data: &[u8]| { let _ = sable::container::verify_signature(&mut &data[..]); });` — doğru API'yi rastgele baytlarla çağırıyor. `fuzz/Cargo.toml` yeni `[[bin]] name="verify"`, `path="fuzz_targets/verify.rs"`, `test=false`, `doc=false`, `bench=false`; `fuzz/Cargo.lock` yalnız `sable` sürümünü `0.9.0-alpha.1` yapmış. `.github/workflows/fuzz.yml` başlığı ve döngüsü beş hedefi (`inspect decrypt public_keys identity verify`) çalıştırıyor; `fuzz/README.md` ve `fuzz/README.tr.md` listeleri ve `cargo +nightly fuzz run verify` komutunu içeriyor. **Doğrulama:** `C:\msys64\mingw64\bin` PATH'te, `TEMP=TMP=target\tmp`, `CARGO_TARGET_DIR=target\fuzz-check` ile `cargo check --manifest-path fuzz/Cargo.toml --offline --bins` **exit 0** (1 s, g++ 16.2.0). Bu yalnız `cargo check`; libFuzzer runtime bağlama/çalıştırma Windows GNU'da denenmedi (bilinen sınır), GitHub fuzz smoke burada gözlemlenmedi.

### 5.2 Adlandırma ve belgeler

**Bubbles**, *The Powerpuff Girls* (Cartoon Network) karakteridir; gerçek ve popülerdir (bilgiye dayalı değerlendirme, web doğrulaması yapılmadı). README.md/.tr.md durum satırı + "Machine-readable outputs"/JSON paragrafları + sürüm notu bağlantıları + Release names tablosu; CHANGELOG(.en) v0.9 başlığı; ROADMAP(.en) durum satırı, v0.9 "Tamamlananlar/Completed" ve "Devam eden/Ongoing v0.9" bölümleri; SECURITY(.en), ARCHITECTURE(.en), THREAT_MODEL(.en) güncel sürüm satırları; RELEASE_NOTES v0.9 TR/EN H1'i **v0.9.0-alpha.1 (Bubbles)** diyor. Eski v0.1–v0.8 adları ve etiketleri korunmuş; takma adların hayran seçimi olduğu ve Cartoon Network/Warner Bros. Discovery ile ortaklık/onay ima edilmediği belgelerde belirtilmiş.

GitHub API'de v0.1.0-alpha.1…v0.8.0-alpha.1 olmak üzere **8 release** var; başlıklar `Sable vX (Karakter) — ALPHA (unaudited)` biçiminde, hepsi prerelease ve draft değil; gövdeler yerel Türkçe release notes ile normalize edilmiş satır sonlarıyla birebir eşleşiyor. **v0.9.0-alpha.1 release'i henüz yaratılmamıştır** (bu incelemenin sınırıdır; yayın adımında eklenecek).

Belge sayaçları: 35 Windows / 36 Unix, 11 birim, 115 ACVP, 14 lab, 139/140 SBOM; release notes `:103` ve ilgili belgelerle uyumlu. "v0.9 tel/şifreleme/mevcut insan okunur çıktıları değiştirmez", "yeni runtime bağımlılığı yok", "JSON yalnız başarıda", alan listeleri, v1 reddi, `--from` sahiplik uyarısı, AEAD-geçersizlik uyarısı ve beş fuzz hedefi iddiaları kod/docs ile uyumlu. README (`README.md:60-66`, `.tr.md:59-65`) verify/identity JSON alanlarını doğru listeliyor; signer için `recipient_id_hex` alanının olmadığını README açıkça belirtmiyor ancak release notes örnek JSON'unda alan yok ve kod da yazmıyor.

### 5.3 SBOM ve sürüm

`Cargo.toml:3`, kök `Cargo.lock`, `fuzz/Cargo.lock` → `sable 0.9.0-alpha.1`; iki `cargo metadata --offline --locked` exit 0; Cargo.lock farkları yalnız sürüm. SBOM: CycloneDX 1.5, kök `pkg:cargo/sable@0.9.0-alpha.1`, **139 bileşen / 140 node**, 263 kenar, 0 sarkan, 140/140 erişilebilir, 139/139 lisans; `serialNumber=urn:uuid:824abfc2-1a81-5a3c-b29f-e7a628a62821`, metadata timestamp yok; resmi CycloneDX 1.5 şeması + jsonschema 4.26.0 → **0 hata**. İki üretim + commit'li dosya bayt-özdeş: SHA-256 `1ea3e4236923f194389d76434eec59474ea97a77773aaee4ba42ce018fd447fc`. Yeni normal/dev bağımlılık yoktur.

### 5.4 Bağlantılar

İnceleme başında 80 `.md` = **40 tam çift**, 80/80 switcher doğru; 520 göreli bağlantıda 4 eksik vardı: `RELEASE_NOTES_v0.9.0-alpha.1.md:79,122` → TR rapor ve `RELEASE_NOTES_v0.9.0-alpha.1.en.md:78,122` → EN rapor. Bu TR raporu oluşturulunca TR hedefleri çözüldü. **Son durum: 81 `.md`, 40 tam çift + 1 karşılıksız TR raporu, 520 göreli bağlantı, 2 eksik** — `RELEASE_NOTES_v0.9.0-alpha.1.en.md:78,122` içindeki `lab/docs/research/independent-verification-v0.9.en.md` yok. EN karşılık (dil değiştiricisiyle) eklenmeli, ardından bu TR rapora İngilizce switcher konmalıdır (**82 `.md` / 41 çift**). Yanlış dile giden gerçek bağlantı yoktur; otomatik taramada kalan adaylar sürüm notlarındaki kasıtlı iki dilli bağlantı listeleridir.

## 6. Reprodüksiyon

`python scripts/check_reproducible.py --offline` varsayılan ortamda (script Windows'ta `pwsh -NoProfile -File scripts/build.ps1` kullanıyor) **exit 0** (26 s):

```text
target\repro-a\release\sable.exe  sha256=01d5ba8ab2bd259578e447f7f6b0b5377d8c8de0d7914e462e5083aa822b5ae4  bytes=1370624
target\repro-b\release\sable.exe  sha256=01d5ba8ab2bd259578e447f7f6b0b5377d8c8de0d7914e462e5083aa822b5ae4  bytes=1370624
reproducibility check OK: two release builds are byte-identical
```

İki build bayt-özdeş. Hash v0.8'den farklı (`01d5ba…`, 1.370.624 bayt) — `src/main.rs` değiştiği için beklenen. Kontrol aynı makine/araç zinciriyle sınırlıdır; CI `reproducible` işi burada çalıştırılmadı; uzun fuzz/SMT yapılmadı.

## 7. Bulgular (önem sırasıyla)

1. **[Düşük-orta — yayın öncesi] EN v0.9 doğrulama raporu eksik.** `RELEASE_NOTES_v0.9.0-alpha.1.en.md:78,122` → `lab/docs/research/independent-verification-v0.9.en.md` kırık; son durum 81 `.md`, 40 tam çift + 1 karşılıksız TR raporu, 520 göreli bağlantı, 2 eksik. EN rapor switcher'la eklenmeli, sonra TR rapora EN switcher konmalı (82 `.md`/41 çift).
2. **[Düşük — test kapsamı] `--json` hata yolları ve signer alan yokluğu doğrudan test edilmiyor.** Başarı JSON'ları alan/format düzeyinde iyi sınanıyor; ancak `verify --json` yanlış `--from`/unsigned/tampered/kesik dosya ve `identity --json` geçersiz veya eksik dosya hâlinde stdout'un boş kaldığı assert edilmiyor. Signer JSON testi `recipient_id_hex`'in yazılmadığını da kontrol etmiyor. Kod incelemesi doğru davranışı gösteriyor (§2.1-2.2); bu sözleşmeler için test eklenmesi önerilir.
3. **[Düşük — bakım riski] JSON elle birleştiriliyor.** Şu anki tüm string alanları hex veya sabit literal olduğu için kaçış güvenli; ancak yeni bir serbest string alan eklenirse elle `println!` birleştirme kırılganlık yaratır. Ortak/küçük bir JSON yazım yardımcısı veya serde kullanımı (runtime bağımlılığı maliyetiyle) gelecekte düşünülebilir.

**Kalan riskler:** ALPHA ve bağımsız denetim yok; `verify --json` yalnız imza transcript'ini doğrular — AEAD geçerliliği, içerik çözülebilirliği, anahtar sahipliği, tazelik veya iptal sağlamaz (`signature_verified: true` güvenlik/sahiplik onayı değildir); `identity --json` yalnız açık anahtar dosyasını okur, sahibini kanıtlamaz; v0.9 GitHub release'i henüz yayınlanmadı (8 release v0.1–v0.8 doğrulandı); EN v0.9 raporu bekleniyor. Reprodüksiyon kontrollü aynı ortam kontrolüdür; CI koşuları burada gözlemlenmedi; fuzz hedefleri yalnız `cargo check` ile derlendi, libFuzzer smoke burada çalıştırılmadı; kapsamlı yan kanal/fuzz yok; testlerin/ACVP'nin/SBOM'un geçmesi güvenlik kanıtı değildir.

**Sonuç:** v0.9'un odağı olan iki JSON çıktısı doğru alanlarla, geçerli JSON olarak ve yalnız başarıda üretiliyor; tüm string alanları hex/sabit olduğundan enjeksiyon yok; mevcut insan okunur çıktılar korunmuş. Verify fuzz hedefi doğru ve beş hedef derleniyor. Bubbles adlandırması, sürüm/lock/SBOM, test/ACVP sayaçları, GitHub release başlık/gövdeleri ve iki release derlemesinin bayt-özdeşliği doğrulandı. Kritik veya orta-yüksek önemli kod hatası yoktur; kalanlar EN raporu ve düşük önemli test/bakım notlarıdır.

---

## Addendum — düzeltme doğrulaması (2026-12-20, 15:56–15:57 +03:00)

**Durum:** `main`, `HEAD = 8b160e6`; düzeltmeler commit edilmemiş çalışma ağacında. Bu addendum'da yalnızca bu rapor dosyası değiştirildi. Yukarıdaki ilk-tur bölümleri ilk inceleme anını kaydeder; güncel durum aşağıdaki gibidir.

| Önceki bulgu | Son hâlin doğrulaması | Sonuç |
|---|---|---|
| §7.2 `--json` hata yollarında stdout'un boş kaldığı doğrudan test edilmiyordu | `tests/cli.rs` içine eklendi: `verify --json` yanlış `--from` (bob.sigpub) → `assert_failed` + `out.stdout.is_empty()`; `verify --json` unsigned v1 → `assert_failed` + stdout boş; `verify --json` tampered imza → `assert_failed` + stdout boş. `identity --json` bozuk açık anahtar dosyası (`bad_pub`) → `assert_failed` + stdout boş. Hepsi gerçek sable sürecini çalıştırıyor. | **PASS** |
| §7.2 Signer JSON testi `recipient_id_hex` alanının yokluğunu assert etmiyordu | `tests/cli.rs` signer `identity --json` bloğuna `signer_identity_json.get("recipient_id_hex").is_none()` assertion'ı eklendi. Kodda signer dalı hâlâ yalnız `kind`, `fingerprint_hex`, `size_bytes` yazıyor. | **PASS** |
| §7.2 Test sayısı / yeni fonksiyon | Kod (`src/main.rs`) bu turda değişmedi; yalnız `tests/cli.rs` assertion'ları eklendi. CLI'da hâlâ **4 test fonksiyonu** var; yeni fonksiyon yok. Toplam **35 Windows / 36 Unix**, **11 birim** değişmedi. | **PASS** |

**Yeniden çalıştırma:** `.\scripts\build.ps1 test --offline --locked --quiet` → 11 birim + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **35/35**, exit 0; clippy `-DenyWarnings` exit 0; `cargo fmt --check` exit 0. Yeni test assertion'larının tamamı geçti. Belgelerdeki sayaçlar (35/36, 11 birim, 115 ACVP, 14 lab, 139/140 SBOM) değişmemiş ve tutarlı.

**Bağlantı durumu:** TR rapora İngilizce dil değiştiricisi eklenmiş → dil değiştiricileri **81/81** doğru. İnceleme anında (15:56:57) `independent-verification-v0.9.en.md` henüz oluşmamıştı; bu nedenle 81 `.md`'de 521 göreli bağlantının **3'ü eksik**: `RELEASE_NOTES_v0.9.0-alpha.1.en.md:78,122` (EN rapor bağlantıları) ve TR raporun İngilizce switcher'ı. EN rapor eklendiğinde bu üç bağlantı da çözülür; beklenen son durum **82 `.md` / 41 tam çift / 522 göreli bağlantı / 0 eksik**. Bu, ilk turdaki "EN raporu bekleniyor" maddesinin devamıdır; yeni bir sorun değildir.

**Son güncelleme (15:57:14):** `independent-verification-v0.9.en.md` 15:57:09'da oluştu (TR rapora geri bağlanıyor). Yapılan son tarama: **82 `.md`, 41 tam çift, 522 göreli bağlantı, 0 eksik.** EN rapor bekleyişi de kapandı.

**Kalan durum:** İlk turdaki test kapsamı bulgusu, temel `--json` hata sözleşmeleri (yanlış `--from`, unsigned, tampered, bozuk recipient anahtarı) ve signer alan yokluğu için kapatıldı. Küçük bir varyant boşluğu kalıyor: `verify --json` için kesik/bozuk çerçeve ve trailing veri hatalarında stdout boş assertion'ı, `identity --json` için bozuk **signer** dosyası varyantı ayrıca test edilmiyor; kod aynı erken-`Err` yolu üzerinden JSON yazmadan döndüğünden risk düşüktür. JSON'un elle birleştirilmesinin bakım riski (yeni serbest string alan eklenirse) ve bilinen ALPHA/yan-kanal/ortam sınırları devam etmektedir. **Açık önemli kod sorunu yoktur; EN v0.9 raporu da geldi, açık iş kalmadı.**
