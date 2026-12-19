# Değişiklik Günlüğü

Bu proje [Semantic Versioning](https://semver.org/) yaklaşımını izlemeyi hedefler;
1.0.0 öncesi biçim ve API'lerde geriye uyumluluk garantisi verilmez.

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
