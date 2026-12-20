# Sable v0.7.0-alpha.1 — Bağımsız Doğrulama Raporu (v0.7 turu)

> **Türkçe** | [English](independent-verification-v0.7.en.md)

- **Tarih:** 2026-12-20, 14:48–14:53 (+03:00)
- **Dal / commit:** `main`; `HEAD = 1dc36e14c76c0087dc8f06a2d9fe1d6ac1f54f9d` (`release: Sable v0.6.0-alpha.1 - reproducible build check and identity-header fuzz target`). v0.7 değişiklikleri commit edilmemiş çalışma ağacında.
- **Durum:** 30 izlenen dosya değişmiş; yeni: `RELEASE_NOTES_v0.7.0-alpha.1.{md,en.md}`. `src/main.rs` (`inspect --json`), `tests/cli.rs` (JSON assertion'ları), `Cargo.toml`/`Cargo.lock`/`fuzz/Cargo.lock` (yalnız sürüm), `sbom.cdx.json` ve sürüm takma adları için belgeler güncellenmiş. Yeni bağımlılık yok.
- **Yöntem:** Salt okuma, kod/veri incelemesi, test/lint, SBOM'un iki kez geçici dosyaya üretimi, iki gerçek release derlemesi. Yalnızca bu rapor oluşturuldu; build çıktıları `target/` altındadır, geçici SBOM dosyaları silindi. Testlerin geçmesi güvenlik kanıtı değildir.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Dal/commit ve çalışma ağacı tespiti | PASS | `main`, `1dc36e1`, v0.7 değişiklikleri commit'siz |
| 2 | Kök testleri (Windows) | **PASS** | `build.ps1 test --offline --locked --quiet`: 11 birim + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **35/35**, exit 0 |
| 3 | Kök clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Lab testleri + clippy + fmt | **PASS** | 7 kütüphane + 7 entegrasyon = **14/14**; clippy `-D warnings` exit 0; fmt exit 0 |
| 5 | Linux hedefine derleme | **PASS** | `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline` exit 0 |
| 6 | `cargo deny check` | **PASS** | cargo-deny 0.22.3: `advisories ok, bans ok, licenses ok, sources ok`; yalnız 12 `duplicate` uyarısı |
| 7 | `inspect --json` biçimi ve alanları | **PASS** | `src/main.rs:594-633`: geçerli JSON; `version`, `suite`, `chunk_size` sayı; `file_id_hex`; `recipients[].recipient_id_hex`; `signature_present`; `signature_verified:false`; testlerde serde_json ile parse ediliyor (§2) |
| 8 | JSON kaçış/enjeksiyon riski | **PASS** | Enterpole edilen tek string'ler `hex::encode` çıktısı olan `file_id_hex` ve `recipient_id_hex` (container.rs:288-293); yalnız `[0-9a-f]`; sayısal alanlar ayrıştırılmış tamsayılar |
| 9 | Mevcut insan okunur çıktı korunuyor mu? | **PASS** | `git diff src/main.rs`: yalnız `Inspect { json }`, fonksiyon imzası ve `if json { ... return }` bloğu eklenmiş; insan çıktısı satırları değişmemiş. CLI testleri insan çıktı assertion'larını hâlâ geçiyor |
| 10 | Yeni runtime bağımlılığı yok mu? | **PASS** | `Cargo.toml`/`Cargo.lock`/`fuzz/Cargo.lock` farkı yalnız `0.7.0-alpha.1`; `serde_json` yalnız dev-dependency olarak kalıyor |
| 11 | CLI JSON testleri (v1 + v2) | **PASS** (küçük kapsam notu var) | `tests/cli.rs:174-187` v1: version=1, suite=1, chunk_size=65536, 2 recipient, signature_present=false, signature_verified=false, file_id_hex uzunluğu 32. `:509-518` v2: version=2, signature_present=true, signature_verified=false (§2.3) |
| 12 | Takma ad eşlemesi ve gerçeklik | **PASS** | Finn the Human, Samurai Jack, Dexter, Gumball Watterson, Garnet, Ben Tennyson, Steven Universe — hepsi gerçek, popüler Cartoon Network karakterleri (bilgiye dayalı; §3.1) |
| 13 | Takma adların belgelerde tutarlılığı | **PASS** | Release notes v0.1–v0.7 TR+EN H1'leri, CHANGELOG tüm başlıkları (v0.1.0 dâhil), ROADMAP tablo ve tamamlanan başlıkları, README/tr durum satırı + bağlantılar + "Release names" tablosu, güncel SECURITY/ARCHITECTURE/THREAT_MODEL satırları aynı eşlemeyi kullanıyor (§3) |
| 14 | Eski etiketler ve GitHub releases | **FAIL (düşük, belge iddiası)** | Yerel etiketler v0.1.0-alpha.1…v0.6.0-alpha.1 duruyor; ancak GitHub release başlık/gövdeleri henüz güncellenmediği hâlde release notes "güncellendi" diyor (`RELEASE_NOTES_v0.7.0-alpha.1.md:61`, `.en.md:60`). Ayrıntı §3.3 |
| 15 | Resmi ortaklık/onay ima edilmiyor mu? | **PASS** | README.md:172-173, README.tr.md:173-174, release notes `:65-66` / EN `:64-65`: takma adların hayran seçimi olduğu, Cartoon Network/Warner Bros. Discovery ile bağlantı/onay ima edilmediği açık |
| 16 | SBOM/sürüm/lock | **PASS** | `Cargo.toml`, kök+fuzz `Cargo.lock` → `0.7.0-alpha.1`; iki metadata `--offline --locked` exit 0. SBOM kök `sable@0.7.0-alpha.1`, 139 bileşen, 140 node, 263 kenar, 140/140 erişilebilir, 139/139 lisans; şema 0 hata |
| 17 | SBOM determinizmi/güncelliği | **PASS** | İki üretim + commit'li dosya bayt-özdeş: SHA-256 `d7fe85f76bee71cca014286e25b1e22e8d7c2a3654d9a8e0bdcced118b57d7d3` |
| 18 | Reprodüksiyon kontrolü | **PASS** | `python scripts/check_reproducible.py --offline` varsayılan ortamda (build.ps1 PATH/TEMP hazırlığıyla) exit 0; iki build de `b102b2aee65b6083d2b0cb7b451526c4971df10edb9833401d891c85c9d2c362`, **1.350.656 bayt** |
| 19 | Belge tutarlılığı (test/ACVP/SBOM) | **PASS** | README/tr, ARCHITECTURE/tr/en, ROADMAP/tr/en, CHANGELOG/tr/en, RELEASE_NOTES tr/en: **35 Windows / 36 Unix**, 11 birim, 115 ACVP, 14 lab, 139/140 SBOM; v0.5/v0.6 tarihsel bölümleri değişmemiş |
| 20 | Dil/bağlantılar (rapor öncesi) | **PASS** | 72 `.md` = **36 tam çift**, 72/72 switcher doğru; 448 göreli bağlantıda 4 eksik yalnız TR+EN v0.7 rapor bağlantıları |
| 21 | Bu rapor eklendikten sonra bağlantılar | **FAIL (düşük-orta, yayın öncesi)** | 73 `.md`, 36 tam çift + 1 karşılıksız TR raporu; 448 göreli bağlantı, kalan 2 eksik: `RELEASE_NOTES_v0.7.0-alpha.1.en.md:67,108` → `lab/docs/research/independent-verification-v0.7.en.md` (§4.2) |

**Genel:** `inspect --json` doğru, geçerli ve mevcut davranışı bozmayan bir ekleme; takma adlar gerçek karakterler ve tüm belgelerde tutarlı; testler, lock/SBOM ve reprodüksiyon sonuçları doğru. Kritik veya orta-yüksek kod hatası bulmadım. Kalan işler: EN v0.7 raporunun eklenmesi, release notes'taki "GitHub release başlıkları/gövdeleri güncellendi" ifadesinin düzeltilmesi ve `signature_present` alanının başlık-tabanlı olduğunun README'de de belirtilmesi.

## 2. `inspect --json` incelemesi

### 2.1 Kod

`src/main.rs:59-64`: `Inspect { input: PathBuf, #[arg(long)] json: bool }`; `run` bunu `cmd_inspect(&input, json)`'a geçiriyor. `cmd_inspect` (`:594-633`) önce dosyayı açar, `inspect(&mut reader)` ile yalnız başlığı okur; `json == false` ise eski insan çıktısını aynen basar. `json == true` ise şu alanları yazar: `version` (`u16` sayı), `suite` (`u16` sayı), `chunk_size` (`u32` sayı), `file_id_hex` (16 baytın `hex::encode` çıktısı, 32 küçük hex), `recipients` (her biri `{"recipient_id_hex":"..."}`, 16 baytlık kimliğin 32 küçük hex'i), `signature_present` (`info.version == SIGNED_FORMAT_VERSION`, yani yalnız sürüm 2'de true), `signature_verified` (her zaman false). Virgüller/satır sonları doğru; çıktı tek bir JSON nesnesi ve trailing newline. JSON yolu insan çıktısına hiçbir şey eklemiyor; stdout yalnız JSON.

**Enjeksiyon/kaçış:** Elle birleştirilen string alanları yalnız `HeaderInfo.file_id_hex` ve `RecipientSummary.recipient_id_hex`; ikisi de `container.rs:288-293`'te `hex::encode` ile üretiliyor ve `hex` crate yalnız `[0-9a-f]` döndürüyor. Dosyadan gelen başka hiçbir metin JSON'a girmiyor; sayısal alanlar ayrıştırılmış tamsayılar. Dolayısıyla tırnak/ters bölü/kontrol karakteri enjeksiyonu mümkün değil. Elle JSON yazımı gelecekte yeni string alan eklenirse kırılganlık yaratabilir (serde_json zaten dev-dependency; runtime bağımlılığı eklememek için bilinçli tercih); mevcut hâli güvenli. `signature_present` yalnız başlık sürümünden türetiliyor: başlığı v2 olan ama footer'ı kesik/bozuk bir dosyada da `true` der. Release notes bunu `:37`'de "(başlık sürümüne göre)" diye tanımlıyor ve `:41-42`'de "`signature_present: true` bir dosyanın geçerli imzalı olduğu anlamına gelmez" diyor; `signature_verified` her zaman false. Bu uyarı doğru, ancak alan adı fiziksel footer varlığı izlenimi verebilir; README'nin alan listesine de aynı "başlık sürümüne göre" çekincesi eklenmesi veya alanın `signature_declared` olarak adlandırılması düşünülebilir (düşük önemli adlandırma/belge notu). `inspect` parola istemiyor, imza/AEAD doğrulaması yapmıyor; bu davranış değişmemiş.

### 2.2 İnsan çıktısı

`git diff src/main.rs` yalnız yeni `use`, enum alanı, çağrı değişikliği ve `if json { ... return Ok(()) }` bloğunu ekliyor; `println!("Sable konteyneri")` ve sonrasındaki tüm insan çıktısı satırları bayt düzeyinde aynı. Mevcut CLI testlerinin insan çıktısı assertion'ları (`Biçim sürümü`, `AES-256-GCM`, `ML-KEM-768`, `v2 imza footer'ı` vb.) geçmeye devam ediyor. Yeni `--json` seçeneği yalnız `inspect` alt komutunda; diğer komutlar etkilenmemiş.

### 2.3 CLI testleri

`tests/cli.rs:173-188` (v1, 2 alıcılı): `serde_json::from_slice(&out.stdout)` ile parse; `version=1`, `suite=1`, `chunk_size=65536`, recipients uzunluğu 2, `signature_present=false`, `signature_verified=false`, `file_id_hex` string uzunluğu 32. `:508-519` (v2 imzalı): `version=2`, `signature_present=true`, `signature_verified=false`. Testler gerçek ikiliyi çalıştırıp stdout'u parse ettiği için ek metin/geçersiz JSON/yanlış sayı yakalanır. Küçük kapsam notu: v1 testi `recipient_id_hex` içerik/formatını veya tam `file_id_hex` değerini assert etmiyor; v2 testi `suite`/`chunk_size`/`file_id_hex`/`recipients` alanlarını tekrar kontrol etmiyor (ortak kod yolu v1'de kapsanıyor). İsteğe bağlı güçlendirme: alanların hex regex/uzunluk ve v2'de recipients içeriği de doğrulanabilir.

## 3. Sürüm takma adları

### 3.1 Karakterler

Bilgiye dayalı değerlendirme (web taraması yapılmadı): **Finn the Human** (Finn Mertens, *Adventure Time*), **Samurai Jack** (Jack, *Samurai Jack*), **Dexter** (*Dexter's Laboratory*), **Gumball Watterson** (*The Amazing World of Gumball*), **Garnet** (*Steven Universe*), **Ben Tennyson** (*Ben 10*) ve **Steven Universe** (*Steven Universe*) gerçek, popüler Cartoon Network yapımlarının karakterleridir; uydurma ad yok. Samurai Jack'in Cartoon Network'te başlayıp Adult Swim'de devam etmesi ve Dexter'ın adının aynı zamanda dizi adı olması eşlemeyi geçersiz kılmaz. Bu bir hukuki/marka incelemesi değildir; adlar hayran seçimidir ve belgelerde Cartoon Network/Warner Bros. Discovery ile ortaklık, bağlantı veya onay ima edilmediği açıkça yazılıdır (README.md:172-173, README.tr.md:173-174, v0.7 release notes TR `:65-66`, EN `:64-65`).

### 3.2 Belge tutarlılığı

- **Release notes:** v0.1 → Finn the Human, v0.2 → Samurai Jack, v0.3 → Dexter, v0.4 → Gumball Watterson, v0.5 → Garnet, v0.6 → Ben Tennyson, v0.7 → Steven Universe; yedi sürümün TR ve EN H1'leri aynı. Eski notlarda `git diff` yalnız H1 satırını değiştirmiş (teknik içerik/etiketler aynı).
- **CHANGELOG.md ve .en.md:** başlıklar sırasıyla `[0.7.0-alpha.1] (Steven Universe)`, `[0.6.0-alpha.1] (Ben Tennyson)`, `[0.5.0-alpha.1] (Garnet)`, `[0.4.0-alpha.1] (Gumball Watterson)`, `[0.3.0-alpha.1] (Dexter)`, `[0.2.0-alpha.1] (Samurai Jack)`, `[0.1.0-alpha.1] (Finn the Human)` ve **`[0.1.0] (Finn the Human) — 2026-12-19`** (alpha.1 olmayan ilk kayıt da Finn). İki dilde aynı.
- **ROADMAP.md/.en.md:** durum tablosunda yedi sürüm ve yedi "Tamamlananlar/Completed" başlığı aynı adları taşıyor; v0.1.0 MVP satırı `(Finn the Human)`.
- **README.md/.tr.md:** durum satırı `v0.7.0-alpha.1 (Steven Universe)`; sürüm notu bağlantıları v0.7'den v0.1'e tüm adlarla doğru; `Release names` / `Sürüm adları` tablosu yedi eşlemeyi listeliyor; onay ima etmeyen dipnot var.
- **Güncel sürüm satırları:** SECURITY.md/.en.md, docs/ARCHITECTURE.md/.en.md, docs/THREAT_MODEL.md/.en.md → `v0.7.0-alpha.1 (Steven Universe)` (ARCHITECTURE/THREAT_MODEL başlık ve kapsam-dışı bölümleri dâhil).
- **Etiketler:** Yerel git etiketleri `v0.1.0-alpha.1`…`v0.6.0-alpha.1` mevcut ve mesajları eski sürüm adlarını taşıyor; `v0.7.0-alpha.1` etiketi henüz yok (commit/push öncesi normal). Etiket adları değiştirilmemiş; uzak (remote) etiketlerin/GitHub release'lerin değişmediği bu ortamdan doğrulanamaz.

### 3.3 GitHub releases iddiası (düşük bulgu)

`RELEASE_NOTES_v0.7.0-alpha.1.md:61-62`: "GitHub sürüm başlıkları ve gövdeleri, sürüm notları/README başlıkları, değişiklik günlüğü başlıkları ve yol haritası tabloları buna göre güncellendi." EN `:60-61` aynı. Oysa GitHub release başlıkları/gövdeleri bu inceleme sırasında henüz güncellenmedi (commit/push sonrası yapılacak). Bu cümle yanlış bir tamamlanmışlık iddiası; "GitHub sürüm başlıkları ve gövdeleri commit/push sonrasında güncellenecek" olarak düzeltilmeli veya listeden çıkarılmalı. Bu bir kod hatası değil, belge doğruluğu ve sınır beyanı sorunudur.

## 4. SBOM, sürüm, belgeler ve bağlantılar

### 4.1 SBOM ve sürüm

`Cargo.toml:3`, kök `Cargo.lock`, `fuzz/Cargo.lock` → `sable 0.7.0-alpha.1`; Cargo.lock farkları yalnız sürüm satırı; kök ve fuzz `cargo metadata --offline --locked` exit 0. Yeni normal/dev bağımlılık yok; `serde_json` dev-dependency olarak kaldı. `sbom.cdx.json`: `bomFormat=CycloneDX`, `specVersion=1.5`, kök `pkg:cargo/sable@0.7.0-alpha.1`, **139 bileşen / 140 node**, 263 kenar, 0 sarkan, 140/140 erişilebilir, 139/139 lisans; `serialNumber=urn:uuid:9489b11c-6480-5203-8f24-b89713d9ff93`, timestamp yok. Şema (resmi CycloneDX 1.5 + jsonschema 4.26.0) → **0 hata**. Script iki kez geçici dosyaya üretildi; commit'li dosyayla üçü bayt-özdeş: SHA-256 `d7fe85f76bee71cca014286e25b1e22e8d7c2a3654d9a8e0bdcced118b57d7d3`. SBOM güncel.

### 4.2 Belgeler ve bağlantılar

README/tr, SECURITY/en, ARCHITECTURE/en, THREAT_MODEL/en, ROADMAP/en, CHANGELOG/en ve v0.7 sürüm notları/en: 0.7.0-alpha.1, **35 Windows / 36 Unix**, 11 birim, 115 ACVP, 14 lab, 139/140 SBOM, 4 fuzz hedefi, reproducible işi ve `inspect --json` alanları tutarlı. v0.5/v0.6 notları ve raporları içerik olarak değiştirilmemiş; yalnız eski sürüm notlarının H1'lerine takma ad eklenmiş. `RELEASE_NOTES_v0.7`'deki test/ACVP/SBOM/"insan çıktısı değişmedi"/"yeni runtime bağımlılığı yok"/"eski etiketler değiştirilmedi" iddiaları doğru; tek istisna §3.3'teki GitHub releases cümlesidir.

**Bağlantı taraması.** İnceleme başında 72 `.md` = **36 tam çift**, 72/72 dil değiştirici doğru; 448 göreli bağlantıda 4 eksik vardı: v0.7 sürüm notlarından TR rapora 2 (`RELEASE_NOTES_v0.7.0-alpha.1.md:68,109`) ve EN rapora 2 (`RELEASE_NOTES_v0.7.0-alpha.1.en.md:67,108`). Bu TR raporu oluşturulunca TR hedefleri çözüldü. **Son durum: 73 `.md`, 36 tam çift + 1 karşılıksız TR raporu, 448 göreli bağlantı, 2 eksik** — `RELEASE_NOTES_v0.7.0-alpha.1.en.md:67,108` içindeki `lab/docs/research/independent-verification-v0.7.en.md` hedefi yok. Yalnızca TR dosyası oluşturma kısıtı nedeniyle EN rapor eklenmedi; EN karşılık (dil değiştiricisiyle) eklenmeli, ardından bu TR rapora da İngilizce switcher konmalıdır (**74 `.md` / 37 çift** olur). Yanlış dile giden gerçek bir bağlantı bulunmadı; otomatik taramada kalan adaylar yalnızca sürüm notlarındaki kasıtlı iki dilli bağlantı listeleri.

## 5. Reprodüksiyon ve CI

`python scripts/check_reproducible.py --offline` bu kez varsayılan ortamda (ek PATH/TEMP ayarı yapmadan; script Windows'ta `pwsh -NoProfile -File scripts/build.ps1` kullanıyor) **exit 0** verdi (25,4 s). Sonuç:

```text
target\repro-a\release\sable.exe  sha256=b102b2aee65b6083d2b0cb7b451526c4971df10edb9833401d891c85c9d2c362  bytes=1350656
target\repro-b\release\sable.exe  sha256=b102b2aee65b6083d2b0cb7b451526c4971df10edb9833401d891c85c9d2c362  bytes=1350656
reproducibility check OK: two release builds are byte-identical
```

Hash v0.6'dan farklı (`b102b2…`, 1.350.656 bayt), beklenen gibi çünkü `src/main.rs` değişti. İki build bayt-özdeş. CI dört iş (test, audit, deny, reproducible) korunuyor; `reproducible` işi bu ortamda çalıştırılmadı. Reprodüksiyon kontrollü aynı ortam kontrolüdür; farklı toolchain/OS/ortamlar arası garanti yoktur. Uzun fuzz/SMT çalıştırılmadı; fuzz hedefleri dışında değişiklik yok.

## 6. Bulgular (önem sırasıyla)

1. **[Düşük-orta — yayın öncesi] EN v0.7 doğrulama raporu eksik.** `RELEASE_NOTES_v0.7.0-alpha.1.en.md:67,108` → `lab/docs/research/independent-verification-v0.7.en.md` kırık; son durum 73 `.md`, 36 tam çift + 1 karşılıksız TR raporu, 448 göreli bağlantı, 2 eksik. EN rapor switcher'la eklenmeli, sonra TR rapora EN switcher konmalı (74 `.md`/37 çift).
2. **[Düşük — belge doğruluğu] Release notes GitHub release başlık/gövdelerinin güncellendiğini söylüyor** (`RELEASE_NOTES_v0.7.0-alpha.1.md:61`, `.en.md:60`), oysa bunlar henüz güncellenmedi (commit/push sonrası yapılacak). Cümle "güncellenecek" olarak düzeltilmeli veya çıkarılmalı; GitHub release'leri bu incelemede doğrulanamadı.
3. **[Düşük — adlandırma/belge] `signature_present` yalnız başlık sürümünden türetiliyor** (`src/main.rs:619-622`): v2 başlıklı fakat footer'ı eksik/bozuk dosyada da `true`. Release notes `:37,41-42` bunu "(başlık sürümüne göre)" ve "geçerli imzalı anlamına gelmez" diye doğru açıklıyor; README alan listesinde bu çekince yok. README'ye aynı notu eklemek veya alanı `signature_declared` gibi adlandırmak daha az yanıltıcı olur. `signature_verified` her zaman false olduğundan güvenlik açısından yanlış bir doğrulama iddiası yok.
4. **[Düşük — test kapsamı]** CLI JSON testleri v1'de `recipients.len()` ve `file_id_hex` uzunluğunu, v2'de yalnız version/signature_present/signature_verified'ı assert ediyor; `recipient_id_hex` değerleri/hex formatı, tam `file_id_hex` ve v2'nin diğer alanları tekrar sınanmıyor. Alan listesi ve kaçış güvenliği kod incelemesiyle doğrulandı; testlere hex regex ve alan karşılaştırmaları eklenebilir.

**Kalan riskler:** Takma adlar hayran seçimidir, marka/hukuk incelemesi değildir; GitHub release başlık/gövdeleri ve uzak etiketler henüz güncellenmemiş/doğrulanmamıştır; EN v0.7 raporu bekleniyor. `inspect --json` yalnız başlığı raporlar, kimlik doğrulaması/imza doğrulaması/içerik açma yapmaz; elle JSON birleştirme gelecekte yeni string alanlarda kaçış gerektirebilir. ALPHA, bağımsız denetim yok, imzalı sürüm ve ortamlar arası reproducible garanti yok, kapsamlı yan kanal/fuzz yok, SL-128 laboratuvarı deneyseldir. Testlerin/ACVP'nin/SBOM'un geçmesi güvenlik kanıtı değildir.

**Sonuç:** `inspect --json` alanları, JSON geçerliliği, kaçış güvenliği ve insan çıktısının korunması doğrulandı; takma ad eşlemesi gerçek karakterlerle tutarlı ve belgelerin tamamına işlenmiş; sürüm/lock/SBOM/bağlantılar (rapor hariç) ve iki release derlemesinin bayt-özdeşliği doğrulandı. Kritik veya orta-yüksek önemli kod hatası yoktur. Kalan önemli iş EN v0.7 raporu; diğerleri düşük önemli belge/test netleştirmeleridir.

---

## Addendum — düzeltme doğrulaması (2026-12-20, 14:52–14:53 +03:00)

**Durum:** `main`, `HEAD = 1dc36e1`; düzeltmeler commit edilmemiş çalışma ağacında. Bu addendum'da yalnızca bu rapor dosyası değiştirildi. Yukarıdaki ilk-tur bölümleri ilk inceleme anını kaydeder; güncel durum aşağıdaki gibidir.

| Önceki bulgu | Son hâlin doğrulaması | Sonuç |
|---|---|---|
| §3.3 GitHub release başlık/gövdeleri henüz güncellenmemişti | GitHub API'den `Edipcm-hash/sable` releases (6 kayıt) okundu: `v0.1.0-alpha.1 (Finn the Human)`, `v0.2.0-alpha.1 (Samurai Jack)`, `v0.3.0-alpha.1 (Dexter)`, `v0.4.0-alpha.1 (Gumball Watterson)`, `v0.5.0-alpha.1 (Garnet)`, `v0.6.0-alpha.1 (Ben Tennyson)` başlıkları **`Sable vX (Karakter) — ALPHA (unaudited)`** biçiminde; hepsi draft değil, prerelease. Gövdeleri normalize edilmiş satır sonlarıyla yerel `RELEASE_NOTES_vX.md` (Türkçe) dosyalarıyla **birebir eşit**. `v0.7.0-alpha.1` release'i henüz oluşturulmamış (toplam 6); yayın adımında aynı biçimde oluşturulunca release notes'taki ifade o sürüm için de doğru olacak. | **PASS** |
| §6.3 README'de `signature_present` çekincesi yoktu | `README.md:39-44` ve `README.tr.md:37-42`: alanın yalnız başlık sürümünden geldiği, v2 başlıkta footer kesik veya geçersiz olsa bile `true` olabileceği, `signature_verified`'ın her zaman `false` olduğu açıkça yazıyor. | **PASS** |
| §6.4 CLI JSON testleri diğer alanları sınamıyordu | `tests/cli.rs` güncellendi: v1'de `file_id_hex` ve **her alıcının** `recipient_id_hex` değeri için 32 karakter + yalnız küçük hex (`[0-9a-f]`) kontrolü döngüyle; v2'de `suite=1`, `chunk_size=65536`, recipients uzunluğu 1, `file_id_hex` 32 karakter + küçük hex ve imza alanları assert ediliyor. Yeni test fonksiyonu eklenmemiş; toplam test sayısı değişmemiş. | **PASS** |

**Yeniden çalıştırma:** `.\scripts\build.ps1 test --offline --locked --quiet` → 11 birim + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **35/35**, exit 0; clippy `-DenyWarnings` exit 0; `cargo fmt --check` exit 0. Belgelerdeki 35 Windows / 36 Unix / 11 birim ve 115 ACVP / 14 lab / 139-140 SBOM sayaçları değişmemiş ve tutarlı.

**Bağlantı durumu:** TR rapora İngilizce dil değiştiricisi eklenmiş (README/rapor düzenlemeleriyle birlikte) → dil değiştiricileri **73/73** doğru. İnceleme anında (14:52:37) `independent-verification-v0.7.en.md` henüz oluşmamıştı; bu nedenle 73 `.md`'de 449 göreli bağlantının **3'ü eksik**: `RELEASE_NOTES_v0.7.0-alpha.1.en.md:67,108` (EN rapor bağlantıları) ve TR raporun İngilizce switcher'ı. EN rapor aynı klasöre eklendiğinde bu üç bağlantı da çözülür ve **74 `.md` / 37 tam çift / 0 eksik** olur. Bu, ilk turdaki "EN raporu bekleniyor" maddesinin devamıdır; yeni bir sorun değildir.

**Son güncelleme (14:52:53):** Talep edilen `independent-verification-v0.7.en.md` 14:52:49'da oluştu (TR rapora geri bağlanıyor). Yapılan son tarama: **74 `.md`, 37 tam çift, 450 göreli bağlantı, 0 eksik, 74/74 dil değiştirici.** Böylece EN rapor bekleyişi de kapandı.
+
+**Kalan durum:** İlk turdaki dört düşük bulgudan GitHub releases, README çekincesi ve CLI test kapsamı kapatıldı; EN v0.7 raporu da geldi. Açık bir bulgu kalmadı (bu rapor yalnızca Türkçe oluşturulabildi; EN karşılığı ayrıca eklendi). Değişmeyen sınırlar: takma adlar hayran seçimidir, hukuki/marka incelemesi değildir; v0.7 GitHub release'i henüz yayınlanmadı; `inspect --json` yalnız başlığı raporlar (doğrulama/açma yapmaz); reproducible kontrolü kontrollü aynı ortam kontrolüdür, CI koşuları burada gözlemlenmedi; fuzz/SMT kampanyası yoktur ve testlerin geçmesi güvenlik kanıtı değildir.
