# SL-128 v0.1 — İlk Analiz Notu

> **Kriptanaliz değildir; güvenlik kanıtı değildir.** Bu not, tasarımın ilk
> istatistiksel sağlık kontrollerini ve bunların ne kadar zayıf bir kanıt olduğunu
> kayda geçirir. SL-128 yeni tasarlanmış, bağımsız incelenmemiş deneysel bir şifredir.

- **Sürüm:** SL-128 v0.1
- **Ölçüm tarihi:** 2026-12-19
- **Referans uygulama:** `lab/sl128` (Rust), bağımsız doğrulama: `lab/reference/sl128_ref.py`
- **Ayrıntılı tasarım:** [DESIGN.md](DESIGN.md)

## 1. Ne ölçüldü, nasıl tekrarlanır?

```powershell
cd lab\sl128
cargo test --offline
cargo run --release --offline -- avalanche
cargo run --release --offline -- rounds
cargo run --release --offline -- kat
python ..\reference\sl128_ref.py
```

Ölçümlerde kullanılan sabit örnek (SplitMix64 ile üretildi; kriptografik amaç yok):

```text
anahtar     : 5e8dc401bc9d76880c87200a5ed1dbc61ad0e2c9bb9c96bdcd302f9e0f69e31c
düz metin   : 9daa8fa407387a1593d0a1349b5273d5
```

## 2. Tam tur çığ istatistikleri

128-bit çıktı için rastgele bir fonksiyonun beklenen Hamming uzaklığı 64 bittir.
Aşağıdaki tablo, sabit anahtar ve düz metin örneğinde tek bit çevirmelerinin
tam 32 turlu çıktıda oluşturduğu değişimi ölçer.

| Ölçüm | Örnek | En az | En çok | Ortalama | Std sapma | Beklenen |
|---|---:|---:|---:|---:|---:|---:|
| Düz metin 1-bit çevirme (çıktı 128 bit) | 128 | 55 | 80 | **64.430** | 5.060 | 64 |
| Anahtar 1-bit çevirme (çıktı 128 bit) | 256 | 49 | 80 | **64.512** | 5.397 | 64 |
| Anahtar programı 1-bit çevirme (34 blok = 4352 bit) | 256 | 2086 | 2256 | **2174.660** | 32.998 | 2176 |
| `F` tek bit giriş (çıktı 32 bit) | 32 | 9 | 20 | **15.219** | 2.891 | 16 |

Yorum:

- Tam turda hem düz metin hem anahtar biti değişiminin ortalaması beklenen 64
  civarındadır; aykırı bir yığılma görülmüyor.
- Anahtar programı çığ ölçümü, `pre` + 32 tur anahtarı + `post` bloklarının tamamında
  tek anahtar bitinin ortalama ~2175 bit değiştirdiğini gösterir.
- Bu tablo **tek bir anahtar ve düz metin** üzerindendir. Çok sayıda anahtar/blok
  örneklenmeden istatistiksel genelleme yapılamaz; kaldı ki istatistiksel iyi görünüm
  yapısal saldırıları hiç dışlamaz.

## 3. Tur bazlı ortalama çığ (düz metin biti çevirme)

Her düz metin biti için `r` tur sonrası Hamming uzaklığının 128 bit üzerinden
ortalaması (ön-beyazlatma dahil, son-beyazlatma hariç). 128 bit çıktı için rastgele
beklenen ortalama 64.0.

| Tur | Ortalama | Tur | Ortalama | Tur | Ortalama | Tur | Ortalama |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 8.234 | 9 | 64.336 | 17 | 64.312 | 25 | 63.750 |
| 2 | 23.539 | 10 | 64.758 | 18 | 64.203 | 26 | 62.828 |
| 3 | 39.891 | 11 | 64.398 | 19 | 64.617 | 27 | 64.320 |
| 4 | 55.906 | 12 | 63.789 | 20 | 63.680 | 28 | 64.633 |
| 5 | 64.805 | 13 | 63.055 | 21 | 62.859 | 29 | 63.766 |
| 6 | 66.086 | 14 | 63.461 | 22 | 63.555 | 30 | 64.008 |
| 7 | 65.039 | 15 | 63.961 | 23 | 63.789 | 31 | 64.656 |
| 8 | 63.547 | 16 | 64.398 | 24 | 64.344 | 32 | 64.430 |

Gözlemler:

- 1. turda uzaklık düşüktür (~8 bit) çünkü yapı yalnızca iki dala F uygular ve
  dallar yer değiştirir; bu beklenen bir davranıştır.
- 4. turda ortalama 55.9'a, 5. turda 64.8'e ulaşır; sonra 62.8–66.1 aralığında
  dalgalanır. Bu, sabit örnekte ortalama davranışın hızla rastgele değere yaklaştığını
  gösterir; **güvenlik kanıtı değildir**.
- 6. turdaki 66.086 gibi üst sapmalar tek örneğin gürültüsüdür; bir zayıflık ya da
  güçlülük işareti olarak okunmamalıdır.

Kelime düzeyinde bağımlılık (F'i ideal karıştırıcı varsayarak, 4 kelime):

| Tur sonrası | y0 bağımlılığı | y1 | y2 | y3 |
|---|---|---|---|---|
| 1 | {x1} | {x1,x2} | {x3} | {x0,x3} |
| 2 | {x1,x2} | {x1,x2,x3} | {x0,x3} | {x0,x1,x3} |
| 3 | {x1,x2,x3} | {x0,x1,x2,x3} | {x0,x1,x3} | {x0,x1,x2,x3} |
| 4 | tümü | tümü | tümü | tümü |

Bu tablo yapısal difüzyon hızını anlatır; F'nin bit düzeyinde gerçek bağımlılığını
veya ayırt edici olasılıkları değil.

## 4. Doğrulama sonuçları

| Kontrol | Sonuç |
|---|---|
| Rust birim testleri (lib) | 6 / 6 geçti |
| Rust entegrasyon testleri | 6 / 6 geçti |
| Tam tur tersinirlik (`decrypt(encrypt(x)) == x`) | 500 rastgele örnek + KAT'lardaki tüm bloklar |
| İndirgenmiş tur tersinirlik (0..=32 tur) | 500 rastgele örnek, tur = i mod 33 |
| Bilinen-cevap vektörleri (Rust) | 9 / 9 eşleşti |
| Bağımsız Python referansı | 9 / 9 vektör doğrulandı |
| `sl128 selftest` | 200 rastgele anahtar/blok tersinirlik turu: OK |
| KAT dosyası | [vectors/sl128_v0.1.txt](../vectors/sl128_v0.1.txt) |

"Bağımsız Python referansı" aynı tasarım belgesinden ayrı bir dilde yazılmıştır ve
Rust çıktısıyla karşılaştırılır; farklı donanım/derleyici güvenlik doğrulaması değildir.

## 5. Bu notun kanıtlamadığı şeyler

- Diferansiyel, doğrusal, boomerang, integral, sıfır-korelasyon, rotational-XOR,
  cebirsel, ilgili-anahtar saldırılarına karşı direnç.
- Herhangi bir tur sayısı için güvenlik marjı veya en iyi iz olasılığı.
- Sabit zamanlılık / yan kanal direnci; `mlock`, donanım davranışı, derleyici
  optimizasyonları incelenmedi.
- Zayıf anahtar sınıfları, anahtar eşdeğerliği, kaydırmalı (slide) saldırılar,
  sabit nokta / kısa döngü yapıları.
- İstatistiksel rastgelelik test paketlerinin (ör. NIST SP 800-22) sonuçları — ayrıca
  bunlar bir blok şifrenin güvenliği için uygun kanıtlar değildir.
- Gerçek performans ve bellek davranışı (henüz ölçülmedi).

## 6. Sıradaki analiz adımları

Ayrıntılı plan [RESEARCH_PLAN.md](RESEARCH_PLAN.md) dosyasındadır. Öncelik sırası:

1. Çok sayıda rastgele anahtar/blokla çığ ve tur difüzyonu örneklemini genişletmek.
2. İndirgenmiş turlar için ayırt edici (diferansiyel/doğrusal) saldırı denemeleri
   ve ARX toplama/yuvarlama geçişlerinin olasılık analizi.
3. Anahtar programına yönelik ilgili-anahtar ve kaydırmalı saldırı denemeleri.
4. Bulgulara göre tur sayısını/tasarımı değiştirmek (yeni sürüm + yeni KAT).
5. Ancak tüm bunlar ve bağımsız inceleme sonrası güvenlik hakkında konuşmak —
   bu hat üretim için tasarlanmadı.
