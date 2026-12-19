# DigEngine — PQC Yol Haritası Gözden Geçirmesi

## 1. Kısa karar

Paylaşılan plan, **kriptografi mühendisliği öğrenmek için iyi bir iskelet**; ancak
"PQC seviyesinde dayanıklı üretim yazılımı" hedefi için olduğu gibi uygulanmamalı.
Üç temel yanılgı var:

1. **PQC bir "seviye" değil, kuantum bilgisayarlara karşı kullanılan algoritma ailesidir.**
   (kafes tabanlı, hash tabanlı, kod tabanlı, vb.)
2. **PQC'de asıl kırılganlık asimetrik kriptodur** (RSA, ECC, DH), çünkü Shor algoritması
   bunları çözer. AES-256 ve geniş hash'ler (ör. SHA-384) Grover'a karşı yeterince
   güçlüdür; yeni bir blok şifre tasarlamak PQC dayanıklılığı kazandırmaz.
3. **"Kendi şifreleme yazılımı" iki farklı şey olabilir:**
   - **(A) Kendi ürününüz/protokolünüz/formatınız** — standart, denetlenmiş primitifler
     üzerine kuruludur. Önerilen yol budur.
   - **(B) Kendi kriptografik primitifleriniz** (blok şifre, hash, S-box, round fonksiyonu) —
     ancak araştırma/öğrenme amaçlıdır. Yeni bir primitif yıllarca bağımsız kriptanaliz
     görmeden üretimde gerçek veriyi korumak için kullanılmamalıdır.

"En az 2 kat round", "çığ etkisi ~%50", "NIST SP 800-22 testlerini geçti" ifadelerinin
hiçbiri güvenlik kanıtı değildir. Güvenlik; tasarımın kriptanaliz geçmişine, kanıtlanmış
güvenlik marjına ve bağımsız incelemeye dayanır.

---

## 2. Maddelerin değerlendirmesi

| Aşama / madde | Değerlendirme | Düzeltme / ekleme |
|---|---|---|
| 1–3 Hedef, tehdit modeli, kısıtlar | Doğru başlangıç | Ekle: harvest-now-decrypt-later (şimdi topla, sonra çöz), verinin kaç yıl gizli kalacağı, cihaz hırsızlığı, bellek dump, tedarik zinciri, anahtar kaybı/rotasyon, içeriden tehdit, uyumluluk. |
| 4–6 Matematiksel temeller | Öğrenme için değerli | Ürün için öncelik değil. PQC için ekle: LWE/MLWE/SIS (kafes), hash tabanlı imzalar (WOTS+, FORS, hypertree), kod tabanlı (HQC). Olasılık/istatistik diferansiyel-doğrusal analiz içindir. |
| 7–10 AES, SHA-256, ChaCha20, test vektörleri | Öğrenme için çok iyi | Üretimde kendi AES kodunuzu değil, denetlenmiş kütüphaneyi kullanın. Test vektörünü geçmek yalnızca "doğru çalışıyor" demektir; güvenli demek değildir. |
| 11–15 Kriptanaliz yöntemleri | Değerli | Ekle: uygulama saldırıları — yan kanal (zamanlama, önbellek, güç), hata enjeksiyonu, bellek güvenliği, nonce tekrarı, padding oracle, KEM decapsulation oracle. |
| 16–18 Yapı, round, blok/anahtar boyu | Üretim için hayır; araştırma için evet | "2 kat round" güvenlik gerekçesi değildir; bilinen en iyi saldırı + güvenlik marjı esastır. "Kuantum direnci için 256-bit anahtar" yanıltıcı: 256 bit simetrik tercih Grover nedeniyledir, PQC değildir. |
| 19–22 S-box, difüzyon, anahtar ekleme | Araştırma/öğrenme | Diferansiyel tekdüzelik ve doğrusal olmama gerekli ama yeterli değil; tüm tasarım için wide-trail benzeri analiz gerekir. |
| 23–28 Tersinirlik, çığ, yol analizi, SP 800-22 | Faydalı ama yetersiz kanıt | Ekle: MILP/SAT tabanlı en iyi yol arama, division property, integral/boomerang, bilinen zayıf anahtarlar, key schedule analizi. **SP 800-22 rastgele sayı üreteçleri içindir; şifre güvenliğini ölçmez.** Ayrıca KAT/ACVP, Wycheproof, property-based test, fuzzing, dudect zamanlama testi, sanitizerlar. |
| 29–32 Kriptanaliz döngüsü | Doğru fikir | Bağımsız kriptanaliz olmadan "güvenli" sonucuna varılamaz. |
| 33–36 Sabit zamanlı kod, bellek temizliği, RNG, hata yönetimi | Çok önemli | Ekle: derleyici zeroization'ı optimize edebilir → `explicit_bzero`/`SecureZeroMemory`/`zeroize`; secret'ların swap/çekirdek dökümüne yazılmaması (mlock); nonce tekillik garantisi; güvenli anahtar saklama (TPM/HSM/OS keychain); tek tip hata mesajı; key commitment. PQC'de yan kanal riski farklıdır (NTT, örnekleme, decapsulation hata davranışı) — doğrulanmış kütüphane kullanın. |
| 37–40 Açık dokümantasyon, yayın, bağımsız inceleme | Doğru | Not: IACR ePrint hakemli bir dergi değildir, ön baskı arşividir; asıl hakemlik IEEE/CHES/TCHES gibi dergilerdedir. Sorumlu açıklama (coordinated disclosure) ekleyin. |
| 41 AES-256-GCM ile kıyaslama | Eksik gerekçe | Performans kıyası güvenlik argümanı değildir. Ürün hedefiyse FIPS 140-3 doğrulanmış modül, Common Criteria, bağımsız sızma testi, SBOM, tedarik zinciri güvenliği düşünün. |
| 42–44 Kılavuz, denetim, karar | Doğru | Üretimde yalnızca standart + denetlenmiş kütüphane. Öğrenme projesi ayrı repo/etiketle ayrılmalı. |

---

## 3. Planda eksik olan kritik başlıklar

1. **AEAD ve mod katmanı.** Blok şifresi tek başına yetmez. Nonce yönetimi, GCM'de nonce
   tekrarının felaket sonucu doğurması, XChaCha20-Poly1305'in 192-bit nonce avantajı,
   misuse-resistant mod (AES-GCM-SIV), key commitment.
2. **Anahtar yönetimi ve yaşam döngüsü.** CSPRNG ile üretim, TPM/HSM/keychain'de saklama,
   HKDF ile türetme, parola için Argon2id, rotasyon, iptal, kurtarma, yedekleme, çoklu
   alıcı için anahtar sarma, erişim kontrolü.
3. **Kuantum sonrası protokol tasarımı.** Hibrit anahtar değişimi (X25519 + ML-KEM-768),
   hibrit imza (Ed25519 + ML-DSA), domain separation, transcript binding, downgrade
   koruması, kripto çevikliği (algoritma ID + sürümleme).
4. **NIST geçiş takvimi (IR 8547).** 2030 sonrası RSA/ECC kullanımdan kaldırma, 2035
   sonrası yasaklama; geçiş planı şimdiden yapılmalı.
5. **Harvest-now-decrypt-later.** Uzun ömürlü verilerde şimdiden PQC/hibrit anahtar sarma.
6. **Doğrulama altyapısı.** ACVP/KAT, test vektörleri, property-based testler, fuzzing,
   dudect zamanlama ölçümü, sanitizerlar, statik analiz, SBOM, reproducible build, CI.
7. **Kripto çevikliği.** Algoritma ID'leri, parametre setleri, sürüm yükseltme ve geriye
   uyumluluk politikası; ileride tek bir algoritmaya bağımlı kalmamak.
8. **Uyum ve hukuk.** KVKK/GDPR, ihracat kontrolü, anahtar yedeklerinin hukuki durumu;
   şifreleme ürünü için uzman hukuki danışmanlık.
9. **Kullanıcı deneyimi.** Parola kaybı = veri kaybı; kurtarma ve sıfırlama senaryoları.

### Standart referanslar

- **FIPS 203** — ML-KEM (anahtar kapsülleme)
- **FIPS 204** — ML-DSA (dijital imza)
- **FIPS 205** — SLH-DSA (hash tabanlı imza)
- **HQC** — NIST'in Mart 2025'te ek KEM olarak seçtiği kod tabanlı şema; standardizasyonu sürüyor.
- **NIST IR 8547** — kuantum sonrası geçiş takvimi.

---

## 4. Önerilen yol haritası (ürün odaklı)

Bu, "kendi şifreleme yazılımımızı geliştiriyoruz" hedefi için uygulanabilir plandır.
Kendi primitiflerimizi tasarlamıyoruz; **kendi ürünümüzü, formatımızı ve protokolümüzü**
standart primitifler üzerine kuruyoruz.

### Faz 0 — Kapsam ve tehdit modeli
- Hangi veri, kimden korunuyor, kaç yıl gizli kalmalı? (dosya, disk, mesajlaşma, VPN?)
- Hedef platform, performans/bellek kısıtı, uyumluluk gereksinimleri.
- Tehdit modeli dokümanı: yetenekler, varsayımlar, kapsam dışı.

### Faz 1 — Mimari ve primitif seçimi
- Anahtar değişimi: **hibrit KEM** (X25519 + ML-KEM-768), TLS'te de bu yönde standart taslaklar var.
- Kimlik doğrulama: **hibrit imza** (Ed25519 + ML-DSA-65) veya sertifika zinciri.
- İçerik şifreleme: **AES-256-GCM** veya **XChaCha20-Poly1305** (AEAD).
- Hash: **SHA-384 / SHA3-384**; KDF: **HKDF-SHA-384**; parola KDF: **Argon2id**.
- Karar dokümanı: "Neyi neden seçtik" + reddedilen alternatifler.

### Faz 2 — Protokol ve dosya formatı tasarımı
- Sürüm, algoritma ID, parametre seti, nonce/IV yönetimi.
- Anahtar sarma (her alıcı için içerik anahtarı), imzalama kapsamı, metadata.
- Downgrade koruması, domain separation, key commitment, hata durumları.

### Faz 3 — Kütüphane seçimi ve tedarik zinciri
- OpenSSL 3.5+ (ML-KEM, ML-DSA, SLH-DSA desteği) veya liboqs gibi denetlenmiş kütüphaneler.
- Pinlenmiş sürüm, SBOM, kaynak doğrulama. FIPS modülü gerekiyorsa doğrulanmış modül.

### Faz 4 — Uygulama
- Bellek güvenli dil (Rust, C#, Go) veya C'de izolasyon.
- CI'da KAT/ACVP test vektörleri, property-based testler, fuzzing, dudect, sanitizerlar.

### Faz 5 — Doğrulama
- Kendi protokolünüze saldırı simülasyonu: nonce tekrarı, downgrade, karıştırılmış başlık,
  yetkisiz alıcı, yedek/geri yükleme.
- Bağımsız güvenlik incelemesi/sızma testi; sorumlu açıklama politikası.

### Faz 6 — Pilot ve yayın
- Sınırlı saha, geri bildirim, hata ödülü; sonra üretim.
- Kripto çevikliği ve 2030/2035 geçiş planı.

### Paralel öğrenme hattı (izole)
- Paylaşılan plandaki Aşama 1–7 ve 19–31 bu hatta devam edebilir: AES/SHA/ChaCha'yı
  sıfırdan yazmak, kriptanaliz denemek, S-box tasarlamak.
- Ayrı repo, "araştırma/öğrenme amaçlıdır, üretimde kullanılmaz" etiketi.
- Bu hattın çıktıları üretim koduna karışmaz.

---

## 5. Sonuç

Paylaşılan plan, "kendi şifremi tasarlayıp kırayım" öğrenme hedefi için değerlidir.
Ancak üretimde PQC dayanıklılığı için doğru cümle şudur:

> **Kendi ürünümüzü ve protokolümüzü yazıyoruz; kriptografik primitifleri standart,
> denetlenmiş kütüphanelerden kullanıyoruz. PQC gereksinimini hibrit ML-KEM / ML-DSA
> ile karşılıyoruz.**

Bir sonraki adım için hedef senaryo (dosya/disk/mesajlaşma/VPN), hedef platform ve
"ürün mü, öğrenme mi" ayrımı netleşirse: tehdit modeli şablonu, dosya formatı taslağı
ve ilk sprint backlog'u çıkarılabilir.
