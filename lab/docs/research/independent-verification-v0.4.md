# Sable v0.4.0-alpha.1 — Bağımsız Doğrulama Raporu (v0.4 turu)

> **Türkçe** | [English](independent-verification-v0.4.en.md)

- **Tarih:** 2026-12-20, 03:05–03:12 (+03:00)
- **Dal / commit:** `main`; `HEAD = 3a495d5146ae5b163b4491c8e54f8c85a2d1e02c` (`docs: record v0.3 independent verification and RUSTSEC upgrade addendum`). v0.4 değişiklikleri commit edilmemiş çalışma ağacında.
- **Durum:** 35 izlenen dosya değişmiş (çoğu belgeler ve dil değiştiricileri; ayrıca `Cargo.toml`, `Cargo.lock`, `fuzz/Cargo.lock`, `.github/workflows/ci.yml`, `tests/roundtrip.rs`). Yeni: `sbom.cdx.json`, `scripts/generate_sbom.py`, `CHANGELOG.en.md`, `SECURITY.en.md`, `docs/*.en.md`, `fuzz/README.tr.md`, `tests/vectors/README.tr.md`, `lab/README.en.md`, `lab/analysis/README.en.md`, `lab/docs/**/*.en.md`, iki dilli `RELEASE_NOTES_v0.4.0-alpha.1.{md,en.md}`.
- **Yöntem:** Salt okuma, kod/veri incelemesi, test/lint, SBOM'u geçici dosyaya yeniden üretme (kendi oluşturduğum geçici dosya silindi) ve belge/bağlantı analizi. Yalnızca bu rapor oluşturuldu; başka depo dosyası değiştirilmedi. Testlerin geçmesi güvenlik kanıtı değildir.

## 1. PASS/FAIL tablosu

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Dal/commit ve çalışma ağacı tespiti | PASS | `main`, `3a495d5`, değişiklikler commit'siz |
| 2 | Kök testleri (Windows) | **PASS** | `.\scripts\build.ps1 test --offline --quiet`: 7 birim + 5 ACVP + 4 CLI + 2 robustness + 9 roundtrip + 3 signing + 1 doküman = **31/31**, exit 0 |
| 3 | Kök clippy + fmt | **PASS** | `-DenyWarnings` clippy exit 0; `cargo fmt --check` exit 0 |
| 4 | Lab testleri + clippy + fmt | **PASS** | 7 kütüphane + 7 entegrasyon = **14/14**; lab clippy `-D warnings` exit 0; lab fmt exit 0 |
| 5 | Fuzz lock + offline/locked metadata | **PASS** | `cargo metadata --manifest-path fuzz/Cargo.toml --offline --locked` exit 0; `cargo tree ... --depth 1`: `sable v0.4.0-alpha.1` ve `libfuzzer-sys v0.4.7` |
| 6 | İki dilli eşleşme (inceleme başında) | **PASS** | 60 `.md` = **30 tam çift**; karşılığı olmayan dosya yok; her dosyada dil değiştirici ilk satırlarda ve doğru karşılığa gidiyor (**60/60**) |
| 7 | İki dilli eşleşme (bu rapor eklendikten sonra) | **FAIL (düşük-orta, entegrasyon)** | 61 `.md`; bu raporun İngilizce karşılığı yok; `RELEASE_NOTES_v0.4.0-alpha.1.en.md:70,103` içindeki iki bağlantı kırık (§4.1) |
| 8 | Tüm göreli bağlantılar | **FAIL (yalnız yukarıdaki 2 EN rapor bağlantısı)** | Rapor eklenmeden önce 330 göreli bağlantıda 4 eksik vardı (TR+EN rapor bağlantıları); bu raporla TR hedefi oluştu, kalan 2 eksik EN raporu (§4.1, §6) |
| 9 | İngilizce çevirilerde teknik değerler | PASS (küçük bağlantı/ifade hataları var) | Tüm çiftlerde 64+ haneli hex hash'ler, sürümler, CLI flag'leri ve kod blokları karşılaştırıldı; teknik değerlerde belirgin fark yok; test/ACVP sayıları doğru (§4.2) |
| 10 | SBOM biçimi ve şema | **PASS** | `bomFormat=CycloneDX`, `specVersion=1.5`, geçerli `urn:uuid`; `jsonschema 4.26.0` + resmi `bom-1.5.schema.json` ile **0 doğrulama hatası** |
| 11 | SBOM içerik/sayılar | **PASS** | Kök `sable@0.4.0-alpha.1`; **114 bileşen**, **115 dependency node**; 114/114 lisans ifadesi; 217 kenar, 0 sarkan ref; tüm 115 düğüm kökten erişilebilir (§3) |
| 12 | SBOM yeniden üretimi | **PASS** | Geçici çıktı: 114 bileşen / 115 node; `serialNumber` ve `metadata.timestamp` dışında commit'li `sbom.cdx.json` ile **yapısal olarak eşit** |
| 13 | CI SBOM adımı + artifact | **PASS** | `ci.yml:52-59`: SBOM üretimi, `actions/upload-artifact@v4`, ad `sable-cyclonedx-sbom`, yol `sbom.cdx.json` doğru (§3.3) |
| 14 | Unix izin testi kaynağı | PASS (statik) | `tests/roundtrip.rs:393-409`; `#[cfg(unix)]`, `.sdrk` modu `0o777` maskesiyle `0o600` bekliyor; Windows'ta derlenmez (§4.3) |
| 15 | Unix testinin CI'da çalışması | PASS (statik) | CI Ubuntu'da `cargo test --all-targets` çalıştırıyor; test bu hedefte derlenip koşar; Windows 31, Unix 32 sayısı bununla uyumlu. Bu makinede Unix testi çalıştırılamadı |
| 16 | Sürüm tutarlılığı | PASS (bir küçük başlık hatası) | `Cargo.toml`, kök `Cargo.lock`, `fuzz/Cargo.lock` sable **0.4.0-alpha.1**; README/README.tr/SECURITY/THREAT_MODEL/ROADMAP/CHANGELOG/release notes v0.4'ü anlatıyor. `docs/ARCHITECTURE*.md:5` hâlâ v0.2.0-alpha.1 diyor (§4.4) |
| 17 | v0.4 sürüm notları bağlantıları | PASS (TR raporu dışında EN raporu hariç) | TR release notes → bu rapor ve diğer tüm bağlantılar çözülür; EN release notes'un tek sorunu eksik EN raporu (§4.1) |

**Genel:** Testler, sürüm/lock dosyaları, SBOM içeriği/şeması/CI entegrasyonu ve 30 çiftlik iki dilli set (bu rapor öncesinde) doğru. Kritik veya orta-yüksek önemli bir kod/SBOM hatası bulmadım. Kalan sorunlar: (1) bu raporun İngilizce karşılığının olmaması ve EN release notes'taki iki kırık bağlantı (yayın öncesi kapatılmalı), (2) birkaç yanlış dile giden belge bağlantısı, (3) ARCHITECTURE başlığındaki eski sürüm, (4) küçük çeviri kalıntısı.

## 2. Çalıştırma özetleri

Kök test çıktısı: 7, 0, 5, 4, 2, 9, 3, 1 test hedefleri; toplam **31/31**, exit 0 (Windows). README `:101-102` ve release notes `:52` "Windows 31 / Unix 32" diyor; fark `#[cfg(unix)]` testinden geliyor. Windows'ta bu test derlenmez; Unix'te toplam 32 olur. Lab **14/14**; tüm clippy/fmt kontrolleri exit 0. Fuzz lock: `sable 0.4.0-alpha.1`, `libfuzzer-sys 0.4.7`, metadata exit 0. Uzun fuzz/SMT çalıştırılmadı.

`python scripts/generate_sbom.py --output <geçici>` exit 0; çıktı: `wrote ... (114 components, 115 dependency nodes, root pkg:cargo/sable@0.4.0-alpha.1)`. Geçici dosya karşılaştırıldıktan sonra silindi.

## 3. SBOM incelemesi

### 3.1 Üretim ve şema

`scripts/generate_sbom.py` standart kütüphane dışında bağımlılık kullanmıyor. `cargo metadata --format-version 1 --locked` çalıştırıp `packages`, `resolve.nodes` ve `workspace_members` üzerinden CycloneDX 1.5 JSON üretiyor. Kök bileşen `metadata.component`; diğer paketler `components` altında. `metadata.tools.components` 1.5 biçiminde; `serialNumber` `urn:uuid:...`, `version=1`, `bomFormat=CycloneDX`, `specVersion=1.5`. Bütün bileşenlerde `bom-ref`, `name`, `version`, `purl`, `type`, `licenses` var; hiçbir alan eksik değil.

Resmi CycloneDX `bom-1.5.schema.json` (GitHub CycloneDX/specification master, inceleme sırasında indirildi) `jsonschema 4.26.0` Draft7Validator ile denendi: **0 hata**. (Şema yerel olarak pinlenmiş bir dosya değil, çalışma anında resmi kaynaktan alındı; bu doğrulama SPDX lisans ifadelerinin anlamsal doğruluğunu değil şema uygunluğunu kontrol eder.)

### 3.2 Sayılar, lisanslar, grafik

- Kök: `pkg:cargo/sable@0.4.0-alpha.1`, `type=application`; `components`: **114**, `dependencies`: **115** (kök + 114); tüm `bom-ref`'ler tekil.
- Lisans: **114/114** bileşende `licenses: [{"expression": ...}]` var. Dağılım: `MIT OR Apache-2.0` 73, `Apache-2.0 OR MIT` 23, `BSD-3-Clause` 4, `MIT` 3, `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` 3, `Apache-2.0` 2, `BSD-2-Clause OR Apache-2.0 OR MIT` 2, diğer tekil ifadeler 4. `MIT/Apache-2.0` → `MIT OR Apache-2.0` normalizasyonu çalışıyor.
- Grafik: 115 dependency node'un tamamı bileşen/kök referanslarıyla eşleşiyor; sarkan `dependsOn` yok; **217 kenar**; kökten erişilebilirlik **115/115**; kopya `bom-ref` yok. Yani grafik tutarlı ve tam.
- Tarayıcı/araç bileşenleri dışarıda bırakılmamış; Cargo'nun root çözümündeki tüm paketler (dev-dependencies ve platforma özgü paketler dâhil) listede. Bu, `scripts/generate_sbom.py:7-8` açıklamasıyla uyumlu.

### 3.3 Yeniden üretim ve CI

Script geçici dosyaya tekrar çalıştırıldı; commit'li `sbom.cdx.json` ile karşılaştırmada `serialNumber` (rastgele UUID) ve `metadata.timestamp` (o anki zaman) farklı, bunun dışındaki tüm alanlar (kök, 114 bileşen, lisanslar, 115 node, 217 kenar) **birebir aynı**. Yani yapı korunuyor; yalnız bu iki alan her üretimde değişiyor. `SOURCE_DATE_EPOCH` timestamp'i sabitleyebilir; `serialNumber` yine rastgele UUID olduğundan dosya bayt-bayt tekrar üretilebilir değildir. Belgeler "tekrarlanabilir derleme yok" diyor; bu bir hata değil, bilinmesi gereken sınırdır.

`.github/workflows/ci.yml:52-59`: `python3 scripts/generate_sbom.py --output sbom.cdx.json` ve `actions/upload-artifact@v4` (`name: sable-cyclonedx-sbom`, `path: sbom.cdx.json`) doğru. Artifact adı ve yolu script çıktısıyla uyumlu; `contents: read` yeterli (artifact yüklemesi `GITHUB_TOKEN` yazma izni gerektirmez). Not: CI SBOM'u yeniden üretip yükler ama commit'li `sbom.cdx.json` ile karşılaştırmaz; commit'li anlık görüntünün bayatlaması sessizce mümkündür. İsteğe bağlı iyileştirme: `git diff --exit-code -- sbom.cdx.json` (veya üretimi ayrı bir dosyaya yazıp karşılaştırma) adımı.

## 4. Belgeler, çeviriler, Unix testi

### 4.1 Eşleşmeler, dil değiştiricileri ve bağlantılar

İnceleme başında 60 `.md` dosyası vardı ve tamamı **30 çift** oluşturuyordu: kök `README.md ↔ README.tr.md`; `fuzz/README.md ↔ fuzz/README.tr.md`; `tests/vectors/README.md ↔ tests/vectors/README.tr.md`; diğer ana belgeler `*.md ↔ *.en.md` (CHANGELOG, SECURITY, sürüm notları v0.1–v0.4, `docs/ARCHITECTURE|FORMAT|ROADMAP|THREAT_MODEL`, `lab/README`, `lab/analysis/README`, `lab/docs/*`, `lab/docs/research/*`). Eksik karşılık yok. Her dosyanın ilk 12 satırında diğer dile giden bir bağlantı var ve **60/60** doğru karşılığa işaret ediyor; Her iki dilde de diğer dile giden dil değiştirici bağlantı kullanılmış.

Tüm göreli bağlantı taraması (kod blokları/satır içi kod dışarıda; HTTP(S) dâhil değil): inceleme başında 330 göreli bağlantı, 4 eksik — hepsi v0.4 sürüm notlarından doğrulama raporlarına: TR notları `independent-verification-v0.4.md` (2 kez), EN notları `independent-verification-v0.4.en.md` (2 kez). Bu rapor oluşturulunca TR hedefi oluştu; **kalan tek kırık bağlantı, bu raporun İngilizce karşılığıdır** (`RELEASE_NOTES_v0.4.0-alpha.1.en.md:70,103`). Yalnızca bu dosyayı oluşturma kısıtı nedeniyle `independent-verification-v0.4.en.md` eklenemedi. Yayından önce İngilizce karşılık (dil değiştiricisiyle) eklenmeli; aksi hâlde "her belgenin iki karşılığı var" iddiası ve EN release notes'un iki bağlantısı kırık kalır. Ek olarak sürüm notlarındaki "üç bağımsız doğrulama raporu" kapsam ifadesi, v0.4 raporu eklenince "dört" olmalıdır.

### 4.2 Çeviri teknik doğruluğu

Otomatik karşılaştırma (tüm 30 çift): başlık sayıları her çiftte aynı (eksik bölüm/paragraf işareti yok); 64+ haneli hex sabitleri/hash'leri, sürüm numaraları ve CLI flag'leri büyük ölçüde birebir; fenced kod bloklarında teknik token farkı yalnız `FORMAT` çevirisindeki değişken adının çevrilmesinden kaynaklanan bir farktı (sabit değil). Rastgele örnekler:

- README.md ↔ README.tr.md: v0.4.0-alpha.1, Windows 31 / Unix 32 test, 115 ACVP, 14 lab testi, `--sign`, `--from`, `--passphrase-file`, `--force`, `sbom.cdx.json` komutu ve dalek sürümleri (3.0.0/3.0.0/5.1.0) aynı.
- `tests/vectors/README.md` ↔ `README.tr.md`: commit `c719d09…`, beş dosya yolu, 25/25/10 ve 25/15/15 sayıları, iki SHA-256 özeti (`eaaf6550…bdefa`, `dac4e08b…d0a59`) birebir aynı.
- v0.4 release notes TR/EN: 31/32 test, 115 ACVP, 0600, SBOM adı/artifact adı, sürüm ve bağlantılar aynı; anlamlı bir eksik paragraf görülmedi.
- CHANGELOG üst bölümü TR/EN: SBOM, 0600 testi, 31/32 sayıları ve dosya adları eşleşiyor.

**Yanlış dile giden / tutarsız bağlantılar (düşük):** İngilizce README'nin üst kısmındaki `Security policy → SECURITY.md` (`README.md:10`), `Threat model → docs/THREAT_MODEL.md` (`:11`) ve `docs/FORMAT.md` (`:75`) İngilizce karşılıkları varken Türkçe dosyalara gidiyordu; aynı README'nin Documentation bölümü `SECURITY.en.md`, `docs/THREAT_MODEL.en.md`, `docs/FORMAT.en.md` kullanıyor. Ters yönde `README.tr.md:110` `tests/vectors/README.md` (İngilizce ana dosya) diyordu, oysa `tests/vectors/README.tr.md` var; `lab/README.md:105` kök `README.md` diyordu, `README.tr.md` var. Eski Türkçe sürüm notlarında da (`RELEASE_NOTES_v0.1.0-alpha.1.md:195`, `v0.2:243`, `v0.3:38,159,162-163`) İngilizce ana README/fuzz/vektör dosyalarına giden bağlantılar kalmıştı. Bunlar dil tutarlılığı kusuruydu; düzeltildi.

**Küçük çeviri kalıntıları (düşük):** `docs/ARCHITECTURE.en.md:76,78` İngilizce kod bloğunda `alıcı_pk` / `alıcı_ek` adlarını kullanıyor (Türkçe değişken adı; işlevsel etkisi yok). `CHANGELOG.en.md:85` İngilizce bölümde `RELEASE_NOTES_v0.3.0-alpha.1.md` adını anıyor (İngilizce karşılığı `.en.md`); kozmetik.

### 4.3 Unix izin testi

`tests/roundtrip.rs:393-409`: `#[cfg(unix)] #[test] fn identity_file_permissions_are_private_on_unix()`. `tempfile::tempdir()` içinde `write_identity_file(&path, &identity, "dogru-parola-123", params)` çağırıp `metadata(&path).permissions().mode() & 0o777` değerinin **0o600** olduğunu doğruluyor. Üretim kodu (`src/identity.rs`, `write_identity_file`) temp dosyaya Unix'te `set_permissions(0o600)` uygulayıp `persist` ile hedefe taşıyor; `persist` Unix'te yeniden adlandırmadır ve izni korur. Test Windows'ta `#[cfg(unix)]` nedeniyle derlenmez; bu makinede çalıştırılamadı (yalnız statik inceleme). `.github/workflows/ci.yml` Ubuntu'da `cargo test --all-targets` ve `cargo test --doc` çalıştırdığından bu test Linux CI'da derlenip koşacaktır; Windows 31 / Unix 32 sayısı `cfg(unix)`’in eklediği bu tek testle tutarlıdır. CI'da bu adımın gerçekten geçtiği bu ortamda gözlemlenemedi.

### 4.4 Sürüm tutarlılığı

- `Cargo.toml:3`, kök `Cargo.lock` (`sable 0.4.0-alpha.1`), `fuzz/Cargo.lock` (`sable 0.4.0-alpha.1`) uyumlu; fuzz metadata `--offline --locked` exit 0.
- README/README.tr/SECURITY(.en)/THREAT_MODEL(.en)/ROADMAP(.en)/CHANGELOG(.en)/v0.4 release notes(.en) v0.4.0-alpha.1 üzerinde anlaşıyor. README'lerin test sayıları (Windows 31, Unix 32) gözlenen/çıkarılan sayılarla doğru.
- **Bulgu (düşük):** `docs/ARCHITECTURE.md:5` ve `docs/ARCHITECTURE.en.md:5` başlık durum satırı hâlâ `v0.2.0-alpha.1` diyor; oysa aynı dosyaların §6 başlığı `v0.4.0-alpha.1` ve test/doğrulama bölümleri v0.4'ü anlatıyor. İki dilde de v0.4.0-alpha.1 yapılmalı.

## 5. Kalan riskler ve öneriler

1. **(Yayın öncesi, düşük-orta)** `lab/docs/research/independent-verification-v0.4.en.md` eklenmeli; `RELEASE_NOTES_v0.4.0-alpha.1.en.md:70,103` kırık bağlantıları bu şekilde kapanır. Bu rapor yalnızca Türkçe olarak oluşturulabildi (tek dosya kısıtı). EN release notes kapsam listesindeki "üç" rapor ifadesi de dört olacak şekilde güncellenmeli.
2. **(Düşük)** Yanlış dile giden bağlantılar düzeltilmeli: `README.md:10-11,75`; `README.tr.md:110`; `lab/README.md:105`; eski TR sürüm notlarındaki `README.md`/`tests/vectors/README.md`/`fuzz/README.md` bağlantıları (`v0.1:195`, `v0.2:243`, `v0.3:38,159,162-163`).
3. **(Düşük)** `docs/ARCHITECTURE.md:5` ve `.en.md:5` sürümü `v0.4.0-alpha.1` yapılmalı. `docs/ARCHITECTURE.en.md:76-78` içindeki `alıcı_pk/alıcı_ek` adları İngilizceye çevrilebilir (kozmetik).
4. **(Düşük, isteğe bağlı)** CI'da SBOM'un commit'li sürümle eşitliğini kontrol eden bir diff adımı yok; `git diff --exit-code -- sbom.cdx.json` eklenebilir. SBOM'un `serialNumber`/`timestamp` nedeniyle bayt-bayt tekrar üretilebilir olmadığı biliniyor; bu, mevcut "reproducible build yok" sınırıyla çelişmiyor.
5. **Kapsam sınırları:** Unix izin testi bu Windows makinede çalıştırılamadı; yalnız `cfg(unix)` ve CI komutu incelendi. Uzun fuzz/SMT çalıştırılmadı; GitHub Actions'ın bu sürümdeki gerçek koşusu bu ortamda görülmedi. SBOM şema doğrulaması resmi CycloneDX 1.5 şemasıyla yapıldı; SPDX ifadelerinin anlamsal doğruluğu ayrıca araçla kontrol edilmedi. v0.4 kriptografik kodu değiştirmez; önceki raporlardaki alpha riskleri (bağımsız denetim yok, imza isteğe bağlı, PKI/iptal/tazelik yok, kütüphane düzeyinde kısmi çıktı, yan kanal/fuzzing kampanyası yok, SL-128 deneysel) aynen geçerlidir.

**Sonuç:** Testler, clippy/fmt, lock dosyaları, SBOM içeriği/şeması/yeniden üretimi, CI SBOM adımı ve (bu rapor öncesi) 30 çiftlik iki dilli belge seti başarıyla doğrulandı. Kritik veya orta-yüksek önemli kod/SBOM hatası yoktur. Kalan iş, bu raporun İngilizce karşılığı ile yukarıdaki küçük belge düzeltmeleridir. Testlerin, ACVP vektörlerinin veya SBOM'un varlığı güvenlik kanıtı değildir.

---

## Addendum — düzeltme doğrulaması (2026-12-20, 03:10–03:12 +03:00)

**Durum:** `main`, `HEAD = 3a495d5`; düzeltmeler commit edilmemiş çalışma ağacında. Bu addendum'da yalnızca bu rapor dosyası değiştirildi: kısa İngilizce bağlantısı (dil değiştiricisi) eklendi ve bu bölüm yazıldı. Yukarıdaki ilk-tur PASS/FAIL tablosu ve "Kalan riskler" bölümü ilk inceleme anını kaydeder; güncel durum aşağıdaki gibidir.

| Önceki bulgu | Son hâlin doğrulaması | Sonuç |
|---|---|---|
| EN doğrulama raporu eksik / 2 kırık bağlantı | `lab/docs/research/independent-verification-v0.4.en.md` mevcut ve başındaki dil değiştiricisi Türkçe rapora gidiyor. Bu raporun başına da İngilizce rapora giden dil değiştiricisi eklendi. Artık **62 `.md`, 31 tam çift, 62/62 doğru dil değiştirici**; bu eklemeyle toplam **332 göreli bağlantı, 0 eksik**. EN release notes'un iki rapor bağlantısı da çözülüyor. Release notes kapsamı TR/EN "dört bağımsız doğrulama raporu" diyor. | **PASS** |
| Yanlış dile giden README/bağlantılar | `README.md:10-11` artık `SECURITY.en.md` ve `docs/THREAT_MODEL.en.md`; `:75` `docs/FORMAT.en.md`. `README.tr.md:110` `tests/vectors/README.tr.md`; `lab/README.md:105` `../README.tr.md`. Eski TR sürüm notları ve EN karşılıkları uygun dile yönlendirilmiş. Otomatik taramada kalan "farklı dil" adayları yalnızca sürüm notlarındaki kasıtlı iki dilli bağlantı çiftleri (ör. `README.md` / `README.tr.md` birlikte listelenmesi). | **PASS** |
| ARCHITECTURE başlığı eski sürüm; çeviri kalıntıları | `docs/ARCHITECTURE.md:5` ve `docs/ARCHITECTURE.en.md:5` artık `v0.4.0-alpha.1`. `ARCHITECTURE.en.md:76,78` `recipient_pk` / `recipient_ek`; `docs/FORMAT.en.md:228` `final_flag` kullanıyor. İngilizce belgelerdeki inline sürüm notu adları `.en.md` olmuş. | **PASS** |
| SBOM determinizmi ve CI drift kontrolü | `scripts/generate_sbom.py:58-68` `uuid5(NAMESPACE_URL, "sable-sbom:" + sha256(paket kümesi))` ile deterministik `serialNumber` üretiyor; `metadata.timestamp` kaldırılmış. Script iki kez geçici dosyaya çalıştırıldı: iki çıktı ve commit'li `sbom.cdx.json` **bayt-özdeş** (SHA-256 `F00296458DA4DCD846F80977770529C6D3C4DF47B4D03934F645810810C37548`; `serialNumber=urn:uuid:b9e93dc2-5c2a-5453-ac36-ec8bc0f34ffb`). Resmi CycloneDX 1.5 şeması + `jsonschema 4.26.0` ile **0 hata**; 114 bileşen / 115 node korunuyor. `.github/workflows/ci.yml:55-56` "Check committed SBOM is current" → `git diff --exit-code -- sbom.cdx.json` adımı eklenmiş. | **PASS** |

**Testler:** Önceki turda koşulan kök **31/31** (Windows) ve lab **14/14**, clippy/fmt sonuçları bu turda değiştirilmedi; düzeltmeler yalnızca belge, SBOM betiği/çıktısı ve CI adımına dokunduğundan testler yeniden koşulmadı (talep üzerine). Unix'e özel izin testi bu Windows makinede yine çalıştırılamaz; Ubuntu CI kapsamındadır.

**Kalan durum:** İlk turdaki düşük bulguların tamamı kapatıldı; SBOM artık bayt-özdeş üretiliyor ve CI bunu denetliyor. Yeni bir sorun bulunmadı. Genel alpha riskleri ve önceki kapsam sınırları (bağımsız denetim yok, imza isteğe bağlı, yan kanal/fuzzing kampanyası yok, SL-128 laboratuvarı deneysel, GitHub Actions koşuları bu ortamda gözlemlenmedi) aynen geçerlidir; testlerin/ACVP'nin/SBOM'un varlığı güvenlik kanıtı değildir.
