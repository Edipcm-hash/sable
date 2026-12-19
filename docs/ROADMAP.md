# Sable Yol Haritası

> Bu, "kendi şifreleme yazılımımız" hedefinin düzeltilmiş ürün yol haritasıdır.
> İlk önerilen "yeni blok şifre/S-box tasarla, 2 kat round kullan" planı üretim yolu
> değildir; öğrenme hattı olarak en sonda durur. Dayanak: FIPS 203 (ML-KEM), FIPS 204
> (ML-DSA), FIPS 205 (SLH-DSA), NIST IR 8547 (kuantum sonrası geçiş takvimi).

## Durum özeti

| Aşama | Durum |
|---|---|
| Ad ve kapsam kararı | ✅ **Sable** adı, [ADR-0001](adr/0001-urun-adi.md), [ADR-0002](adr/0002-mvp-kapsam.md) |
| v0.1.0 MVP | ✅ Hibrit KEM + AES-256-GCM dosya şifreleme, kimlik dosyası, CLI, testler, belgeler |
| **v0.2.0-alpha.1** | 🚧 **Hibrit gönderen imzası (Ed25519 + ML-DSA-65), v2 konteyner/kimlik, 24 test, SL-128 v0.2** |
| Gönderen imzası (ML-DSA) | ✅ Hibrit Ed25519 + ML-DSA-65, v2 imza footer'ı ve `--sign`/`--from` akışı |
| Resmi KAT/ACVP, fuzzing, yan kanal | ⬜ v0.2 |
| Bağımsız güvenlik incelemesi / denetim | ⬜ Üretim öncesi zorunlu |
| Üretim kullanımı | ⛔ Henüz değil |

## Tamamlananlar (v0.1.0)

- [x] Ürün adı: **Sable** (İngilizce, kısa, 5 harf)
- [x] Kapsam: alıcı açık anahtarına dosya şifreleme; MVP sınırları belgeli
- [x] Hibrit KEM: X25519 + ML-KEM-768 (FIPS 203), HKDF-SHA-256 ile birleştirme
- [x] AEAD: AES-256-GCM, 64 KiB parçalı akış, başlık + sayaç + son bayrağı AAD'de
- [x] Çok alıcılı sarma; alıcı başına taze geçici X25519 ve ML-KEM kapsüllemesi
- [x] Parola korumalı kimlik: Argon2id + AES-256-GCM (`.sdrk`), açık anahtar metni (`.sdrpub`)
- [x] CLI: `keygen`, `identity`, `encrypt`, `decrypt`, `inspect`
- [x] Geçici dosya ile çıktı (normal yolda yeniden adlandırma; `--force` yolunda önce silme); hatalı çözümde çıktı yayımlamama; üzerine yazma koruması
- [x] Gizli malzeme için `zeroize`, `#![forbid(unsafe_code)]`
- [x] 18 test: birim, entegrasyon (tur, sınır, bozulma, yanlış anahtar), CLI süreç testleri
- [x] Tehdit modeli, mimari, tel biçimi, ADR'ler, güvenlik politikası

## Tamamlananlar (v0.2.0-alpha.1)

- [x] **Hibrit gönderen imzası:** Ed25519 (RFC 8032) + ML-DSA-65 (FIPS 204). İki imza
      bağımsız doğrulanır; biri geçersizse dosya reddedilir (`Error::Signature`).
- [x] **v2 imzalı konteyner:** v2 header + son parçadan sonra 5365 baytlık imza
      footer'ı (`SBSL`). İmza transcript'i SHA-512 ile başlık + tüm parçalar +
      imza açık anahtarlarını kapsar. v1 imzasız konteynerler okunmaya devam eder.
- [x] **v2 kimlik + `.sigpub`:** Kimlik dosyası v2'de Ed25519 ve ML-DSA-65 tohumlarını
      taşır (2496 B blob; 2562 B `.sdrk`); yeni `.sigpub` (1984 B) imza açık anahtarı.
      `keygen` v2 üretir; v1 kimlikler okunabilir (imza anahtarı yok).
- [x] **CLI:** `encrypt --sign <sdrk>` (imzalı v2), `decrypt --from <sigpub>` (beklenen
      göndereni zorunlu kılar), `identity <sigpub>`, `inspect` v2 bilgisi.
- [x] **Testler:** 7 birim + 9 entegrasyon + 3 imzalı konteyner + 4 CLI + 1 doküman =
      **24 test**; clippy `-D warnings` ve fmt temiz. İmza/footer bozulma ve kesme testleri.
- [x] **Belgeler:** FORMAT v1/v2, ARCHITECTURE, THREAT_MODEL, README, CHANGELOG ve
      `RELEASE_NOTES_v0.2.0-alpha.1.md` güncellendi.
- [x] **Sable Lab SL-128 v0.2:** RC(4)=RC(39) tekrarı düzeltildi; 68/68 sabit benzersiz;
      yeni KAT + v0.2 ölçüm notu. Laboratuvar hattı üretimden bağımsız ve üretim dışıdır.
- [ ] Resmi FIPS 203/204 KAT/ACVP, fuzzing, yan kanal ölçümü, bellek/FS sertleştirmesi,
      tedarik zinciri/CI: v0.2 finali öncesi planlanan işler.

## Devam eden v0.2 — güvenlik mühendisliği ve gönderen kimliği

Öncelik sırası:

1. [x] **Gönderen imzası (P0) — v0.2.0-alpha.1'de tamamlandı.** FIPS 204 ML-DSA-65 +
   Ed25519 hibrit imza; v2 başlık ve footer, `--sign`/`--from`. Kütüphane: RustCrypto
   `ml-dsa 0.1.3` (bağımsız denetlenmedi) + `ed25519-dalek 2.2.0`. Kalan: bağımsız
   inceleme ve kapsam/yan kanal testleri.
2. **Resmi test vektörleri (P0).** FIPS 203 ML-KEM bilinen-cevap testleri (KAT) ve
   mümkünse NIST ACVP vektörleriyle uyumluluk testi; kendi biçimimiz için sabit RNG
   enjeksiyonuyla deterministic vektör üretimi. `tests/` altına vektörler.
3. **Fuzzing (P0).** Başlık ayrıştırıcı ve `decrypt` için `cargo-fuzz` hedefleri; tüm
   girdilerde panik olmaması, bellek sınırları ve hata türlerinin doğruluğu.
4. **Yan kanal ölçümü (P1).** `dudect` ile sarma/açma zamanlaması; sabit zamanlılık
   iddialarını ölçüme dayandırma. Gerekirse maskeleme/sabit zamanlı kod incelemesi.
5. **Bellek ve dosya sistemi sertleştirmesi (P1).** Anahtar ve düz metin tamponlarını
   kilitleme (`VirtualLock`/`mlock`); Windows'ta ACL sıkılaştırması, DPAPI/TPM/HSM ile
   anahtar koruma; Unix'te 0600 zaten uygulanıyor. Parola politikası ve parola dosyası
   için güvenli izinler.
6. **Tedarik zinciri ve CI (P1).** `cargo audit`/`cargo deny`, SBOM, imzalı sürüm,
   tekrarlanabilir derleme, testlerin CI'da koşulması; `cargo clippy`/`fmt` disiplini.
7. **Kullanılabilirlik (P2).** Anlaşılır hata mesajları, büyük dosya performansı,
   `inspect` için makine okunur seçenek (isterseniz), belge güncellemeleri.

Kabul kriterleri: v0.2 testleri yeşil; imza kapsamı belgeli; fuzz hedefleri çalışır; yeni
biçim sürümü sürümlenmiş ve eski dosyalar okunabilir; güvenlik iddiaları tehdit modeliyle
tutarlı.

## Üretim öncesi: v1.0 kapısı

- [ ] **Bağımsız kriptografik inceleme.** Özellikle hibrit KEM birleştiricimiz, AAD
      düzeni, biçim ve tehdit modeli bir kriptografi uzmanı/denetim firması tarafından
      incelenmeli. Bulgular kapatılmadan "güvenli" denmemeli.
- [ ] Bağımsız yazılım güvenliği incelemesi/sızma testi; bulgu yönetimi.
- [ ] Resmi ACVP/KAT sonuçları; hedef pazar için gerekliyse FIPS 140-3 doğrulanmış modül
      veya Common Criteria yoluyla değerlendirme. (Zorunluluk ürün hedefine bağlıdır.)
- [ ] Biçim v1'in dondurulması, geriye uyumluluk ve kripto çevikliği: algoritma ID'leri,
      yükseltme yolu, eski sürümlerin kullanımdan kaldırılma politikası.
- [ ] Anahtar yaşam döngüsü: rotasyon, iptal, yedekleme, kurtarma, çok cihaz, erişim
      kontrolü, kurumsal entegrasyon (gerekliyse HSM/KMS).
- [ ] Gönderen imzası, (gerekliyse) kimlik doğrulamalı anahtar dağıtımı ve trust anchor.
- [ ] Üretim çalıştırma kitabı: sürüm takvimi, geri alma, olay müdahalesi, sorumlu açıklama.
- [ ] 2030/2035 NIST IR 8547 geçişiyle hizalama: klasik algoritmalardan çıkış planı.

## Çeviklik ve uyum

- Suite kimliği ayrı bir alandadır; yeni primitif/parametre seti yeni suite gerektirir.
- Bilinmeyen sürüm/suite reddedilir; gelecekte downgrade koruması yeniden değerlendirilir.
- Uzun ömürlü verilerde bugünden hibrit/PQC sarma kullanılır (harvest-now-decrypt-later).
- KVKK/GDPR, ihracat kontrolü ve anahtar yedeklerinin hukuki durumu için uzman hukuki
  danışmanlık alınmalıdır (bu belge hukuki tavsiye değildir).

## Öğrenme / araştırma hattı (ürünle karışmaz)

İlk paylaşılan plandaki AES/SHA/ChaCha'yı sıfırdan yazma, diferansiyel/doğrusal/cebirsel
kriptanaliz, S-box ve difüzyon tasarımı, SP 800-22 testleri gibi adımlar ayrı bir
"kriptografi öğrenme" deposunda sürdürülebilir. Bu hattın kuralları:

- "Eğitim/araştırma amaçlıdır; güvenli olduğu iddia edilmez" etiketi;
- gerçek sırlar bu tasarımlarla şifrelenmez;
- üretim Sable kodu bu hattan primitif almaz;
- yayın öncesi bağımsız inceleme olmadan güvenlik iddiası yoktur; IACR ePrint hakemli
  değil ön baskı arşividir, asıl hakemlik dergi/konferans süreçlerindedir.

## Bilinçli olarak yapılmayacaklar

- Yeni blok şifre/hash/S-box'ı üretim ürününe almak; "2 kat round" veya istatistiksel
  testleri güvenlik argümanı saymak.
- Testleri geçmeyi bağımsız denetim veya resmi doğrulama yerine koymak.
- PQC'yi "sadece anahtar boyutunu 256'ya çıkarmak" sanmak; asıl kırılganlık asimetrik
  kriptodur, simetrik tarafta AES-256/SHA-384 zaten uygun seçimlerdir.
- Bağımsız incelemeden önce "üretimde güvenli" demek.
