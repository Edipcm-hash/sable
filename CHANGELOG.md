# Değişiklik Günlüğü

Bu proje [Semantic Versioning](https://semver.org/) yaklaşımını izlemeyi hedefler;
1.0.0 öncesi biçim ve API'lerde geriye uyumluluk garantisi verilmez.

## [Araştırma hattı — Unreleased] — 2026-12-20

Üretim Sable sürümü **değişmedi**; yalnızca `lab/` araştırma hattı geliştirildi.

### Eklendi

- [lab/docs/LITERATURE.md](lab/docs/LITERATURE.md): kaynaklı literatür sentezi,
  saldırı/savunma tablosu ve SL-128 değerlendirmesi.
- [lab/docs/research/](lab/docs/research/): dört odaklı kaynaklı not (GFN, ARX
  kriptanalizi, anahtar programı/tasarım, ileri saldırılar).
- `sl128 survey`: çok örnekli çığ, tur ortalaması ve 128×128 bit etki matrisi.
- `lab/analysis/`: `f_probe.py`, `verify_trail.py`, `rx_empirical.py`,
  `cascada_sl128.py`, `cascada_targeted.py`, `cascada_rx_probe.py` ve kurulum notları.
- Yeni entegrasyon testi: bit etki matrisinin dengeli olduğunu kontrol eder (toplam 13 test).

### Bulgular (araştırma; güvenlik iddiası değil)

- 32 rastgele anahtar/blokta düz metin çığ ortalaması 63.893/128; bit etki matrisi
  ortalaması 0.5000 (rastgele Binom(64, 0.5) ile uyumlu).
- F için `Δx=0x80000000 → 0x80c488c0` diferansiyeli p≈0.006–0.009 (9 anahtarda aynı);
  F non-injektiftir (çakışma örnekleri bulundu).
- CASCADA ile 2 turda ağırlık 7 karakteristik: `(80000000,0,0,0) → (0,0,80000000,80c488c0)`;
  ampirik p≈0.00777 ile doğrulandı. 32 tur için saldırı değildir.
- Ampirik RX taraması (sabit anahtar, α=0, 1–3 tur) bu örneklemde sinyal vermedi.
- Tüm-girdi optimal 2 tur ve sabit girdili 3 tur aramaları zaman aşımına uğradı;
  sınırlar [lab/docs/ANALYSIS.md](lab/docs/ANALYSIS.md) §7'de kayıtlıdır.
- `scripts/build.ps1` testler için TEMP/TMP'yi `target\tmp` altına alır (bu makinede
  D:\Temp erişim hatasına karşı ortam düzeltmesi).

## [0.1.0] — 2026-12-19

İlk MVP. **Bağımsız denetim yok; üretimde kullanmayın.**

### Eklendi

- Ürün adı **Sable** (ADR-0001) ve v0.1.0 MVP kapsamı (ADR-0002).
- Hibrit anahtar kapsülleme: X25519 + ML-KEM-768 (FIPS 203), HKDF-SHA-256 birleştirici.
- AES-256-GCM ile 64 KiB parçalı akış şifreleme; başlık, parça sayacı ve son-parça
  bayrağı AAD'de; sıralama/tekrar/kesme/ekleme reddi.
- Çok alıcılı konteyner: alıcı başına taze geçici X25519 anahtarı ve ML-KEM kapsüllemesi;
  CEK 32 B rastgele ve her alıcı için AES-256-GCM ile sarılır.
- Parola korumalı kimlik dosyası `.sdrk`: Argon2id (varsayılan 19 MiB, t=2, p=1) +
  AES-256-GCM; taşınabilir açık anahtar metni `.sdrpub` (`sable-pub-v1:<hex>`).
- Rust kütüphanesi `sable` ve CLI: `keygen`, `identity`, `encrypt`, `decrypt`, `inspect`.
- Geçici dosya ile atomik çıktı; hatalı çözümde çıktı yayımlanmaz; varsayılan olarak
  mevcut çıktının üzerine yazılmaz (`--force` gerekir).
- Gizli malzeme için `zeroize`; kütüphanede `#![forbid(unsafe_code)]`.
- Belgeler: README, ARCHITECTURE, FORMAT, THREAT_MODEL, ROADMAP, SECURITY, ADR'ler.
- Testler: 18 test (5 birim, 9 entegrasyon, 3 CLI, 1 doküman testi).

### Bilinen sınırlar

- Gönderen imzası (ML-DSA) yoktur.
- Metadata gizliliği, ileriye dönük gizlilik, HSM/TPM, Windows ACL sertleştirmesi yoktur.
- Resmi KAT/ACVP, fuzzing, yan kanal ölçümü ve bağımsız denetim yoktur.
- Biçim v1 deneyseldir.
