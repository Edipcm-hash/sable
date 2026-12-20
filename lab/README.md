# Sable Lab — Araştırma Hattı

> **Türkçe** | [English](README.en.md)

> **ÜRETİM DIŞI — ARAŞTIRMA / EĞİTİM / DENEY.**
> Bu klasördeki tasarım, kod ve vektörler **kriptografik güvenlik iddiası taşımaz**.
> Yeni tasarlanmış bir primitifi inceliyoruz; bağımsız kriptanaliz görmeden "güvenli"
> denemez. Gerçek verilerinizi bu kodla şifrelemeyin.
>
> Üretimdeki **Sable** (standart primitifler: X25519 + ML-KEM-768, AES-256-GCM)
> bu klasörden bağımsızdır; bu kodu içe aktarmaz, kullanmaz ve buradaki hiçbir
> sonuca dayanmaz.

## Amaç

Sable Lab, "kendi şifreleme algoritmamızı sıfırdan yazmak" fikrinin **araştırma ve
öğrenme** tarafını güvenli biçimde yürütmek için açıldı:

- özgün (yeni düzenlenmiş) bir blok şifre tasarlamak,
- tasarımı açık ve yeniden üretilebilir biçimde belgelemek,
- bağımsız referans uygulamalar ve test vektörleri üretmek,
- tasarımı kırmayı denemek: önce istatistiksel sağlık, sonra yapısal kriptanaliz.

Buradaki "özgün", bilinen kavramları (Feistel ağı, ARX, yuvarlamalı sabitler) yeni bir
düzenle birleştirmek anlamındadır. Hiçbir şifre "her şeyden bağımsız" değildir; yeni
tasarımın güvenliği de özgünlüğünden değil, yapılan saldırıların başarısızlığından gelir.
Bu yüzden bu hattın çıktısı üretim Sable'a **terfi etmez**.

## Mevcut içerik: SL-128 v0.2

İlk deneysel şifre: **SL-128** (Sable Lab 128).

| Öğe | Değer |
|---|---|
| Blok boyutu | 128 bit (4 × 32-bit kelime) |
| Anahtar | 256 bit (8 × 32-bit kelime) |
| Tur sayısı | 32 (v0.2'de de değişmedi; gerekçe için bkz. tasarım) |
| Yapı | 4-dallı Tip-2 genelleştirilmiş Feistel + iki şeritli ARX `F` |
| Beyazlatma | 128-bit ön ve son XOR beyazlatma |
| Anahtar programı | 8 kelimelik anahtar durumunun 34 bloklu ARX türetimi |
| Bağımlılık | Rust referansı: **sıfır harici crate**; Python referansı: yalnızca standart kütüphane |

Durum: **tasarım taslağı + referans uygulama + KAT + istatistiksel ölçümler + literatür
sentezi + 2-tur diferansiyel adayı**. v0.2, v0.1'de bulunan `RC(4)=RC(39)` tur sabiti
tekrarını giderir (diğer tüm tasarım öğeleri aynıdır). Kriptanaliz başlangıç
aşamasında; hiçbir güvenlik güvencesi yok. v0.1 ölçümleri tarihsel kayıttır.

## Dosyalar

```text
lab/
├── README.md                       bu dosya
├── docs/
│   ├── DESIGN.md                   SL-128 v0.2 tam spesifikasyonu ve gerekçeler
│   ├── ANALYSIS_v0.2.md            v0.2 ölçümleri, doğrulama ve sınırlar
│   ├── ANALYSIS.md                 v0.1 tarihsel analiz arşivi
│   ├── LITERATURE.md               kaynaklı literatür sentezi + saldırı/savunma tablosu
│   ├── RESEARCH_PLAN.md            sonraki kriptanaliz adımları ve kurallar
│   └── research/                   dört odaklı literatür notu (GFN, ARX, anahtar, ileri)
├── sl128/
│   ├── Cargo.toml                  bağımlılıksız Rust crate'i
│   ├── src/lib.rs                  şifre çekirdeği
│   ├── src/analysis.rs             çığ, tur, bit etki matrisi, anahtar programı ölçümleri
│   ├── src/main.rs                 `kat`, `avalanche`, `survey`, `rounds`, `selftest`
│   ├── examples/integral_probe.rs  ampirik integral/denge taraması
│   └── tests/sl128.rs              KAT, tersinirlik, çığ, etki matrisi testleri
├── analysis/                       Python deneyleri (f_probe, verify_trail, rx_empirical,
│                                   linear_probe, key_schedule_probe, cascada_*)
├── reference/sl128_ref.py          tasarımdan bağımsız Python referansı
└── vectors/
    ├── sl128_v0.2.txt              güncel bilinen-cevap vektörleri (9 adet)
    └── sl128_v0.1.txt              arşiv vektörleri (eski RC; v0.2 ile uyumlu değil)
```

`lab/tools/` (CASCADA, ArxPy klonları, Python 3.12 venv) git tarafından izlenmez;
kurulum `lab/analysis/README.md` dosyasındadır.

## Çalıştırma

```powershell
cd lab\sl128

cargo test --offline                    # 14 Rust testi (v0.2 RC tekrarsızlık testi dahil)
cargo run --release --offline -- kat    # KAT vektörlerini yazdır
cargo run --release --offline -- avalanche
cargo run --release --offline -- survey  # çok örnekli çığ + bit etki matrisi
cargo run --release --offline --example integral_probe  # integral/denge taraması
cargo run --release --offline --example trail_verify    # v0.1 3-tur adayı (tarihsel)
cargo run --release --offline -- rounds
cargo run --release --offline -- selftest

python ..\reference\sl128_ref.py        # 9 vektörü bağımsız Python referansıyla doğrula

# Python deneyleri (kök dizinden; tam liste lab/analysis/README.md)
python lab\analysis\f_probe.py --samples 6000
python lab\analysis\verify_trail.py
python lab\analysis\rx_empirical.py
python lab\analysis\key_schedule_probe.py
python lab\analysis\linear_probe.py        # numpy gerekir
```

Bu geliştirme ortamında Rust `x86_64-pc-windows-gnu` hedefli ve linker olarak
kök dizindeki `.cargo/config.toml` üzerinden `rust-lld` kullanılıyor. SL-128 crate'i
harici crate kullanmadığından `dlltool`/ağ gerekmez. (Üretim Sable'ın bu makinedeki
derleme notları kök [README](../README.tr.md) dosyasındadır.)

## Sonuçlar (özet)

Ayrıntı: [docs/ANALYSIS_v0.2.md](docs/ANALYSIS_v0.2.md) ve
[docs/LITERATURE.md](docs/LITERATURE.md). v0.1 sayıları tarihsel kayıttır ve
v0.2'ye taşınmaz.

### v0.2 ölçümleri (özet)

- 32 anahtar/blokta düz metin çığ **64.232/128**, anahtar çığı **63.834/128**;
  etki matrisi ort **0.4999** (std 0.0625, 16384 hücre); tur ortalaması
  1→8.497, 4→55.396, 5→63.313, 32→64.232.
- F'de `Δx=0x80000000 → 0x80c488c0`, p̂≈0.0062–0.0095; F non-injektif.
- CASCADA 2-tur adayı: ağırlık tahmini **7**, aynı `Δin/Δout`; v0.2'de ampirik
  705/100000≈0.00705 (rastgele anahtarlar 0.00700–0.00765). Optimal olduğu gösterilmedi.
- Doğrusal: 2–8 turda tek-bit |corr| maks 0.01296 (hiçbir >0.02 yok), ortalama ~0.0025.
  F maks |corr| 0.00834 (N=200000).
- İntegral: sabit olmayan dengeli kelimeler yalnız 1–4 turda; 5–10 turda yok.
- RX (1–3 tur) ve ilgili-anahtar dönme (1–2 tur) taramaları: sinyal yok.
- `key_mix_pass` tersinirlik 2000/2000; **68/68 RC benzersiz, sıfır yok, RC(4)≠RC(39)**.
- KAT: yeni `sl128_v0.2.txt` 9/9 (Rust ve bağımsız Python); Rust lab testleri 14/14.

### v0.1 arşiv sonuçları (v0.2'ye taşınmaz)

İlk tek-örnek ölçümü (v0.1, 19 Aralık): düz metin 1-bit çığ **64.430/128**, anahtar
1-bit çığ **64.512/128**, anahtar programı **2174.660/4352**, F çığ **15.219/32**;
tur ortalaması 1→8.234, 4→55.906, 5→64.805.

20 Aralık'ta literatür taraması sonrası eklenenler:

- 32 rastgele anahtar/blokla çok örnekli çığ: düz metin **63.893/128**, anahtar
  **64.065/128**; tur ortalamaları 1→8.412, 4→55.372, 5→63.577, 32→63.893.
- 128×128 bit etki matrisi (64 blok): ortalama **0.5000**, std 0.0626; rastgele
  Binom(64, 0.5) beklentisiyle uyumlu.
- `F`'nin `Δx=0x80000000` farkı için en olası çıktı farkı `0x80c488c0`, p≈0.006–0.009
  (dokuz anahtarda aynı); F **non-injektif** (çakışma örneği bulundu).
- CASCADA/SMT ile **2 turda ağırlık tahmini 7** olan aday karakteristik:
  `(80000000,0,0,0) → (0,0,80000000,80c488c0)`; ampirik p≈0.00777 (100k örnek),
  dört rastgele anahtarda da ~0.0073–0.0081. Bu 32 turu tehdit etmez.
- **3 turda** CASCADA adayı (ağırlık tahmini **26.313**): `(80000000,0,0,0) → (0,80000000,004007c0,02040204)`
  (839 s). `trail_verify` ile 2^32 rastgele çiftte **0 eşleşme** (model beklentisi ≈51.5):
  aday doğrulanamadı/geçersiz. CASCADA ağırlık modeli bu devre için yaklaşık
  (`ch_model.error()≈7.94>0`) olduğundan bu ağırlıkların **optimal olduğu gösterilmedi**.
- Ampirik RX taraması (sabit anahtar, α=0, 1–3 tur): bu örneklemde sinyal yok.
- Ampirik doğrusal korelasyon: 2–8 turda tek-bit korelasyonlar 100k örnekte gürültü
  düzeyinde (|corr|>0.02 yok); 1 turda 64 yapısal korelasyon var.
- Ampirik integral: 16-bit/20-bit alt uzaylarla sabit olmayan dengeli kelimeler
  yalnız 4 tura kadar; 5–10 turda yok. Tam 32-bit kelime ve division-property ispatı yok.
- Anahtar programı: her `key_mix_pass` tersinir (2000/2000 test); v0.1'de **RC(4)=RC(39)**
  tur sabiti tekrarı bulundu (v0.2'de düzeltildi); ilk ilgili-anahtar dönme
  taraması (1–2 tur) sinyal vermedi.
- Tüm-girdi optimal 2 tur araması ve 1 tur RX SMT araması tamamlanmadı; sınırlar
  [docs/ANALYSIS.md](docs/ANALYSIS.md) §7–§8'de. Bağımsız doğrulama:
  [docs/research/independent-verification.md](docs/research/independent-verification.md).

**Bu sayılar güvenlik kanıtı değildir.** Rastgele görünen çıktı, iyi çığ etkisi veya
tersinirlik yeni bir şifreyi güvenli yapmaz. Literatür sentezi ve öncelikler:
[docs/LITERATURE.md](docs/LITERATURE.md), [docs/RESEARCH_PLAN.md](docs/RESEARCH_PLAN.md).

## Kurallar

1. Buradaki hiçbir primitif üretim Sable'da veya gerçek sırların korunmasında kullanılmaz.
2. Güvenlik iddiası ancak yıllarca süren bağımsız kriptanaliz ve incelemeden sonra,
   o da temkinli biçimde tartışılabilir. "Testler geçti" güvenlik kanıtı değildir.
3. Olumsuz sonuçlar (kırılan tur sayısı, zayıf anahtar sınıfı, ayırt edici) saklanmaz;
   tasarım sürümü ve KAT dosyası güncellenir.
4. Bir tasarım değişikliği yeni sürüm numarası alır (v0.2, v0.3, ...); eski KAT'lar
   arşivde kalır.
5. Üretim hattı ile kod, bağımlılık veya kripto malzeme paylaşılmaz.
