# SL-128 v0.2 — Ölçüm ve doğrulama notu

> **Türkçe** | [English](ANALYSIS_v0.2.en.md)

**Tarih:** 20 Aralık 2026 — Sable v0.2.0-alpha.1
**Durum:** Araştırma notu; güvenlik kanıtı değildir. SL-128 v0.2 üretim dışıdır.

## 0. v0.1'den fark nedir?

SL-128 v0.2, v0.1'in **tur sabiti üreticisini** değiştirir; blok/anahtar boyutları,
tur sayısı (32), GFN yapısı, F, anahtar karıştırma geçişi ve tüm diğer sabitler aynıdır.

v0.1'de `RC(4) = RC(39) = 0x0747f649` tekrarı bulunmuştu. v0.2'de RC üreticisi
SplitMix64 son-karıştırıcısına geçirildi; üretilen ilk 68 sabitin (n=0..=67) tamamı
benzersiz ve sıfır değildir. Bu değişiklik **tüm anahtar programlarını ve tüm
şifreli metinleri değiştirir**. Bu nedenle:

> **v0.1 ANALYSIS.md'deki sayısal ölçümler v0.2 için geçerli değildir.** Bu belge
> v0.2 üzerinde yapılan yeni ölçümleri içerir; eski belge tarihsel kayıt olarak kalır.

Yeni üretim:
`RC(n) = low32(z) XOR high32(z)`, burada `z = SplitMix64_final( (KS_XOR<<32 | GOLDEN) XOR n )`.
Tam tanım [DESIGN.md](DESIGN.md) §4.1'dedir.

### v0.2'de yapılan doğrulamalar

| Kontrol | Sonuç |
|---|---|
| Rust lab testleri | **14/14** (7 birim + 7 entegrasyon; RC benzersizlik/tekrar testi dahil) |
| Bağımsız Python referansı | yeni `sl128_v0.2.txt` vektörleri: **9/9** |
| RC tekrarsızlığı | 68/68 benzersiz, sıfır yok, RC(4)≠RC(39) |
| key_mix_pass tersinirlik | 2000/2000 |
| CASCADA modeli ↔ Python referansı | 0,1,2,4,8 turda aynı |
| `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` | temiz |

Eski KAT dosyası `lab/vectors/sl128_v0.1.txt` arşivde korunur; v0.2 referansı onu
doğrulamaz (farklı RC). Yeni dosya `lab/vectors/sl128_v0.2.txt` ve varsayılan Python
referansı bu yeni dosyayı kullanır.

## 1. İstatistiksel sağlık (`sl128 survey`, `rounds`)

`cargo run --release --offline -- survey` (32 rastgele anahtar/blok):

| Ölçüm | Sonuç |
|---|---|
| Düz metin çığ ortalaması | **64.232/128** (örnek ort. 63.195–65.109, std 0.459; bit aralığı 44–85) |
| Anahtar çığ ortalaması (8 anahtar/blok) | **63.834/128** (63.207–64.348; bit aralığı 43–83) |
| 128×128 bit etki matrisi (64 blok, 16384 hücre) | ort **0.4999**, std 0.0625, min 0.2656, max 0.7500 |
| Etki matrisi hücre dağılımı | <0.40: 864; >0.60: 803 |
| Tur ortalaması (32 örnek) | 1→8.497, 2→23.981, 3→40.001, 4→55.396, 5→63.313, 6→63.959, 8→63.925, 16→63.873, 32→64.232 |

Rastgele bir 128-bit çıktıda beklenen çığ 64'tür; etki matrisi hücreleri Binom(64,0.5)
ile uyumludur. Bu, güvenlik kanıtı değildir.

## 2. F diferansiyeli ve 2-turlu aday iz

`f_probe.py --samples 6000`: 6 örnek anahtar (ilk tur anahtarları değişik) üzerinde
en iyi tek-bit fark `Δx=0x80000000 → Δout=0x80c488c0`; p̂ **0.00617–0.00950**.
F non-injektiftir (örneğin ilk tur anahtarıyla
`F(0x0001594b)=F(0x00018a2c)=0xa1822285`). Aynı anahtarla döndürülmüş girdide
global dönme simetrisi yok; girdi+iki alt anahtar birlikte döndürülünce r=1 ve
r=31'de ~33–34/20000 eşleşme görülür (F düzeyi, tam şifre simetrisi değil).

`CASCADA` hedefli arama (v0.2 modeli, aynı sabit örnek anahtar; `ch_model.error()≈8.3985`):
2 tur, `Δin=(80000000,0,0,0)` için **ağırlık tahmini 7** olan aday:

```text
Δin  = 80000000 00000000 00000000 00000000
Δout = 00000000 00000000 80000000 80c488c0
```

`verify_trail.py` (v0.2): örnek anahtar **705/100000 = 0.00705**; dört rastgele
anahtarda 0.00700–0.00765 (20k örnek/anahtar). Teorik model 2^-7≈0.0078125;
örneklem sapması bu büyüklükte mümkündür. CASCADA ağırlık modeli yaklaşıktır
(`ch_model.error()>0`); **ağırlığın optimal olduğu gösterilmez** ve bu 32 tura karşı
bir saldırı değildir.

### v0.1'den kalan uyarı (v0.2 için yeniden aranmadı)

v0.1'de 3-tur için bulunan ağırlık tahmini 26.313 adayı `trail_verify` ile
2^32 örnekte **0 eşleşme** vermişti (model beklentisi ≈51.5) ve doğrulanamadı.
Bu aday v0.1 anahtar programına aitti; v0.2'de 3-tur CASCADA araması yeniden
çalıştırılmadı. Dolayısıyla v0.2 için 3+ tur diferansiyel sonucu yoktur.

## 3. Doğrusal korelasyon (`linear_probe.py`)

Ayarlar: F için N=200000 × 3 anahtar; tam şifre için N=100000, 2–8 tur, tek-bit
maskeler, tek sabit anahtar.

| Ölçüm | v0.2 sonucu |
|---|---|
| F maks |corr| (örnek/ilk tur anahtarı) | **0.00765**; üç anahtarda 0.00725–0.00834 |
| F ortalama |corr| | 0.00173–0.00185 (rastgele referans ~0.0017–0.002) |
| Tam şifre 2–8 tur maks |corr| | **0.01214–0.01296** |
| Tam şifre 2–8 tur ortalama |corr| | 0.00250–0.00254 |
| |corr|>0.02 hücre sayısı | 0 (her tur ve F) |

Tek-bit taramanın örneklem tabanı ~0.014'tür; bu tablonun altındaki farklar güvenlik
kanıtı değildir. Çok-bit maskeler, linear hull, zero-correlation ve CASCADA doğrusal
SMT bu turda da yapılmadı; CASCADA `LinearMask` sabit eklemeli `BvAdd_{·,c}` kısmi
modeli desteklemiyor.

## 4. İntegral / denge (`integral_probe`)

16-bit alt/üst ve 20-bit alt uzaylarla 1–10 tur tarandı. Sabit olmayan dengeli
çıktı kelimeleri **yalnızca 1–4 turda** gözlendi; 5–10 turda hiçbir aday yok.
x0 için r=1→kelime 3, r=2→kelime 2, r=3→kelime 1, r=4→kelime 0; x1 ve x2
benzer biçimde 3 tura kadar, x3 3 tura kadar uzanıyor. Bu bir division-property
ispatı değildir; tam 32-bit kelime (2^32 blok) taranmadı.

## 5. RX ve ilgili-anahtar taramaları

- `rx_empirical.py`: sabit anahtar, α=0, 1–3 tur, r∈{1,2,3,7,8,12,16,24,31},
  20k örnek/konfigürasyon: **hiçbir konfigürasyonda tekrar >1/20000**; sinyal yok.
- `key_schedule_probe.py`: 68 sabit benzersiz/sıfır değil; `key_mix_pass` tersinir
  2000/2000; 6 özel/simetrik anahtarda 34 blok benzersiz, sıfır blok yok;
  `K'=rol(K,r)`, `P'=rol(P,r)` (r∈{1,8,16,31}, 1–2 tur) 20k örnekte en iyi tekrar
  1/20000. Bu ilgili-anahtar uzayının çok küçük bir dilimidir.

## 6. Kapsam ve sonraki işler

Bu not v0.1'in tüm analizlerinin v0.2'de yeniden üretildiği iddiasında değildir.
v0.2 için yeniden çalıştırılanlar: istatistiksel survey, F probe, 2-turlu CASCADA
hedefli arama + ampirik doğrulama, doğrusal tek-bit tarama, integral denge taraması,
RX taraması, anahtar programı probe'ları, KAT ve Rust/Python testleri.

Henüz yapılmayanlar: 3+ tur CASCADA aramaları, tüm-girdi optimal aramalar,
çok-bit doğrusal/linear hull/zero-correlation, boomerang, DL, division-property/MP,
cebirsel derece ve CASCADA ile ilgili-anahtar SMT. 32 tur güvenlik marjı veya
kanıtlanmış güvenlik yoktur. Tasarım yine deneyseldir.
