# SL-128 v0.2 — Tasarım Belgesi

> **Türkçe** | [English](DESIGN.en.md)

> **SABLE LAB — ARAŞTIRMA / EĞİTİM. ÜRETİM DIŞI.**
> Bu belge yeni bir deneysel blok şifreyi tanımlar. Bağımsız kriptanaliz yoktur,
> güvenlik iddiası yoktur. Ayrıntılar için [../README.md](../README.md).

- **Sürüm:** v0.2 — tek tasarım değişikliği: v0.1'deki `RC(4)=RC(39)` tur sabiti
  tekrarını gideren RC üreticisi. Blok, anahtar, 32 tur, GFN, F ve key_mix_pass
  v0.1 ile aynıdır.
- **Durum:** v0.2 referans uygulama, yeni KAT, istatistiksel survey, F probe,
  2-tur CASCADA adayı, doğrusal/integral/RX ve anahtar programı kontrolleri
  yeniden çalıştırıldı. Kriptanaliz başlangıç aşamasında; güvenlik iddiası yok.
  v0.1 ölçümleri tarihsel kayıttır ve v0.2'ye taşınmaz.
- **İlgili:** [ANALYSIS_v0.2.md](ANALYSIS_v0.2.md), [ANALYSIS.md](ANALYSIS.md) (v0.1
  arşivi), [LITERATURE.md](LITERATURE.md), [RESEARCH_PLAN.md](RESEARCH_PLAN.md),
  [vectors/sl128_v0.2.txt](../vectors/sl128_v0.2.txt)

## 1. Tasarım hedefleri

- 128-bit blok, 256-bit anahtar.
- Basit ve bağımlılıksız referans uygulaması; tablo (S-box) araması yok, yalnızca
  32-bit toplama, XOR, sabit yuvarlama (ARX). Sabit zamanlılık hedefi bu ilk sürümde
  ölçülmedi.
- Öğrenilebilir ve üzerine kriptanaliz araçları kurulabilir bir yapı.
- **Hedef olmayanlar:** üretim güvenliği, performans optimizasyonu, sertifikasyon,
  standartlaşma, sabit zamanlılık kanıtı, yan kanal direnci, çevrimiçi kullanım.

"Tamamen özgün ve her şeyden bağımsız" bir tasarım hedeflenmedi; bu mümkün de değil.
Kullanılan bilinen fikirler: Tip-2 genelleştirilmiş Feistel ağı, ARX (add-rotate-xor),
ChaCha'nın iki şeritli yuvarlama dizisinden esinlenen karıştırıcı, XOR beyazlatma.
Bu belgedeki **düzenleme** (F, tur bağlantıları, anahtar programı, sabitler) yeni ve
test edilmemiştir. Özgünlük güvenlik anlamına gelmez.

## 2. Gösterim

- Tüm kelimeler 32-bit işaretsiz tamsayıdır (u32).
- `+` : 2³² modunda toplama. `⊕` : bit bazında XOR.
- `rol32(x, n)` : 32-bit dairesel sola kaydırma; `n` 0..31.
- Bayt serileştirmesi: blok 4 kelime little-endian; anahtar 8 kelime little-endian.
  Yani 16 baytlık blok `b[0..16]` için `x0 = LE32(b[0..4])`, ..., `x3 = LE32(b[12..16])`.
- KAT dosyası onaltılık bayt dizilerini bu sırayla kullanır.

## 3. Blok durumu ve tur fonksiyonu

Blok: `(x0, x1, x2, x3) ∈ (u32)^4`.

### 3.1 Karıştırıcı F

```text
F(x, k0, k1):
    u ← x + k0
    v ← k1
    u ← u + v ;  v ← v ⊕ u ;  v ← rol32(v, 16)
    u ← u + v ;  v ← v ⊕ u ;  v ← rol32(v, 12)
    u ← u + v ;  v ← v ⊕ u ;  v ← rol32(v, 8)
    u ← u + v ;  v ← v ⊕ u ;  v ← rol32(v, 7)
    return u ⊕ v
```

Not: F'nin tersinir olması gerekmez; Feistel yapısı turu tersinir kılar.
İlk `v ← k1` atamasından sonra dört yuvarlama adımı vardır. Rust'ta
`wrapping_add` kullanılır; sabit kaydırma miktarları 32'den küçüktür.

### 3.2 Tur

`r`-inci turda alt anahtarlar `rk[r] = (a0, a1, a2, a3)` olsun (32-bit). Girdi
`x = (x0,x1,x2,x3)`, çıktı `y = (y0,y1,y2,y3)`:

```text
t0 = F(x1, a0, a1)
t1 = F(x3, a2, a3)
y0 = x1
y1 = x2 ⊕ t0
y2 = x3
y3 = x0 ⊕ t1
```

Ters tur:

```text
t0 = F(y0, a0, a1)
t1 = F(y2, a2, a3)
x0 = y3 ⊕ t1
x1 = y0
x2 = y1 ⊕ t0
x3 = y2
```

Bu bir 4-dallı Tip-2 genelleştirilmiş Feistel ağıdır (iki F çağrısı, dal kaydırma).

### 3.3 Beyazlatma ve tam şifreleme

Anahtar programı 128-bit `pre`, 32 adet 128-bit `rk[0..32)`, 128-bit `post` üretir
(bkz. Bölüm 4).

```text
Encrypt_K(P):
    x ← P ⊕ pre
    for r = 0..31:
        x ← Round(x, rk[r])
    return x ⊕ post

Decrypt_K(C):
    x ← C ⊕ post
    for r = 31 down to 0:
        x ← InvRound(x, rk[r])
    return x ⊕ pre
```

Tur sayısı v0.2'de de **32**'dir. Bu bir başlangıç değeridir; kriptanalitik gerekçeyle
belirlenmemiştir. 4 dallı yapıda kelime seviyesinde tam bağımlılık 4 turda oluşur
(bkz. ANALYSIS.md); 32 tur = 8 böyle çevrim. Bu bir güvenlik marjı kanıtı değildir.

## 4. Anahtar programı

Girdi: 256-bit anahtar `K = (k0,...,k7)` (little-endian 8×u32).

### 4.1 Sabitler

```text
GOLDEN = 0x9E3779B9
KS_XOR = 0xA5A55A5A
KEY_ROT[8] = [3, 7, 11, 13, 17, 19, 23, 29]
KS_PASSES = 2
C1 = 0xBF58476D1CE4E5B9
C2 = 0x94D049BB133111EB
```

Tüm sabitler açıktır; gizli sabit yoktur. v0.2 tur sabiti (SplitMix64 son-karıştırıcı):

```text
z0 = ((KS_XOR << 32) | GOLDEN) XOR n          // 64-bit, n 0'dan başlar
z1 = (z0 XOR (z0 >> 30)) · C1 mod 2^64
z2 = (z1 XOR (z1 >> 27)) · C2 mod 2^64
z3 = z2 XOR (z2 >> 31)
RC(n) = low32(z3) XOR high32(z3)
```

**v0.1'den fark:** eski üretici
`KS_XOR ⊕ rol32(GOLDEN·(n+1), ((7n) mod 31)+1)` idi ve `RC(4)=RC(39)` tekrarına yol
açıyordu. v0.2'de n=0..=67 için 68 sabitin tamamı benzersiz ve sıfır değildir;
Rust birim testi ve `key_schedule_probe.py` bunu doğrular. Bu değişiklik tüm tur
anahtarlarını ve KAT değerlerini değiştirir.

### 4.2 Anahtar karıştırma geçişi

`key_mix_pass(s, rc)` girdi olarak 8 kelimelik `s` durumunu alır ve **yerinde,
`j = 0,1,...,7` artan sırasıyla** günceller:

```text
for j = 0..7:
    r  = ((5·j) mod 31) + 1
    x  = s[(j+1) mod 8]
    k0 = s[(j+3) mod 8] + rol32(rc, r)
    k1 = s[(j+5) mod 8] ⊕ rc
    t  = F(x, k0, k1)
    s[j] ← rol32(s[j] + t, KEY_ROT[j])

s ← (s[1], s[2], s[3], s[4], s[5], s[6], s[7], s[0])   // kelime dizisini 1 sola döndür
```

**Kritik:** Döngü sıralı ve yerindedir; `j`'nin okuduğu indeksler daha önce güncellenmiş
olabilir. Bu tanım Rust ve Python referanslarında birebir aynıdır.

### 4.3 Blokların üretilmesi

```text
s ← K
for i = 0..33:                                  // 34 blok: pre + 32 tur + post
    for p = 0..1:
        rc = RC( i·KS_PASSES + p )
        s ← key_mix_pass(s, rc)
    blocks[i] =
        ( s[0] ⊕ rol32(s[5], 7),
          s[1] + rol32(s[6], 11),
          s[2] ⊕ rol32(s[7], 13),
          s[3] + rol32(s[4], 17) )   (mod 2^32)

pre        = blocks[0]
rk[r]      = blocks[r+1]       (r = 0..31)
post       = blocks[33]
```

Anahtar programı `blocks[0..=33]` için sırasıyla `i=0..=33` üretir; blok çıkarımından
sonra `s` bir sonraki tura aynen devam eder. Anahtar genişletme, blok şifrelemedeki
beyazlatma değerleri de dahil tüm alt anahtarları üretir.

## 5. Tasarım gerekçeleri (hipotez düzeyinde)

| Seçim | Gerekçe / durum |
|---|---|
| 128-bit blok, 4×32 kelime | Basit ARX uygulaması; 32-bit kelime işlemleri yaygın |
| Tip-2 GFN | F tersinir olmak zorunda değil; Feistel tersinirliği yapıdan gelir; paralel iki F |
| 32 tur | Başlangıç değeri; 8 tam difüzyon çevrimi. Henüz saldırı analizi yok |
| İki şeritli ARX F | Tablosuz, sabit yuvarlamalı, donanım dostu; yuvarlama sabitleri ChaCha QR geleneğine benzer |
| 128-bit ön/son beyazlatma | Yapısal sabitleri/simetrileri kırmayı zorlaştırma hipotezi; kanıt yok |
| 8 kelimeli anahtar durumu + her tur 2 geçiş | Her turda anahtar durumunun yeniden karışması; ilk ölçümde iyi çığ (ANALYSIS.md) |
| Tur sabiti formülü | Açık, deterministik; bilinen sabit yok; hafif |
| 4 turda tam kelime bağımlılığı | Kelime seviyesinde bağımlılık izi: 4 tur sonra her çıktı kelimesi tüm girişlerden etkilenir |

Bu gerekçelerin hiçbiri kriptografik güvenlik kanıtı değildir. Özellikle "iyi çığ
etkisi" ve "tam difüzyon" ayırt edici saldırıları dışlamaz.

## 6. Bilinen açıklar / ilk bakışta zayıf noktalar

Aşağıdakiler **henüz incelenmemiştir**; tasarım taslağının risk listesidir:

1. **Yapısal saldırıların çoğu yapılmadı:** diferansiyel tarafında 2 tur (CASCADA
   ağırlık tahmini 7; ampirik p≈2^-7) doğrulanmış bir aday iz bulundu; 3 tur için
   ağırlık tahmini 26.313 olan aday ise ampirik sınamada 0/2^32 eşleşme verdi
   (doğrulanamadı; muhtemelen geçersiz). CASCADA ağırlık modeli bu devre için
   yaklaşık (`ch_model.error()≈7.94>0`); bu yüzden bunların optimal olduğu gösterilmedi.
   Tek-bit doğrusal korelasyon taraması (2–8 turda gürültü düzeyinde) ve 16/20-bit
   integral/denge taraması (sabit olmayan denge yalnız 4 tura kadar) yapıldı.
   Çok-bit maskeler, linear hull, zero-correlation, boomerang, cebirsel derece,
   division-property ispatı ve anahtar programıyla RX/ilgili-anahtar SMT araması yok.
   Ayrıntı: [ANALYSIS.md](ANALYSIS.md), [LITERATURE.md](LITERATURE.md).
2. **Anahtar programı:** kendi ARX karıştırıcımıza dayanıyor; ilgili-anahtar (related-key)
   davranışı, zayıf anahtar sınıfları, kaydırmalı saldırı, anahtar eşdeğerliği
   incelenmedi. Anahtar programının çığ istatistiği iyi görünse de bu yeterli değildir.
3. **Tur sayısı:** 32 keyfi bir başlangıçtır. Literatürde dört dallı Tip-2 GFN için
   jenerik saldırılar 11 tur ayırt etme / 16 tur anahtar kurtarma düzeyindedir
   (idealize F varsayımıyla); 32 tur bunların dışındadır ama bu bir güvenlik kanıtı
   değildir. En iyi ulaşılan tur `r*` ölçülmelidir.
4. **ARX diferansiyelleri:** F'nin tek-bit fark taraması yapıldı; `Δx=0x80000000`
   için p≈0.006–0.009 ile `0x80c488c0` çıktı farkı bulundu. Sabit girdi farkıyla
   2 tur adayı doğrulandı; 3 tur adayı 0/2^32 ile doğrulanamadı. Tüm-girdi optimal
   2 tur araması ve 1 tur RX SMT araması tamamlanmadı. Doğrusal için CASCADA'nın
   kısmi sabit-ekleme (`LinearModelBvAddCt`) modeli eksik olduğundan yalnız ampirik
   tarama yapılabildi.
5. **Cebirsel yapı:** F'nin cebirsel normalliği/derecesi; turlarla derece büyümesi.
6. **Dönme simetrileri:** aynı anahtarla döndürülmüş girdi için global simetri
   gözlenmedi. Girdi ve iki alt anahtar birlikte döndürülürse r=±1 için ~2^-9
   eşleşme var (F düzeyi); anahtar programı dönme-simetrik olmadığından tam şifre
   RX ayırt edicisi değildir, araştırılmalıdır.
7. **Uygulama yan kanalları:** sabit zamanlılık ölçülmedi; Rust ve Python girdiye bağlı
   dallanma kullanmıyor gibi görünse de derleyici/CPU davranışı doğrulanmadı.
8. **İleri sürülen 256-bit anahtar güvenliği:** 2²⁵⁶ kaba kuvvetin yeterli olduğu
   varsayımı dışında hiçbir gerekçe yok; yapısal zayıflık olabilir. F non-injektiftir
   (çakışma örnekleri bulundu); bijectif S-box tabanlı argümanlar doğrudan taşınamaz.
9. **Tur sabiti tekrarı — v0.2'de düzeltildi:** v0.1'de `RC(4) = RC(39) = 0x0747f649`
   (blok 2/pass 0 ve blok 19/pass 1) idi; 68 sabitten 67'si benzersizdi. v0.2'de yeni
   SplitMix64 tabanlı üretici 68/68 benzersiz ve sıfırsız sonuç verir (Rust testi ve
   `key_schedule_probe.py`). Eski tur anahtarları/KAT değerleri artık geçerli değildir.
   Bu değişiklik kısa vadede bir saldırıya dönüştürülemedi; düzeltme temizlik amaçlıdır.
10. **İlk doğrusal/integral ölçümleri (v0.2'de yeniden çalıştırıldı):** 2–8 turda
    tek-bit doğrusal korelasyonlar örneklem gürültüsü düzeyinde (100k örnek, hiçbir
    |corr|>0.02 yok). 16/20-bit yapılarla sabit olmayan dengeli çıktı kelimesi
    yalnızca 4 tura kadar görüldü; 5–10 turda yok. Tam 32-bit kelime (2^32 veri) ve
    division-property ispatı yapılmadı. Ayrıntı: [ANALYSIS_v0.2.md](ANALYSIS_v0.2.md).

## 7. Parametreler ve performans (ilk sürüm)

- Blok: 16 bayt; anahtar: 32 bayt.
- Tur başına 2 `F` çağrısı; tam şifreleme 64 `F` + 1 anahtar genişletme (34 blok ×
  2 geçiş × 8 güncelleme = 544 `F`).
- Referans uygulama bilinçli olarak optimize edilmedi. `std` dışı bağımlılık yok.
- Ölçüm (release) henüz raporlanmadı; gerekirse araştırma sorusu olarak eklenir.
- 1.0 hedefi yoktur. Bu tasarım bir gün yayına sunulursa bağımsız analiz sonrası
  parametreler ve sürüm numarası değişecektir.

## 8. Uygulama eşlemesi

| Belge | Rust (`sl128/src/lib.rs`) | Python (`reference/sl128_ref.py`) |
|---|---|---|
| F | `mix_f` | `mix_f` |
| Tur / ters tur | `forward_round` / `inverse_round` | `encrypt_block` / `decrypt_block` içi |
| Anahtar programı | `expand_key`, `key_mix_pass`, `key_schedule_rc` | `expand_key`, `key_mix_pass`, `key_schedule_rc` |
| Bayt dönüşümü | `block_from_bytes`, `block_to_bytes`, `key_from_bytes`, `key_to_bytes` | `bytes_to_words`, `words_to_hex` |
| Çığ ölçümü | `analysis.rs`; `sl128 avalanche`, `sl128 rounds` | — (yalnızca KAT karşılaştırması) |

Rust ve Python bağımsız yazılmıştır; 9 KAT vektöründe aynı sonucu verirler
(`python reference/sl128_ref.py`).

## 9. Test vektörleri ve değerler

KAT dosyası: [../vectors/sl128_v0.2.txt](../vectors/sl128_v0.2.txt). İlk vektör:

```text
case=zero-key_zero-pt key=0000000000000000000000000000000000000000000000000000000000000000 pt=00000000000000000000000000000000 ct=249256696a0cf1ae2460236ca9d950c1
```

Tam liste 9 vektör içerir (sıfır, sıralı, tümü-FF ve SplitMix üretimi örnekler).
Bu vektörler **tasarımın doğruluğunu** (araçların aynı dilde aynı sonucu vermesini)
kontrol eder; güvenliklerini kanıtlamaz. Arşiv: v0.1 KAT dosyası
`vectors/sl128_v0.1.txt` silinmedi; v0.2 referansıyla doğrulanmaz.

## 10. Değişiklik politikası

- Tasarım değişiklikleri yeni bir `v0.x` sürümü alır; KAT dosyası yeni sürüm adıyla
  saklanır (eski dosya silinmez, arşivlenir).
- Bu belge bir güvenlik iddiası değildir; bir saldırı bulunduğunda ANALYSIS.md'de
  açıkça yayımlanır ve tasarım ya düzeltilir ya da geri çekilir.
- Bu hattaki hiçbir çıktı, bağımsız inceleme olmadan üretim Sable'a alınmaz.
