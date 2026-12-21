# v1.0 Stable Untested — giriş kapısı ve sürüm kontrol listesi

> **Türkçe** | [English](V1_RELEASE_CHECKLIST.en.md)

**Sürüm:** `Sable v1.0 Stable Untested` · Cargo `1.0.0` · etiket `v1.0.0`
**Durum:** biçim/API dondurulmuş, **dışarıdan test edilmemiş ve bağımsız denetlenmemiştir**;
üretimde kullanmayın.

Bu belge vB-0.9 sonrası v1.0 giriş kapısının kanıtlarını ve son sürüm adımlarını kaydeder.
"Stable", biçim/API uyumluluğu ve sürüm disiplini hedefidir; güvenlik sertifikası değildir.

## 1. Kapsam ve dondurma

- [x] vB-0.1–vB-0.9 beta çıkış kriterleri tamamlandı; v1.0 için yeni komut, tel biçimi,
  kimlik biçimi, primitif veya JSON alanı eklenmedi. Tel v1/v2, kimlik v1/v2 ve CLI JSON
  sözleşmesi vB-0.8'den beri dondurma adayıydı; **v1.0'da donduruldu**.
- [x] v1.0 değişiklikleri: parça başına kilitli tampon ayırmayı kaldıran ve AEAD'yi
  kilitli tamponda yerinde yapan performans optimizasyonları; `--force` için dizin/bağlantı
  çıktı reddi; anahtar yazıcılarında üzerine yazmama; Argon2id çalışma bloklarının açık
  sahiplikle sıfırlanması ve AES tur anahtarının `zeroize` özelliğiyle temizlenmesi;
  sürüm paketleme/checksum, SBOM doğrulama, tekrarlanabilirlik ve test sağlamlaştırması.
- [x] Ayrıntılı uyumluluk matrisi: [COMPATIBILITY.md](COMPATIBILITY.md) /
  [English](COMPATIBILITY.en.md). JSON sözleşmesi: [JSON_CONTRACT.md](JSON_CONTRACT.md) /
  [English](JSON_CONTRACT.en.md).

## 2. Yerel doğrulama

- [x] Windows testleri: **38 test** (12 birim + 5 ACVP + 4 CLI + 2 sağlamlık + 9 uçtan
  uca + 3 imzalı konteyner + 1 deterministik KAT + 1 JSON sözleşme + 1 doküman); Unix'te
  39 (Unix'e özel izin testi dahil). `cargo test --doc` 1/1.
- [x] `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, Linux hedefi
  `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline`,
  `cargo deny check` temiz (12 duplicate uyarısı).
- [x] ACVP **115 vaka**; deterministik KAT'ler; JSON sözleşme testi; Test Me v2
  **43 kontrol** PASS.
- [x] SBOM: CycloneDX 1.5, kök `sable@1.0.0`, **139 bileşen / 140 düğüm**, yapısal +
  resmi şema doğrulaması; kök-yalnız/bozuk tip/ulaşılamayan graf reddi elle doğrulandı.
- [x] Tekrarlanabilir derleme: iki build de
  `a14bdafe0e8c91027d1d92439b012153971ab05b73c665408b04bf32dbb80485`,
  **1.379.840 bayt** (kontrollü aynı makine/araç zinciri).
- [x] v1.0 performans notu ve ham A/B kanıtı:
  [v1.0-performance-notes.md](research/v1.0-performance-notes.md) /
  [English](research/v1.0-performance-notes.en.md). 7 dönüşümlü proses çiftinde
  1–32 MiB: encrypt +3,5–10,1%; decrypt +33,3–135,3% (in-memory, tek makine).
- [x] Güvenlik incelemesi bulguları ele alındı: dizin çıktısı, CRLF checksum, bellek
  iddiaları, paketleme tutarlılığı, SBOM grafı, anahtar yarışı; ayrıntı ve kalan riskler
  sürüm notlarında. **Kritik/yüksek açık bulgu yok** (proje içi inceleme; dış denetim değil).
- **Bağımsız doğrulama:** [v1.0 raporu](research/independent-verification-v1.0.md) /
  [English](research/independent-verification-v1.0.en.md); TR/EN rapor ve son link
  taraması yayın adımında doğrulanır.
- **Göreli bağlantılar:** yayın adımında tüm belgelerde 0 eksik olmalıdır.

## 3. v1.0 giriş kapısı

- [x] Tüm beta çıkış kriterleri tamamlandı; yeni özellik eklenmedi (yalnız düzeltme,
  sağlamlaştırma, performans ve belge).
- [x] Windows/Unix testleri, ACVP, deterministik KAT'ler ve Test Me geçiyor.
- [x] Uyumluluk matrisi ve JSON sözleşmesi yazılı; v1.0'da donduruldu.
- [x] Proje testlerinde bilinen kritik/yüksek açık yok; kalan sorunlar sürüm notlarında
  önem dereceli listeli (iç inceleme, bağımsız denetim değil).
- **Bağımsız doğrulama raporu ve "dışarıdan denetlenmedi" uyarısı:** yayın notuna ve
  README'ye işlenir; TR/EN rapor yayın adımında doğrulanır.
- [x] SBOM güncel ve şema doğrulamalı; `cargo deny` geçiyor; lockfile'lar güncel.
- **SHA-256 kaydı:** kontrollü tekrarlanabilir derleme geçti; arşiv/SBOM/manifest
  SHA-256 değerleri yayın günü `RELEASE_MANIFEST.json` ve `SHA256SUMS` ile belgelenir.
- [x] Sürüm notları `release-notes/` altında; README, TEST_ME, ROADMAP, THREAT_MODEL,
  SECURITY ve changelog güncel.
- [x] Test Me v2 yayında; geri bildirim için GitHub issue/PR kanalı açık.
- **Başlık:** `Sable v1.0 Stable Untested`; gövdede "dışarıdan test edilmedi, üretimde
  kullanmayın" uyarısı açıkça yer alır (yayın adımında doğrulanır).

## 4. Bilinen sınırlar (v1.0'da da açık)

- **Lisans seçilmedi:** tüm haklar saklıdır; ticari/kamuya açık kullanım için lisans
  kararı ayrıca verilmelidir. Bu sürüm bir kullanım hakkı vermez.
- **Dış test/denetim yok:** "Stable Untested" etiketi güvenlik onayı değildir; bağımsız
  dış test, denetim, dış ölçüm veya sertifikasyon yoktur.
- **Kod imzası/SLSA yok:** yalnız Windows x86_64 GNU binary'si yayınlanır; diğer
  platformlar için ayrı derleme gerekir.
- **Kapsam:** uzun/çoklu ortam fuzz, SMT/formel doğrulama, kapsamlı yan kanal/maskeleme,
  genişletilmiş bellek kilidi, Windows ACL/DPAPI/TPM/HSM yoktur.
- **Bellek:** kısa ömürlü kilitli tamponlar ve sıfırlama en iyi çaba düzeyindedir; GHASH/
  Polyval, HKDF/HMAC iç durumu ve bağımlılık kopyaları temizlenme garantisi dışındadır.
- **Argon2id/performans:** ölçüm tek makine, tek platform ve in-memory API içindir.

## 5. Sürüm günü adımları

1. Temiz çalışma ağacı; `v1.0.0` etiketi HEAD'i gösterir; `v1.0.0` sürümü Cargo
   `1.0.0` ile eşleşir.
2. `python scripts/package_release.py --tag v1.0.0 --binary target/repro-a/release/sable.exe`
   → LF `SHA256SUMS`, dört varlık; `check_reproducible.py --offline --bundle-dir ...`
   arşiv içi binary/SBOM/manifest ve checksum tutarlılığını doğrular.
3. GitHub Actions CI ve Lab CI yeşil; Sable release'i normal kanalda (prerelease değil),
   başlık `Sable v1.0 Stable Untested`; Lab eşzamanlı `v1.0.0`.
4. Dört varlık yüklenir; indirilen kopyaların SHA-256 değerleri doğrulanır.
5. Sürüm notu ve README "dışarıdan test edilmedi" uyarısını ve bilinen sınırları taşır.

Bu belge bir garanti, hukuki lisans veya bağımsız denetim değildir.
