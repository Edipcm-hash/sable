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
| Rust entegrasyon testleri | 7 / 7 geçti (20 Aralık: bit etki matrisi testi eklendi) |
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

---

## 7. Literatür sonrası ikinci deney turu (20 Aralık 2026)

Kaynaklar ve sentez: [LITERATURE.md](LITERATURE.md), ayrıntılı notlar
[research/](research/). Bu bölümdeki yeni sayılar, aksi belirtilmedikçe Rust release
ikilisi (`sl128 survey`) veya `lab/analysis/` altındaki Python betikleriyle üretildi.

### 7.1 Çok örnekli çığ ve 128×128 bit etki matrisi

Tek sabit örnek yanılgısını azaltmak için `sl128 survey` 32 rastgele anahtar/blok
örnekliyor (deterministik SplitMix fixture; kriptografik amaç yok).

| Ölçüm | Sonuç |
|---|---|
| Düz metin tam-tur çığ, 32 örnek | Örnek ortalamaları: ort **63.893**, min 63.094, max 64.508, std 0.361; tüm bitlerin min/max 45/84 |
| Anahtar tam-tur çığ, 8 örnek | Örnek ortalamaları: ort **64.065**, min 63.449, max 64.410; tüm bitlerin min/max 46/82 |
| Tur ortalaması (32 örnek) | 1: 8.412; 2: 23.927; 3: 39.878; 4: 55.372; 5: 63.577; 6: 64.037; 8: 64.078; 16: 64.080; 32: 63.893 |
| Bit etki matrisi (1 sabit anahtar, 64 rastgele blok, 16384 hücre) | ort **0.5000**, min 0.2500, max 0.7344, std 0.0626; <0.40: 845 hücre, >0.60: 880 hücre |

Yorum: Örnek ortalaması ~64'e yakınsıyor; 4. turda 55.372, 5. turda 63.577. Bit etki
matrisinin ortalaması 0.5, standart sapması 0.0626 ≈ √(0.25/64) ile Binom(64, 0.5)
beklentisiyle uyumlu. Aşırı düşük/yüksek etkileşimli hücre yoğunluğu rastgele beklenti
düzeyinde. Bunlar yalnızca **sağlık kontrolü**; kriptografik güvenlik kanıtı değil.

### 7.2 F'nin diferansiyel yapısı, çakışmaları ve dönme davranışı

`python lab/analysis/f_probe.py --samples 6000` (örnek anahtarın ilk tur anahtarları
`k0=ba939539`, `k1=9b63beb7`; 6000 örnek/bit farkı):

| Girdi XOR farkı Δx | En olası çıktı farkı ΔF | Ampirik p | İkinci en iyi p |
|---:|---:|---:|---:|
| `0x80000000` (bit 31) | `0x80c488c0` | 0.00850 | 0.00467 |
| `0x00008000` (bit 15) | `0x88c080c4` | 0.00317 | 0.00183 |
| `0x00800000` (bit 23) | `0xc080c488` | 0.00267 | 0.00183 |
| `0x00000080` (bit 7) | `0xc488c080` | 0.00200 | 0.00117 |
| `0x00040000` (bit 18) | `0xc6040664` | 0.00183 | 0.00133 |

- `Δx=0x80000000` için en iyi çıktı farkı **dokuz farklı anahtarda da aynı**
  (`0x80c488c0`); ampirik p 0.00617–0.00933 aralığında. Bu, 2-tur karakteristiğinin
  neden anahtardan büyük ölçüde bağımsız göründüğünü açıklar.
- **F non-injektiftir.** Örnekler (ilk tur anahtarıyla): `F(0x0000d51c) = F(0x0000e876)
  = 0x99e0c2f1` (x⊕y = `0x00003d6a`); sabit anahtarla `F(0x0001271c)=F(0x000162bb)`,
  sıfır anahtarla `F(0x0000cfc7)=F(0x000120c6)`. Yani F bir permütasyon değildir;
  bijectif S-box'a dayanan integral/aktif S-box argümanları doğrudan taşınamaz.
- **Aynı anahtarla döndürülmüş girdi** (`F(rol(x,r),k0,k1) = rol(F(x,k0,k1),r)`):
  test edilen r∈{1,7,8,12,16,31} için 0/20000 eşleşme (global dönme simetrisi yok).
- **Girdi ve iki alt anahtar birlikte döndürülürse:** r=1 için 33/20000, r=31 için
  34/20000 eşleşme; diğer test edilen r'lerde 0 veya 1. Bu F düzeyinde zayıf bir
  dönme ilişkisidir; anahtar programı dönme-simetrik olmadığından tam şifre RX
  ayırt edicisi DEĞİLDİR, araştırılması gerekir.
- **Ampirik RX taraması (sabit anahtar, α=0, x'=rol(x,r)):** 1, 2 ve 3 tur; r∈{1,2,3,7,
  8,12,16,24,31}; her konfigürasyonda 20000 çift. Çıktı RX farkı 20000 örnekte tamamen
  farklı (en iyi tekrar 1/20000). Bu örneklemde sinyal yok; negatif sonuç güvenlik
  kanıtı değil, diğer α ve anahtar maskeleri taranmadı.

### 7.3 CASCADA ile otomatik XOR-diferansiyel iz araması

Kurulum: `lab/tools/CASCADA` (MIT; klon, `lab/tools/` ignored), Python 3.12 venv,
`z3` çözücüsü. Model `lab/analysis/cascada_sl128.py`; Rust/Python referansıyla 0, 1,
2, 4, 8 turda aynı sonucu verdi. Sabit anahtar modeli: pre-beyazlatma + ilk r tur;
anahtar sabit (tek-anahtar diferansiyel modeli).

| Arama | Sonuç |
|---|---|
| 1–2 tur, tüm girdi farkları üzerinden optimal ağırlık (`weight` modu) | 300 s içinde tamamlanmadı; 2 turda çok sayıda aday arasında ağırlık araması zor. `validity` modu 1 tur ve 2 tur için geçerli karakteristik verdi (ağırlıklar sırasıyla ~21.28, ~245.58); bunlar optimize değil, yalnızca varlık örneği. |
| **2 tur, sabit girdi farkı `(80000000,0,0,0)`** | **Ağırlık 7**: `(80000000,00000000,00000000,00000000) → (00000000,00000000,80000000,80c488c0)`. 1.3 s. |
| 2 tur, sabit girdi farkı `(0,80000000,0,0)` | En iyi ağırlık **27.228** (246.5 s), çıktı `(004007c0,02040204,00000000,80000000)`. |
| 3 tur, sabit girdi farkı `(80000000,0,0,0)` | Bu oturumda tamamlanmadı; arama durduruldu (daha uzun süre/farklı çözücü gerekebilir). |
| 1 tur RX (`RXDiff`), ağırlık araması | 300 s içinde tamamlanmadı; ampirik RX taraması için §7.2'ye bakın. |

2-tur ağırlık-7 karakteristiğinin ampirik doğrulaması (`lab/analysis/verify_trail.py`):

| Anahtar | Örnek | Eşleşme | p |
|---|---:|---:|---:|
| Örnek anahtar | 100000 | 777 | **0.00777** |
| Rastgele-0 | 20000 | 150 | 0.00750 |
| Rastgele-1 | 20000 | 158 | 0.00790 |
| Rastgele-2 | 20000 | 145 | 0.00725 |
| Rastgele-3 | 20000 | 161 | 0.00805 |

Teorik 2^-7 = 0.0078125 ile uyumlu. Açıklama: x0'a konan fark 1. turda F'ye
girmeden x3'e taşınır (ağırlık 0); 2. turda x3'teki `0x80000000` farkı F'den
`0x80c488c0` olarak p≈2^-7 ile çıkar. Bu, 2 turda beklenen bir "gecikmeli aktif dal"
davranışıdır; 32 tura dair bir saldırı değildir. 3. turda bu farkı doğrudan uzatmak
için F'nin `Δ=0x80c488c0` farkına yüksek olasılıklı bir çıktı farkı bulunamadı (40k
örnekte en yüksek tekrar ~3e-5); daha iyi bir 3-tur izi farklı bir yol gerektirir.
**Optimal 2-tur ağırlığı tüm girdi farkları için kanıtlanmadı**; yalnızca verilen sabit
girdi farkı için bulunan en iyi ağırlıktır.

### 7.4 Güncel doğrulama özeti

- Rust testleri: **13** (6 birim + 7 entegrasyon); `cargo clippy --all-targets -- -D
  warnings` temiz; `cargo fmt --check` temiz.
- Bağımsız Python referansı: **9/9 KAT** vektörü doğrulandı.
- CASCADA modeli sabit değerlerde referansla 0,1,2,4,8 turda aynı.
- Yeni analiz betikleri: `sl128 survey`, `lab/analysis/f_probe.py`,
  `verify_trail.py`, `rx_empirical.py`, `cascada_sl128.py`, `cascada_targeted.py`.

### 7.5 Sınırlar ve sonraki adımlar

Bu bölümdeki sonuçlar hâlâ kriptanaliz literatürünün en kolay katmanıdır:
istatistik, F diferansiyel taraması ve 2 tur SMT izi. Doğrusal izler, 3+ tur
diferansiyeller, integral/division property, boomerang/DL, ilgili-anahtar ve anahtar
programı eşdeğerlik analizleri yapılmadı. Ayrıntılı kaynak sentezi ve öncelik sırası
[LITERATURE.md](LITERATURE.md) §5'tedir. Hiçbir sonuç 32 tur veya üretim güvenliği
hakkında iddia değildir.
