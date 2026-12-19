# ADR-0002 — v0.1.0 MVP kapsamı ve teknik seçimler

- **Durum:** Kabul edildi
- **Tarih:** 2026-12-19
- **İlgili:** [ADR-0001](0001-urun-adi.md)
- **Not:** Bu ADR üretim onayı değildir; MVP'nin sınırlarını kayda geçirir.

## Bağlam

Depo boştu; kullanıcı ürün adını belirleyip başlamayı istedi. Hedef PQC dayanıklı bir
şifreleme yazılımı geliştirmek. Daha önce paylaşılan plan, kendi primitiflerini (blok
şifre, S-box, round) tasarlamayı öneriyordu; ürün güvenliği için bunun yanlış yol olduğu
değerlendirildi. Çalışma ortamında Rust ve çevrimdışı crate önbelleği mevcut.

## Kararlar

1. **Ürün yaklaşımı:** Kendi primitifimizi değil, kendi **biçim, protokol, anahtar
   yönetimi ve CLI**'mızı yazıyoruz. Standart primitiflerin olgun Rust uygulamaları
   kullanılır. (Ayrıntı: [ARCHITECTURE.md](../ARCHITECTURE.md).)
2. **MVP hedefi:** Alıcı açık anahtarına **dosya şifreleme/çözme**; çok alıcı desteği.
3. **Kripto paketi:**
   - hibrit KEM: X25519 + ML-KEM-768 (FIPS 203); paylaşılan sırlar HKDF-SHA-256 ile
     32 baytlık KEK'e bağlanır;
   - içerik: AES-256-GCM, 64 KiB parçalı akış; başlık + sayaç + son bayrağı AAD'de;
   - kimlik: Argon2id (19 MiB, t=2, p=1 varsayılan) + AES-256-GCM ile `.sdrk`;
   - RNG: `OsRng`/`getrandom`; gizli malzeme için `zeroize`.
4. **Gönderen imzası (ML-DSA) bu sürümde yoktur.** Yerel crate önbelleğinde `ml-dsa`
   bulunmadı ve ağ erişimi yoktu; ayrıca imza tasarımı ve kütüphane seçimi ayrı bir
   güvenlik kararı gerektirir. Bu nedenle v0.1 yalnızca **gizlilik + konteyner bütünlüğü**
   iddiasındadır; gönderen kimlik doğrulaması yoktur.
5. **Tek Rust crate:** `sable` kütüphanesi + `sable` ikilisi; `#![forbid(unsafe_code)]`.
   Bağımlılıklar `Cargo.lock` ile pinlenir; çevrimdışı derleme desteklenir.
6. **Yeni biçim v1:** `SBLE` konteyner, ayrıntılar [FORMAT.md](../FORMAT.md). 1.0 öncesi
   kararlılık garantisi yoktur.
7. **Dokümantasyon ve test zorunluluğu:** Tehdit modeli, mimari, tel biçimi, ADR'ler,
   yol haritası; birim + entegrasyon + CLI testleri. Güvenlik iddiaları testlerin
   ötesine geçmez.
8. **Dil:** Ürün adı ve kod tanımlayıcıları İngilizce; belgeler ve kullanıcı mesajları
   Türkçe.

## Sonuçlar

- v0.1.0 hızlı biçimde çalışır bir MVP verir; kuantum sonrası gizlilik için hibrit KEM
  kullanır.
- Üretim için eksikler: bağımsız inceleme, resmi KAT/ACVP, fuzzing, yan kanal ölçümü,
  gönderen imzası, anahtar yönetimi/saklama sertleştirmesi, biçim dondurma.
- Kullanıcının ilk planındaki S-box/round kriptanaliz çalışmaları üretim yolundan
  çıkarılıp ayrı bir öğrenme hattına yönlendirilmiştir ([ROADMAP.md](../ROADMAP.md)).

## Reddedilen alternatifler

| Alternatif | Neden reddedildi |
|---|---|
| Kendi blok şifresini/S-box'ını üretimde kullanmak | Yeni primitifler yıllarca bağımsız kriptanaliz ister; "2 kat round" veya test paketleri güvenlik kanıtı değildir |
| Yalnızca ML-KEM kullanmak | Klasik güvenlikten ödün verir; klasik kripto henüz yeni değil, hibrit geçiş önerilir |
| Yalnızca X25519 kullanmak | Kuantum sonrası dayanıklılık sağlamaz (Shor) |
| Parola tabanlı dosya şifreleme | Bu sürümün hedefi alıcı açık anahtarına şifreleme; parola yalnızca kimlik dosyasını korur |
| AES-GCM yerine deneysel bir mod | Standart AEAD ve bağlanmış AAD'li parça yapısı tercih edildi |
| ML-DSA'yı sıfırdan yazmak | Karmaşık, yan kanala duyarlı; MVP kapsamını aşar ve güvenilir uygulama gerekir |
