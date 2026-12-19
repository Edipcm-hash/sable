# Sable Lab — Araştırma Hattı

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

## Mevcut içerik: SL-128 v0.1

İlk deneysel şifre: **SL-128** (Sable Lab 128).

| Öğe | Değer |
|---|---|
| Blok boyutu | 128 bit (4 × 32-bit kelime) |
| Anahtar | 256 bit (8 × 32-bit kelime) |
| Tur sayısı | 32 (v0.1 başlangıç değeri; gerekçe için bkz. tasarım) |
| Yapı | 4-dallı Tip-2 genelleştirilmiş Feistel + iki şeritli ARX `F` |
| Beyazlatma | 128-bit ön ve son XOR beyazlatma |
| Anahtar programı | 8 kelimelik anahtar durumunun 34 bloklu ARX türetimi |
| Bağımlılık | Rust referansı: **sıfır harici crate**; Python referansı: yalnızca standart kütüphane |

Durum: **tasarım taslağı + referans uygulama + ilk ölçümler**. Kriptanaliz henüz
yapılmadı; hiçbir güvenlik güvencesi yok.

## Dosyalar

```text
lab/
├── README.md                       bu dosya
├── docs/
│   ├── DESIGN.md                   SL-128 v0.1 tam spesifikasyonu ve gerekçeler
│   ├── ANALYSIS.md                 ilk çığ/difüzyon ölçümleri ve yorum sınırları
│   └── RESEARCH_PLAN.md            sonraki kriptanaliz adımları ve kurallar
├── sl128/
│   ├── Cargo.toml                  bağımlılıksız Rust crate'i
│   ├── src/lib.rs                  şifre çekirdeği
│   ├── src/analysis.rs             Hamming uzaklığı / çığ istatistikleri
│   ├── src/main.rs                 `kat`, `avalanche`, `rounds`, `selftest` CLI'si
│   └── tests/sl128.rs              KAT, tersinirlik, çığ, anahtar programı testleri
├── reference/sl128_ref.py          tasarımdan bağımsız Python referansı
└── vectors/sl128_v0.1.txt          bilinen-cevap test vektörleri (9 adet)
```

## Çalıştırma

```powershell
cd lab\sl128

cargo test --offline                    # 12 Rust testi
cargo run --release --offline -- kat    # KAT vektörlerini yazdır
cargo run --release --offline -- avalanche
cargo run --release --offline -- rounds
cargo run --release --offline -- selftest

python ..\reference\sl128_ref.py        # 9 vektörü bağımsız Python referansıyla doğrula
```

Bu geliştirme ortamında Rust `x86_64-pc-windows-gnu` hedefli ve linker olarak
kök dizindeki `.cargo/config.toml` üzerinden `rust-lld` kullanılıyor. SL-128 crate'i
harici crate kullanmadığından `dlltool`/ağ gerekmez. (Üretim Sable'ın bu makinedeki
derleme notları kök [README](../README.md) dosyasındadır.)

## İlk sonuçlar (özet)

Ayrıntı: [docs/ANALYSIS.md](docs/ANALYSIS.md). Tek sabit örnek üzerinde:

- Düz metin 1-bit çevirme: ortalama **64.430 / 128** bit değişim (rastgele beklenen 64),
  min 55, max 80, std 5.060.
- Anahtar 1-bit çevirme: ortalama **64.512 / 128**, min 49, max 80, std 5.397.
- Anahtar programı 1-bit çevirme: ortalama **2174.660 / 4352** (beklenen 2176).
- `F` tek bit giriş değişimi: ortalama **15.219 / 32** (beklenen 16).
- Tur bazlı ortalama: 1 tur 8.234 → 4 tur 55.906 → 5 tur 64.805; sonra ~64 civarı.

**Bu sayılar güvenlik kanıtı değildir.** Rastgele görünen çıktı, iyi çığ etkisi veya
tersinirlik yeni bir şifreyi güvenli yapmaz. Gerçek kriptanaliz yol haritası
[docs/RESEARCH_PLAN.md](docs/RESEARCH_PLAN.md) dosyasındadır.

## Kurallar

1. Buradaki hiçbir primitif üretim Sable'da veya gerçek sırların korunmasında kullanılmaz.
2. Güvenlik iddiası ancak yıllarca süren bağımsız kriptanaliz ve incelemeden sonra,
   o da temkinli biçimde tartışılabilir. "Testler geçti" güvenlik kanıtı değildir.
3. Olumsuz sonuçlar (kırılan tur sayısı, zayıf anahtar sınıfı, ayırt edici) saklanmaz;
   tasarım sürümü ve KAT dosyası güncellenir.
4. Bir tasarım değişikliği yeni sürüm numarası alır (v0.2, v0.3, ...); eski KAT'lar
   arşivde kalır.
5. Üretim hattı ile kod, bağımlılık veya kripto malzeme paylaşılmaz.
