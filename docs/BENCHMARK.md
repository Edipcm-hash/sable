# Performans ölçümleri — v1.5–v2.2.0

> **Türkçe** | [English](BENCHMARK.en.md)

**Tarih:** 28 Aralık 2026 · **Sürüm:** v1.5 temeli, v1.6 güncellemesi, v1.8 yeniden ölçümü, v2.1 SSH/hibrit probu, v2.2.0 paralel akış gözlemi

Bölüm 2–4, Sable 1.6.0 ölçümlerini tarihsel olarak kaydeder. v1.8 kripto
bağımlılıklarını geçirir ve hızı artırır; v1.8 rakamları §1a'dadır ve yayınlanan
v1.8.0 binary'si ile ölçülmüştür.

`§1b`, hibrit ile klasik SSH alıcılarını ve imza ek yükünü v2.1.0 üzerinde ölçer;
`§1c`, önbellekteki age binary'siyle taze bir v2.1.0–age 1.4.0 karşılaştırması ekler.
`§1d` sonraki sürüm notlarının andığı v2.2.0 gözlemini kaydeder.

Tek bir geliştirme makinesindeki ölçümler. Garanti değil; araçlar arasında
özellik-eşit bir karşılaştırma da değil. Aşağıdaki CLI koşullarının ortamı:
Windows 11 Pro (build 26200), x86_64 GNU, Intel Core Ultra 7 265F (20 mantıksal
CPU), Rust 1.100.0. Makine başka işle meşgul değildi.

## 1. Bellek içi dönüşüm probu (v1.5 temeli)

`examples/transform_bench.rs`, bellek içi bir AES-256-GCM dönüşüm probu. Dosya
G/Ç, KEM, imza ve CLI yükünü içermez.

```powershell
cargo run --release --offline --example transform_bench
```

| Girdi | Şifreleme | Çözme | Şifreli metin |
|---:|---:|---:|---:|
| 4 MiB | 876,9 MiB/s | 873,2 MiB/s | 4.196.883 B |
| 32 MiB | 895,0 MiB/s | 886,4 MiB/s | 33.566.419 B |

Tek koşu. CPU frekansı, arka plan yükü ve derleme ortamı sonucu etkiler.

## 1a. v1.8 bağımlılık geçişi yeniden ölçümü

Sable 1.8.0 (`d6fe3df82961e35c77a09f84eb1e50487c9111041391948f3dae3027b26268ef`,
1.605.632 B) aynı Windows 11 Pro makinesinde age 1.4.0 ile yeniden ölçüldü (x86_64 GNU,
Intel Core Ultra 7 265F, Rust 1.100.0). 64 MiB ve 128 MiB 3'er koşu (medyan); 1 GiB
3 koşu. Sable varsayılan `keygen` Argon2id ayarlarını (19 MiB, t=2) kullandı ve
`decrypt` kimlik kilidi açmayı içerir; age korumasız kimlik kullandı. Süreler dosya
G/Ç ve süreç başlangıcını içerir. Bu uçtan uca karşılaştırmadır, ilkel düzeyde
benzer özellikli bir benchmark değildir.

| Girdi | Sable şifreleme | Sable çözme | age şifreleme | age çözme | age'in yüzdesi olarak Sable (şifrele/çöz) |
|---:|---:|---:|---:|---:|---:|
| 64 MiB | 0,070 sn — 908,1 MiB/s | 0,085 sn — 752,3 MiB/s | 0,055 sn — 1169,4 MiB/s | 0,054 sn — 1195,5 MiB/s | %77,7 / %62,9 |
| 128 MiB | 0,131 sn — 978,0 MiB/s | 0,148 sn — 867,1 MiB/s | 0,101 sn — 1263,1 MiB/s | 0,097 sn — 1313,1 MiB/s | %77,4 / %66,0 |
| 1024 MiB | 1,033 sn — 991,3 MiB/s | 1,007 sn — 1017,0 MiB/s | 0,774 sn — 1323,8 MiB/s | 0,750 sn — 1365,9 MiB/s | %74,9 / %74,5 |

v1.8, Sable şifreleme hızını aşağıdaki v1.6 satırlarındaki age'in yaklaşık %42–47'sinden
64 / 128 / 1024 MiB için **%77,7 / %77,4 / %74,9**'a, çözme hızını **%62,9 / %66,0 /
%74,5**'e yükseltir. 1 GiB için "age 1.4 hızının en az %80'i" hedefi hâlâ
**karşılanmadı**.

Ayrı tek koşuluk 10 GiB önbellekli/seyrek kontrol v1.8 için Sable'ı **7,365 sn —
1.390,4 MiB/s şifreleme** ve **6,580 sn — 1.556,3 MiB/s çözme** ölçtü; age 1.4.0
7,236 sn — 1.415,2 MiB/s ve 7,635 sn — 1.341,2 MiB/s ölçtü. Bu, önbellekli/seyrek
girdide tek koşudur; temsili rastgele dosya veya düşük bellek ölçümü değildir. Aşağıdaki
v1.6 satırları tarihsel olarak korunur.

## 1b. v2.1.0: hibrit vs SSH klasik, imzasız vs imzalı

Sable 2.1.0 (`f505ad5057fc8805a4e03fa25eb27ea39a8d9ee72bb394e49c666c094f0edaf0`,
1.922.560 B) ile aynı Windows 11 Pro makinesinde ölçüldü (x86_64 GNU, Intel Core Ultra 7
265F, Rust 1.100.0). Her mod için bir ısınma, ardından **3 ölçüm koşusu**; medyanlar
verilir. Rastgele 64/128 MiB girdi; süreler süreç başlatma ve dosya G/Ç'sini içerir.
Hibrit modlar varsayılan Argon2id korumalı bir Sable kimliği kullanır (çözme kimlik
açmayı içerir); SSH modları şifresiz geçici bir Ed25519 anahtarıyla çözer. İmzalı modlar
ek olarak imzalayan kimliği açar ve Ed25519 + ML-DSA-65 ekler. Bu uçtan uca bir CLI
probu, primitif benchmark değildir; `-R` yolu açıkça classical-only'dir (ML-KEM yok) ve
bu sayılar kuantum sonrası korumayı temsil etmez.

```powershell
python scripts/bench_v21.py --sable target/repro-a/release/sable.exe --sizes 64,128 --runs 3
```

| Girdi | Mod | Şifreleme (medyan) | Çözme (medyan) |
|---:|---|---:|---:|
| 64 MiB | hibrit imzasız | 0.080 sn — 804.2 MiB/s | 0.109 sn — 587.2 MiB/s |
| 64 MiB | hibrit imzalı | 0.157 sn — 408.3 MiB/s | 0.144 sn — 444.3 MiB/s |
| 64 MiB | SSH klasik imzasız | 0.070 sn — 917.0 MiB/s | 0.067 sn — 960.8 MiB/s |
| 64 MiB | SSH klasik imzalı | 0.145 sn — 441.5 MiB/s | 0.128 sn — 500.7 MiB/s |
| 128 MiB | hibrit imzasız | 0.133 sn — 960.7 MiB/s | 0.144 sn — 891.3 MiB/s |
| 128 MiB | hibrit imzalı | 0.278 sn — 459.8 MiB/s | 0.266 sn — 480.5 MiB/s |
| 128 MiB | SSH klasik imzasız | 0.133 sn — 961.6 MiB/s | 0.122 sn — 1,049.6 MiB/s |
| 128 MiB | SSH klasik imzalı | 0.263 sn — 487.7 MiB/s | 0.243 sn — 525.8 MiB/s |

Bu tek makine/oturumdaki gözlem: hibrit ve SSH imzasız hızı aynı aralıktadır (SSH çözme
şifresiz test anahtarı kullandığı için Argon2id kilidi açmayı atlar); bu koşularda
gönderen imzası maliyete hâkim oldu (imzalayan kilidi açma + Ed25519 + ML-DSA-65 ile
işlem başına yaklaşık 0.07–0.15 sn), bu boyutlarda etkin hızı kabaca yarıya indirdi.
Bunlar gösterge niteliğinde mühendislik sayılarıdır; regresyon, güvenlik veya yan kanal
iddiası değildir ve var olmayan bağımsız denetimin yerine geçmez.

## 1c. v2.1.0 vs age 1.4.0 yeniden ölçümü

§1a ile aynı yöntem: Sable 2.1.0 (`f505ad50…`, 1.922.560 B) varsayılan Argon2id kimlik
korumasıyla (çözme kilidi açmayı içerir), age 1.4.0 ise korumasız kimlikle; rastgele
64/128/1024 MiB girdi, her biri 3 koşu, medyanlar; süreç başlatma ve dosya G/Ç'si dahil.
Tek makine/oturum; özellik-eşit primitif benchmark değildir.

| Girdi | Sable şifreleme | Sable çözme | age şifreleme | age çözme | Sable'ın age yüzdesi (şifre/çöz) |
|---:|---:|---:|---:|---:|---:|
| 64 MiB | 0.069 sn — 933.6 MiB/s | 0.083 sn — 766.8 MiB/s | 0.054 sn — 1,188.7 MiB/s | 0.051 sn — 1,251.4 MiB/s | 78.5% / 61.3% |
| 128 MiB | 0.130 sn — 985.1 MiB/s | 0.140 sn — 914.6 MiB/s | 0.095 sn — 1,345.5 MiB/s | 0.093 sn — 1,371.2 MiB/s | 73.2% / 66.7% |
| 1024 MiB | 0.974 sn — 1,051.5 MiB/s | 0.998 sn — 1,026.4 MiB/s | 0.733 sn — 1,397.6 MiB/s | 0.772 sn — 1,326.3 MiB/s | 75.2% / 77.4% |

v1.8'e (§1a) göre v2.1 hızı koşu gürültüsü içinde aynı aralıktadır (şifreleme age'in
%78.5 / %73.2 / %75.2'si; çözme %61.3 / %66.7 / %77.4'ü). Önceki "1 GiB'de age 1.4'ün en
az %80'i" hedefi şifrelemede ve küçük boyutlarda hâlâ **karşılanmıyor**. SSH `-R`
(classical-only) ve hibrit/SSH probu §1b'dedir; bu age satırları yalnız normal hibrit
Sable alıcı yolunu kapsar.

## 1d. v2.2.0 paralel akış — tek makine gözlemi

[v2.2.0 sürüm notları](../release-notes/RELEASE_NOTES_v2.2.0.md) 64/128/1024 MiB için en
iyi gözlenen sonuçları kaydeder: şifreleme 900,8 / 941,9 / 1.003,4 MiB/s (age'in
≈%82 / %80,5 / %79,9'u) ve çözme 572,7 / 705,2 / 846,0 MiB/s (age'in ≈%52 / %58 /
%63'ü). Bunlar gürültülü tek makine gözlemleridir; çok koşulu ham tablo saklanmadı ve
%80 hedefi güvenilir biçimde karşılanmadı.

## 2. Uçtan uca CLI karşılaştırması

Sable 1.6.0 (`01d2f1709fd86a25640de791e8fd0b812d29397d05ae484877b45ef0a09142c3`)
age 1.4.0, fcrypt 0.3.8 ve pqcrypt 0.2.0 ile karşılaştırıldı. 64 MiB ve 128 MiB
rastgele dosyalar her araçta 3 kez işlendi; tabloda medyanlar var. Sable
varsayılan `keygen` Argon2id ayarlarını (19 MiB, t=2) kullandı ve `decrypt`
süresine kimlik açma dahil. age, parola korumasız bir kimlik dosyasıyla
varsayılan `age1pq1` alıcısını kullandı. fcrypt varsayılan alıcı modunu ve
otomatik thread ayarını kullandı; gizli anahtar parolası stdin'den verildi.
pqcrypt hibrit alıcıyla çalıştı ve parolayı dosyadan okudu. Süreler dosya G/Ç ve
süreç başlatmayı içerir. Araçlar KEM profili, AEAD seçimi, thread kullanımı ve
anahtarın diskte korunması bakımından farklı; bu bir uçtan uca zamanlama
karşılaştırması, ilkel düzeyde eşit koşullu bir benchmark değil.

| Girdi | Araç | Şifreleme | Çözme |
|---:|---|---:|---:|
| 64 MiB | Sable 1.6.0 | 0,124 sn — 515,9 MiB/s | 0,137 sn — 468,6 MiB/s |
| 64 MiB | age 1.4.0 | 0,058 sn — 1.094,9 MiB/s | 0,053 sn — 1.205,8 MiB/s |
| 64 MiB | fcrypt 0.3.8 | 0,124 sn — 517,7 MiB/s | 0,159 sn — 402,3 MiB/s |
| 64 MiB | pqcrypt 0.2.0 | 0,055 sn — 1.170,9 MiB/s | 0,105 sn — 610,4 MiB/s |
| 128 MiB | Sable 1.6.0 | 0,240 sn — 533,3 MiB/s | 0,248 sn — 517,1 MiB/s |
| 128 MiB | age 1.4.0 | 0,100 sn — 1.277,4 MiB/s | 0,097 sn — 1.324,5 MiB/s |
| 128 MiB | fcrypt 0.3.8 | 0,195 sn — 656,5 MiB/s | 0,239 sn — 536,2 MiB/s |
| 1 GiB | Sable 1.6.0 | 1,877 sn — 545,6 MiB/s | 1,850 sn — 553,6 MiB/s |
| 1 GiB | age 1.4.0 | 0,765 sn — 1.338,1 MiB/s | 0,740 sn — 1.383,5 MiB/s |
| 1 GiB | fcrypt 0.3.8 | 1,067 sn — 959,6 MiB/s | 1,232 sn — 831,3 MiB/s |
| 1 GiB | pqcrypt 0.2.0 | 0,716 sn — 1.431,0 MiB/s | 0,847 sn — 1.208,8 MiB/s |

Sable, age'in şifreleme hızının 64–128 MiB'ta yaklaşık **%42–47'sine**, 1 GiB'ta
**%40,8'ine** ulaştı; çözme hızı 64–128 MiB'ta **%39**, 1 GiB'ta **%40,0**.
ROADMAP'taki "1 GiB'de age 1.4 hızının en az %80'i" hedefi **karşılanmadı**.
64 MiB'ta Sable şifrelemede fcrypt ile aynı seviyede, çözmede ondan hızlıydı;
age ve pqcrypt'in şifreleme hızının gerisindeydi. 1 GiB'ta dördü arasında her iki
işlemde de en yavaştı; pqcrypt şifrelemede 1.431,0 MiB/s, fcrypt 959,6 MiB/s'ye
ulaştı.

Farkın bir kısmı Sable'ın Argon2id kimlik açma maliyeti, bir kısmı AES-GCM'in
age'in ChaCha20-Poly1305 yoluna göre yavaşlığı olabilir; fcrypt ise otomatik
thread kullanıyordu. Bu paylar ayrı ayrı ölçülmedi. Açık bir performans borcu var.

Sable/age satırları `python scripts/bench_age.py --sable <yol> --age <yol>
--sizes 64,128,1024 --runs 3` ile yeniden çalıştırılabilir; betik tek kullanımlık
anahtarlar, rastgele dosyalar üretir ve turu doğrular. fcrypt ve pqcrypt satırları
kendi CLI'larıyla elle ölçüldü; bu betik kapsamında değil.

### 10 GiB akış ölçeği testi (dört araç)

Aynı seyrek (sparse) 10 GiB sıfır dosyada her araç için tek koşu:

| Araç | Şifreleme | Çözme |
|---|---:|---:|
| Sable 1.6.0 | 15,445 sn — 663,0 MiB/s | 14,968 sn — 684,1 MiB/s |
| age 1.4.0 | 7,961 sn — 1.286,3 MiB/s | 7,412 sn — 1.381,6 MiB/s |
| fcrypt 0.3.8 | 7,126 sn — 1.437,0 MiB/s | 9,310 sn — 1.099,9 MiB/s |
| pqcrypt 0.2.0 | 7,621 sn — 1.343,7 MiB/s | 7,862 sn — 1.302,5 MiB/s |

Her turda boyut ve ilk/son 4 KiB eşleşti. Sable çıktısı 10.740.860.115 bayttı. Bu,
önbellekteki/seyrek girdide her araç için tek koşu; rastgele dosya veya düşük bellek
ölçümü değil.

### pqfe 1.7.1 parola konteyneri (27 Aralık 2026)

`pqfe` (PostQuantum.FileEncryption.Tool 1.7.1, .NET 10; `pqfe sample using
PostQuantum.FileEncryption 1.7.1.0`) aynı makinede `scripts/bench_pqfe.py` ile
`--argon2id` kullanan parola tabanlı konteyner yolu üzerinden ölçüldü. 64/128/1024
MiB 3'er kez (medyan); 10 GiB bir kez.

| Girdi | pqfe şifreleme | pqfe çözme |
|---:|---:|---:|
| 64 MiB | 0,201 sn — 318,2 MiB/s | 0,209 sn — 305,5 MiB/s |
| 128 MiB | 0,287 sn — 446,5 MiB/s | 0,289 sn — 443,6 MiB/s |
| 1024 MiB | 1,327 sn — 772,0 MiB/s | 1,374 sn — 745,2 MiB/s |
| 10240 MiB (tek koşu) | 9,432 sn — 1.085,7 MiB/s | 9,236 sn — 1.108,7 MiB/s |

Bu pqfe yolu **parola tabanlıdır ve genel anahtarlı alıcı zarfı oluşturmaz**;
Sable'ın alıcı şifrelemesiyle benzer özellikli bir karşılaştırma değildir. Yalnızca
araç kapsamı boşluğunu kapatır. pqfe'nin isteğe bağlı imza/hibrit API'leri
benchmark edilmedi. 10 GiB satırı tek koşudur, garanti değildir.

### 1 GiB ve 10 GiB tepe çalışma kümesi

Süreç çalışırken Windows `GetProcessMemoryInfo` / `PeakWorkingSetSize` okundu (2 ms
aralıkla sorgulandı; tepe değeri işletim sistemi tutar). Tablo, işletim sisteminin
bildirdiği tepe çalışma kümesidir; bellek limiti testi değil.

| İşlem | 1 GiB | 10 GiB |
|---|---:|---:|
| Sable şifreleme | 7,1 MiB | 7,1 MiB |
| Sable çözme (Argon2id kimlik açma dahil) | 24,8 MiB | 24,8 MiB |
| age şifreleme | 8,7 MiB | 8,7 MiB |
| age çözme | 8,7 MiB | 8,7 MiB |

Sable çözme tepesi Argon2id kimlik maliyetiyle uyumludur. Tepe çalışma kümesi
rakamları fiziksel bellek veya RSS garantisi değildir.

### Sınırlı bellek ve soğuk önbellek koşuları (27 Aralık 2026)

Bunlar operasyonel kontrollerdir; fiziksel bellek, RSS veya yan kanal garantisi değildir.

Windows (yerel, 256 MiB rastgele dosya, **32 MiB Job Object `ProcessMemoryLimit`**):
şifreleme **0,263 sn — 972,1 MiB/s**, tepe çalışma kümesi **6,8 MiB**; çözme
**0,279 sn — 919,0 MiB/s**, tepe **24,7 MiB**; geri dönüş SHA-256 eşleşti. 8 MiB
sınırında şifreleme geçti, çözme `memory allocation of 19922944 bytes failed` ile
başarısız oldu; bu, sınırın uygulandığını doğrular. 32 MiB koşusu 19 MiB Argon2id
kimlik maliyeti için pay bırakır. Komut:
`python scripts/bench_memory.py --sable target/repro-a/release/sable.exe --size-mib 256 --limit-mib 32`.

Linux (GitHub Actions `ubuntu-latest`, koşu
[`52090367120`](https://github.com/Edipcm-hash/sable/actions/runs/52090367120);
512 MiB rastgele dosya, **RLIMIT_AS 96 MiB**): sıcak **342,0 MiB/s şifreleme**,
**352,0 MiB/s çözme**, tepe **3,6 / 22,2 MiB**; soğuk önbellek isteğiyle (her
ölçüm işleminden önce `posix_fadvise(DONTNEED)`) **256,4 / 197,2 MiB/s**, aynı
tepeler; geri dönüş eşleşti. Linux ve Windows rakamları doğrudan karşılaştırılabilir
değildir. Soğuk önbellek isteği en iyi çabadır; fiziksel önbellek durumu garanti
edilmez. Windows bu betikten sistem dosya önbelleğini boşaltamaz.

## 3. Henüz ölçülmeyenler

- jfcrypt zamanlanmadı: mevcut kaynağı Unix fd API'leri kullanıyor ve bu ortamda
  Windows için derlenmedi. pqfe 1.7.1 ayrıca parola konteyneri olarak ölçüldü (yukarıda);
  alıcı/hibrit API'si benchmark edilmedi.
- CPU profili, çekişme, ısınma ve Windows soğuk önbellek koşusu ölçülmedi. 10 GiB
  sonucu tek koşu ve 10 GiB soğuk önbellek koşusu yapılmadı.
- İmza, KEM ve Argon2id maliyetleri ayrıştırılmadı. Sable'ın `--sign` yolu,
  Ed25519/ML-DSA-65 doğrulama ve Windows DACL kontrolleri burada zamanlanmadı.
- 10 GiB testi seyrek sıfır dosya kullandı; rastgele veri ve soğuk önbellek
  davranışı farklı olabilir.
- Bunların hiçbiri yan kanal veya sabit zamanlılık kanıtı değil.

## 4. Sonraki ölçüm için kabul ölçütleri

1. En az 3 tekrar; medyan, min/max; CPU, derleyici ve komutlar kayıtlı.
   (Yukarıdaki 64/128 MiB ve 1 GiB koşuları için yapıldı; 10 GiB için yapılmadı.)
2. Aynı makinede tüm araçlarla 1 GiB ve 10 GiB ölçümü; sürüm ve parametreler
kayıtlı. (1 GiB: Sable/age/fcrypt/pqcrypt, 3 koşu; 10 GiB: bu dördü, tek koşu;
   pqfe 1.7.1 parola konteyneri ayrıca eklendi.)
3. Uçtan uca CLI: keygen, encrypt, decrypt, verify; tepe çalışma kümesi ve süre.
   (1 ve 10 GiB'ta işletim sistemi bildirimli tepe çalışma kümesi; 32 MiB Win32 Job
   Object ve 96 MiB Linux RLIMIT_AS sınırlı koşular.)
4. Kayıtlı düşük bellek senaryosu ve soğuk önbellek koşusu; hata yok. (Yapıldı:
   Windows düşük bellek; Linux sıcak ve en iyi çaba soğuk önbellek; Windows soğuk
   önbellek yapılmadı.)
5. Sonuçlar sürüm başına `docs/BENCHMARK` altında arşivlenir; CI'ya regresyon
   eşiği eklenir.

Kaynaklar: [`examples/transform_bench.rs`](../examples/transform_bench.rs),
[ROADMAP_NEXT](ROADMAP_NEXT.md),
[age 1.4.0](https://github.com/FiloSottile/age/releases/tag/v1.4.0),
[fcrypt 0.3.8](https://github.com/ThoisoiThree/fcrypt/releases/tag/v0.3.8),
[pqcrypt 0.2.0](https://github.com/ewright3/pqcrypt/releases/tag/v0.2.0),
[pqfe 1.7.1](https://www.nuget.org/packages/PostQuantum.FileEncryption.Tool),
[v1.5 sürüm notları](../release-notes/RELEASE_NOTES_v1.5.md),
[v1.6 sürüm notları](../release-notes/RELEASE_NOTES_v1.6.md),
[v1.7 sürüm notları](../release-notes/RELEASE_NOTES_v1.7.md).
