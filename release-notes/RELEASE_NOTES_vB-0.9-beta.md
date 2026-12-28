# Sable vB-0.9 Beta (Johnny Bravo) — BETA / sürüm adayı sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_vB-0.9-beta.en.md)

**Tarih:** 21 Aralık 2026
**Etiket:** `vB-0.9-beta`
**Cargo sürümü:** `0.9.0-beta.1`
**Durum:** **BETA / sürüm adayı — bağımsız denetim yok, üretimde kullanmayın.**

Beta hattının **son sürümü ve v1.0 öncesi sürüm adayı**. Yeni özellik yoktur; yalnızca
tedarik zinciri sağlamlaştırması, sürüm adayı kontrol listesi, test regresyonları ve
belge dondurma yapılmıştır. Tel biçimi, kimlik biçimi, kriptografik yapı, CLI davranışı
ve JSON sözleşmesi vB-0.8 Beta (Edd) ile aynıdır.

## 1. vB-0.9 kapsamı

- **Yeni özellik yok:** yeni komut, biçim, primitif, bağımlılık veya API değişikliği
  eklenmedi.
- **GitHub Actions pinleme:** `ci.yml` ve `fuzz.yml` içindeki tüm `uses:` satırları
  40 karakterli commit SHA'sına sabitlendi; hangi sürüm olduğu satır sonu yorumunda
  belirtildi (actions/checkout v4, Swatinem/rust-cache v2, rustsec/audit-check v2.0.0,
  EmbarkStudios/cargo-deny-action v2.1.5, actions/upload-artifact v4,
  dtolnay/rust-toolchain stable/nightly).
- **cargo-fuzz sürümü:** `fuzz.yml` içinde `cargo-fuzz 0.13.2` sürümüne pinlendi ve
  `--locked` kullanıldı.
- **Sürüm adayı kontrol listesi:** yeni
  [`docs/RELEASE_CHECKLIST.md`](../docs/RELEASE_CHECKLIST.md) /
  [`English`](../docs/RELEASE_CHECKLIST.en.md): dondurma kapsamı, yerel doğrulamalar,
  yayın günü adımları, dondurulan bilinen sınırlar ve v1.0'a kalan açık kapılar.
- **v1.0 ayrı sürüm:** `Sable v1.0 Stable Untested` bu sürümle otomatik yayınlanmaz;
  giriş kapısı hâlâ açıktır.

## 2. Sable Lab vB-0.9

- Lab sürümü **Johnny Bravo** adıyla aynı gün ve aynı `vB-0.9-beta` etiketiyle
  eşzamanlı yayınlanır: <https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.9-beta>
- Yeni özellik yoktur; `sl128` sürümü 0.2.2 ve SL-128 v0.2 tasarımı değişmez.
- Lab test sayısı **19** (7 kütüphane + 12 entegrasyon); Python referansı 9/9.

## 3. Sürüm adı

- vB-0.9 Beta karakteri: **Johnny Bravo**.
- v0.1 (Finn the Human) … v0.9 (Bubbles), vB-0.1 (Mordecai), vB-0.2 (Rigby),
  vB-0.3 (Darwin Watterson), vB-0.4 (Benson), vB-0.5 (Courage), vB-0.6 (Bloo),
  vB-0.7 (Ed), vB-0.8 (Edd) ve vB-0.9 (Johnny Bravo) adları korunur.
- Takma adlar hayran seçimidir; Cartoon Network/Warner Bros. Discovery ile ortaklık
  veya onay ima edilmez.

## 4. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri (Sable Rust) | **Windows'ta 38, Unix'te 39** (12 birim + 5 ACVP + 4 CLI + 2 sağlamlık + 9 uçtan uca + 3 imzalı konteyner + 1 deterministik KAT + 1 JSON sözleşme + 1 doküman; Unix'e özel izin testi dahil) |
| Test Me v2 smoke | **43 kontrol** (`scripts/test_me.py`; tam JSON alan kümeleri, tipler, hex ve hata çıktısı) |
| ACVP vektörleri | **115 vaka** |
| Sable Lab testleri | **19/19** (7 kütüphane + 12 entegrasyon); Python referansı 9/9 |
| JSON/uyumluluk | `JSON_CONTRACT` + `COMPATIBILITY` dondurma adayı; sözleşme testi değişmedi |
| SBOM | CycloneDX 1.5; 139 bileşen / 140 düğüm; yapısal + şema doğrulaması; kök `0.9.0-beta.1` |
| Paketleme | `sable-vB-0.9-beta-windows-x86_64-gnu.zip`, `RELEASE_MANIFEST.json`, `SHA256SUMS`, SBOM (yayınla birlikte) |
| Tekrarlanabilir binary | `cbfbd61ef0005ce957b1f736f742cd3b6b2fd89bee290cd06762397fbc844642` — 1.375.744 B; iki build bayt-özdeş (kontrollü aynı ortam) |
| Fuzz hedefleri | Altı hedef: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations` |
| Clippy (`-D warnings`) / fmt | Sable ve Lab temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| GitHub CI (Sable) | test, audit, deny, reproducible, windows-test; SBOM şema/paketleme smoke'u |
| GitHub CI (sable-lab) | fmt, clippy, test, Python referansı, bağlantı kontrolü |
| Bağımsız doğrulama | [docs/research/independent-verification-vB-0.9.md](../docs/research/independent-verification-vB-0.9.md) |

## 5. v1.0'a kalan açık kapılar

v1.0 etiketi bu sürümle verilmez. v1.0 giriş kapısı ve aşağıdaki açık maddeler
[`docs/ROADMAP_v1.0_STABLE_UNTESTED.md`](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md) /
[English](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md) belgesinde değerlendirilir:

- **Lisans kararı:** henüz lisans seçilmedi; tüm haklar saklıdır. Ticari/kamuya açık
  dağıtım öncesi açık karar.
- **Dış değerlendirme:** bağımsız test/geri bildirim daveti (Test Me v2) ve bağımsız
  güvenlik incelemesi/denetim yoktur.
- **Kapsam:** uzun/çoklu ortam fuzz kampanyası, SMT/formel doğrulama, kapsamlı yan kanal/
  maskeleme ve genişletilmiş bellek kilit kapsamı yoktur.
- **Yayın altyapısı:** kod imzası, imzalı checksum ve SLSA provenance yoktur; yalnız
  Windows x86_64 GNU binary'si yayınlanır.
- **Ayrı sürüm:** v1.0 sürüm notu, başlığı ve giriş kapısı kontrol listesi ayrıca
  doldurulmalıdır.

## 6. Bilinen sınırlar (donduruldu)

- **BETA / sürüm adayı; bağımsız denetim yok.** "Son beta" güvenlik onayı değildir.
- JSON sözleşmesi ve uyumluluk matrisi dondurma adayıdır; v1.0 öncesi API'lerde geriye
  uyumluluk garantisi yoktur; bu belge güvenlik/üretim iddiası değildir.
- Yan kanal probları keşifseldir; tek makine/derleyici, sınırlı örnek, kanıt değil.
  Bağımsız ölçüm/uzman incelemesi yoktur.
- Bellek kilitleme yalnızca kısa ömürlü tamponlarla sınırlıdır ve en iyi çaba
  düzeyindedir; uzun ömürlü anahtarlar, Argon2id belleği ve ara shared/IKM tamponları
  kilitli değildir.
- Yayınlanan artefakt yalnız Windows x86_64 GNU binary'sini içerir; başka platformlar
  için ayrı derleme gerekir. Kod imzası, imzalı checksum ve SLSA provenance yoktur.
- Tekrarlanabilirlik yalnızca kontrollü aynı ortamda doğrulandı; ortamlar arası
  garanti değildir.
- Kapsamlı/uzun fuzz kampanyası yoktur; Test Me dar bir black-box duman testidir.
- KAT'ler deterministik regresyon vektörleridir; güvenlik kanıtı veya resmi ACVP
  sertifikasyonu değildir.
- v1.0 Stable Untested yalnızca yol haritasıdır; "Untested" dışarıdan bağımsız test
  yapılmadığını açıkça belirtir.

## 7. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [release-notes/README.md](README.md) / [release-notes/README.en.md](README.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/RELEASE_CHECKLIST.md](../docs/RELEASE_CHECKLIST.md) / [English](../docs/RELEASE_CHECKLIST.en.md)
- [docs/JSON_CONTRACT.md](../docs/JSON_CONTRACT.md) / [English](../docs/JSON_CONTRACT.en.md)
- [docs/COMPATIBILITY.md](../docs/COMPATIBILITY.md) / [English](../docs/COMPATIBILITY.en.md)
- [docs/TEST_ME.md](../docs/TEST_ME.md) / [docs/TEST_ME.en.md](../docs/TEST_ME.en.md)
- [docs/RELEASE_PROCESS.md](../docs/RELEASE_PROCESS.md) / [English](../docs/RELEASE_PROCESS.en.md)
- [docs/SIDE_CHANNEL.md](../docs/SIDE_CHANNEL.md) / [English](../docs/SIDE_CHANNEL.en.md)
- [docs/ROADMAP_v1.0_STABLE_UNTESTED.md](../docs/ROADMAP_v1.0_STABLE_UNTESTED.md) /
  [English](../docs/ROADMAP_v1.0_STABLE_UNTESTED.en.md)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [Sable Lab vB-0.9-beta](https://github.com/Edipcm-hash/sable-lab/releases/tag/vB-0.9-beta)
- [Bağımsız doğrulama raporu](../docs/research/independent-verification-vB-0.9.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
