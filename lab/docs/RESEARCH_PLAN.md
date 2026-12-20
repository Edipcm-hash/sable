# Sable Lab — Araştırma Planı

> **Türkçe** | [English](RESEARCH_PLAN.en.md)

> Bu hat **üretim dışıdır**. Amaç yeni bir şifre tasarlamak, onu kırmayı denemek ve
> kriptanaliz öğrenmek. Herhangi bir sonuç yalnızca eğitim/araştırma amaçlıdır.
> Üretim Sable standart primitifleri kullanmaya devam eder.

## 0. Yöntem ilkeleri

- Önce tasarım + referans uygulama + test vektörleri; sonra kriptanaliz.
- Her iddia en az iki bağımsız uygulamayla doğrulanır (Rust + Python referansı).
- "Çığ etkisi iyi", "rastgele görünüyor", "SP 800-22 geçti" gibi ifadeler güvenlik
  argümanı sayılmaz; yalnızca tasarım hatası arama aracıdır.
- Başarılı saldırılar (indirgenmiş tur ayırt edicileri, zayıf anahtar sınıfları) da
  başarısızlıklar kadar açık yayımlanır. Tasarım değişikliği yeni sürüm numarası alır.
- Üretim Sable ile kod veya kripto malzeme paylaşılmaz.
- Bağımsız kriptograflar incelemeden hiçbir güvenlik iddiası yapılmaz.

## 1. Durum — v0.1 (tamamlananlar)

- [x] SL-128 v0.1 tasarım belgesi: 128-bit blok, 256-bit anahtar, 32 tur, 4-dallı
  Tip-2 GFN, iki şeritli ARX F, 8 kelimeli anahtar programı, ön/son beyazlatma.
- [x] Bağımlılıksız Rust referansı; şifreleme/çözme; birim testleri.
- [x] Bağımsız Python referansı; 9 KAT vektöründe birebir karşılaştırma.
- [x] Tersinirlik: 500 rastgele örnek + indirgenmiş turlar 0..=32.
- [x] Sabit örnek için çığ: düz metin 64.430/128, anahtar 64.512/128, anahtar
  programı 2174.660/4352, F 15.219/32; tur bazlı tablo.
- [x] Bu sonuçların sınırını ve kanıtlamadıklarını belgeleyen analiz notu.

## 2. Sıradaki araştırma soruları

### A. İstatistik ve yapısal tarama (kolay → orta)

- [ ] **A1. Çok örnekli çığ:** 100+ rastgele anahtar/blokla tam tur ve tur bazlı
  ortalamalar; ortalama ve güven aralığı raporlama. Tek örnek yanılgısını elemek.
- [ ] **A2. Girdi-çıktı bağımlılık matrisi:** her giriş bitinin her çıkış bitini etkileme
  sıklığı; tur bazında 128×128 matrisler ve düşük etkileşimli hücrelerin taranması.
- [ ] **A3. Zayıf anahtar / sabit nokta taraması:** kabul edilebilir örneklemle
  şifreleme sabit noktaları, kısa döngüler, simetrik anahtarlar (ör. tümü sıfır/bir),
  dönmeli anahtar ilişkileri.
- [ ] **A4. `F` fonksiyonu analizi:** mod 2³² toplamanın XOR diferansiyel olasılıkları
  (taşıma tablosu), tek tur F'nin doğrusal yaklaşım korelasyonları; 32-bit için tam
  arama pahalıysa 8/16-bit indirgenmiş sürümle başla.
- [ ] **A5. Cebirsel derece:** F'nin ve turların ANF derecesi (ör. 16-bit küçültmeler
  veya SAT tabanlı değerlendirme); 32-bit için tahmin ve sınırlar.

### B. Diferansiyel ve doğrusal kriptanaliz (orta → zor)

- [ ] **B1. İndirgenmiş tur ayırt edicileri:** 1–8 tur için yüksek olasılıklı giriş/çıkış
  XOR farkları; rastgele arama + yapısal iz (trail) çıkarımı.
- [ ] **B2. İyi iz arama:** ARX için MILP/SAT veya özelleştirilmiş arama ile en iyi
  diferansiyel/doğrusal izlerin olasılık üst sınırları.
- [ ] **B3. Doğrusal kriptanaliz:** maskeler, korelasyonlar; en iyi doğrusal yaklaşım ve
  veri karmaşıklığı tahmini.
- [ ] **B4. Yapısal karşılaştırma:** bulunan izleri 32 tura genişletmek için gereken
  tur sayısı; tasarımın tur marjını buna göre yeniden değerlendirmek.

### C. İleri / özel saldırılar (zor)

- [ ] **C1. Boomerang / yamuk (rectangle) ve integral (kare) saldırıları.**
- [ ] **C2. Rotational-XOR / dönmeli kriptanaliz:** sabitlerin ve toplama taşımalarının
  simetriyi kırıp kırmadığı; sabit seçiminin bu saldırılara etkisi.
- [ ] **C3. İlgili-anahtar saldırıları:** anahtar programındaki fark yayılımı; tek tur
  anahtar farkıyla ayırt edici arama; zayıf anahtar sınıfları.
- [ ] **C4. Kaydırmalı (slide) ve sabit-noktalı (fixed-point) saldırılar.**
- [ ] **C5. Zamanlama/yan kanal ilk ölçümü:** ARX işlemlerinin girdiye bağlı dallanma
  içermediğini ölçmek; derleyici üretimi ve `dudect` benzeri test (iddia değil, ölçüm).

### D. Tasarım iyileştirmeleri (bulgulara bağlı)

- [ ] Tur sayısını kanıta yaklaştırmak (indirgenmiş tur saldırılarına göre marj).
- [ ] Anahtar programını basitleştirmek veya güçlendirmek; ilgili-anahtar analizi.
- [ ] Sabit seçimi (yuvarlama miktarları, tur sabitleri) ve dönmeli saldırılara etkisi.
- [ ] Her değişiklik: yeni v0.x sürümü, yeni KAT dosyası, ANALYSIS güncellemesi.

### E. Yayın ve bağımsız inceleme (çok sonra)

- [ ] Tasarım + analiz raporu; açık kaynak ve tekrarlanabilir araçlar.
- [ ] Bağımsız kriptograflardan görüş / eğitim amaçlı yayın (IACR ePrint ön baskıdır;
  asıl hakemlik dergi/konferans sürecidir).
- [ ] Olumsuz sonuç varsa geri çekme veya yeni tasarım.

## 3. Öncelikli ilk görev listesi

1. A1 — çığ örneklem sayısını artır (100 anahtar × 128 bit çevirme; istatistik raporu).
2. A2 — tur bazlı 128×128 bağımlılık matrisi (giriş biti etkisi) ve düşük hücre taraması.
3. A4 — 8/16-bit indirgenmiş F üzerinde diferansiyel/doğrusal tablo analizi.
4. B1 — 2–6 tur için rastgele diferansiyel ayırt edici araması.
5. C3 — anahtar programında tek bit farkının turlarla yayılımı; basit ilgili-anahtar
   ayırt edicisi denemesi.

Her görev için çıktı: kod/araç + kısa analiz notu; sonuç olumlu da olsa olumsuz da olsa
`ANALYSIS.md` ve gerekirse yeni sürüm belgesi güncellenir.

## 4. Kırmızı çizgiler

- SL-128 hiçbir zaman "güvenli" diye etiketlenmez; en iyi ifade "şu ana kadar yapılan
  saldırılar başarısız oldu, bilinen saldırı yok" olur ve denetim görmeden bu bile
  iddia edilmez.
- Üretim Sable standart primitifler (X25519, ML-KEM-768, HKDF-SHA-256, AES-256-GCM,
  Argon2id) ile devam eder; buradaki hiçbir primitif üretim formatına girmez.
- Gerçek sırlar, para, kimlik verisi bu şifreyle korunmaz.

## 5. Durum güncellemesi — 20 Aralık 2026 (literatür turu)

Literatür sentezi ve kaynaklı saldırı/savunma tablosu: [LITERATURE.md](LITERATURE.md);
ayrıntılı notlar [research/](research/). Tamamlananlar:

- [x] **A1 (kısmen):** Çok örnekli çığ: 32 anahtar/blok düz metin, 8 anahtar/blok
  anahtar; 32 örnekte tur ortalaması tablosu. `sl128 survey`.
- [x] **A2 (kısmen):** 128×128 bit etki matrisi (1 sabit anahtar, 64 blok): ortalama
  0.5000, std 0.0626, rastgele Binom(64, 0.5) ile uyumlu; aşırı hücre yok.
- [x] **A3 (kısmen):** F non-injektiftir (çakışma örnekleri); aynı anahtarla dönmüş
  girdi için F'de global dönme simetrisi yok. Zayıf anahtar taraması yapılmadı.
- [x] **A4 (kısmen):** F'nin tek-bit XOR diferansiyel taraması: `Δx=0x80000000` için
  `0x80c488c0` p≈0.006–0.009 (anahtardan büyük ölçüde bağımsız). Tam 32-bit DDT/LAT
  çıkarılmadı.
- [x] **B1 (kısmen):** CASCADA sabit anahtar modeli; sabit girdi farkı
  `(80000000,0,0,0)` için 2 turda ağırlık tahmini 7 olan aday bulundu ve ampirik
  p≈0.00777 ile doğrulandı. 3 turda ağırlık tahmini 26.313 aday bulundu; ampirik
  sınamada 0/2^32 eşleşme (model beklentisi ≈51.5) → doğrulanamadı/geçersiz.
  x1 MSB farkı için ağırlık tahmini ~27.23 aday. CASCADA ağırlık modeli hatası >0
  olduğundan bunların optimal olduğu gösterilmedi; tüm-girdi optimal 2 tur araması
  da tamamlanmadı.
- [x] **C2 (kısmen):** Ampirik RX taraması (sabit anahtar, α=0, 1–3 tur, 9 dönme, 20k
  örnek) sinyal vermedi. Girdi+anahtarlar birlikte döndürülünce F düzeyinde r=±1'de
  ~2^-9 eşleşme var; tam şifre RX izi değil.
- [x] Literatür taraması (4 odaklı not) ve kaynaklı sentez.

Sonraki öncelikler (LITERATURE.md §5): 3–8 tur diferansiyel izler; doğrusal/zero-
correlation; anahtar programıyla RX ve ilgili-anahtar izleri; integral/division property;
Özdemir–Rijmen tarzı jenerik çok boyutlu doğrusal çerçevenin gerçek F ile sınanması;
F'nin LAT/cebirsel derece analizi. Tasarım v0.1 değişmedi; elde edilen kırılma yok,
yalnızca düşük turlu izler ve istatistikler var.

## 6. Durum güncellemesi — 20 Aralık 2026, ikinci aşama

Yeni literatür notları: [linear-cryptanalysis.md](research/linear-cryptanalysis.md),
[integral-algebraic.md](research/integral-algebraic.md),
[related-key-followup.md](research/related-key-followup.md). Bağımsız doğrulama:
[research/independent-verification.md](research/independent-verification.md).

- [x] **Doğrusal (kısmi):** `linear_probe.py`; F'de N=200k, tek-bit 32×32 korelasyonlar
  rastgele beklenti düzeyinde (maks |corr| 0.0074–0.0083, referans 0.00833). Tam
  şifrede N=100k, 2–8 turda hiçbir |corr|>0.02 yok; 1 turda 64 deterministik yapısal
  korelasyon. Çok-bit maskeler, linear hull, zero-correlation yok. CASCADA
  `LinearMask` sabit eklemeli `BvAdd_{·,c}` kısmi modeli olmadığı için çalıştırılamadı
  → özel `LinearModelBvAddCt` yazılması gerekiyor.
- [x] **İntegral (kısmi):** `integral_probe` (Rust example): 16-bit alt/üst ve 20-bit
  alt uzaylarla 1–10 tur; sabit olmayan dengeli çıktı kelimeleri yalnız 4 tura kadar,
  5–10 turda yok. Tam 32-bit kelime (2^32 blok) ve division-property/MP ispatı yok.
- [x] **Anahtar programı (kısmi):** `key_schedule_probe.py`: `key_mix_pass` tersinir
  2000/2000; RC(4)=RC(39)=0x0747f649 tekrarı (v0.2'de düzeltilecek); 6 özel anahtarın
  34 bloğu benzersiz; ilgili-anahtar dönme taraması (1–2 tur, r∈{1,8,16,31}, 20k
  örnek) sinyal vermedi. Tam SMT ilgili-anahtar araması yok.
- [x] **Diferansiyel:** 3 tur adayı (ağırlık tahmini 26.313) bulundu; `trail_verify`
  ile 2^32 örnekte 0 eşleşme → doğrulanamadı (amaçlanan olasılıkta gerçekleşmedi).
  Tüm-girdi optimal 2 tur, 1 tur RX SMT ve anahtar programıyla RX araması tamamlanmadı.
- [ ] **Cebirsel/division property:** Yalnız literatür ve maliyet analizi yapıldı;
  bit-tabanlı MP/division-property aracı kurulmadı. Sonraki iş.
- [ ] **Boomerang/DL/zero-correlation/ilgili-anahtar SMT:** Yapılmadı.
- [x] Bağımsız doğrulama ajanı: sayısal iddialar birebir doğrulandı; "optimal"
  iddiası düzeltildi (CASCADA model hatası >0), girdi ayrıştırma doğrulaması eklendi,
  üretim `Zeroizing` hata yolları güçlendirildi.

## 7. Durum güncellemesi — 20 Aralık 2026, SL-128 v0.2

v0.2 tek bir tasarım değişikliği içerir: v0.1'de bulunan `RC(4)=RC(39)` tur sabiti
tekrarını gideren SplitMix64 tabanlı RC üreticisi. 32 tur, GFN, F, anahtar karıştırma
geçişi ve boyutlar değişmedi. Ayrıntı [ANALYSIS_v0.2.md](ANALYSIS_v0.2.md).

- [x] **RC düzeltmesi:** 68/68 sabit benzersiz, sıfır yok; Rust birim testi +
  `key_schedule_probe.py`. RC(4)≠RC(39).
- [x] **Yeni KAT:** `vectors/sl128_v0.2.txt` (9 vektör); Rust ve bağımsız Python 9/9.
  v0.1 KAT dosyası arşivde.
- [x] **Yeniden ölçüm (kısmi):** survey (çığ/etki matrisi), F probe, 2-tur CASCADA
  adayı + ampirik doğrulama, doğrusal tek-bit (2–8 tur), integral (1–10 tur),
  RX (1–3 tur), anahtar programı/ilgili-anahtar dönme taramaları.
- [ ] **Yapılmayanlar:** v0.2 için 3+ tur CASCADA aramaları, tüm-girdi optimal
  aramalar, çok-bit doğrusal/linear hull/zero-correlation, boomerang/DL, division
  property/MP ve CASCADA ilgili-anahtar SMT. v0.1'deki 3-tur adayı v0.1'e aitti ve
  ampirik olarak doğrulanamamıştı; v0.2 sonucu değildir.
- Bu ölçümler güvenlik kanıtı değildir; SL-128 v0.2 de üretim dışıdır.
