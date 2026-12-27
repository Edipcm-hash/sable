# Performans ölçümleri — v1.5–v1.6

> **Türkçe** | [English](BENCHMARK.en.md)

**Tarih:** 27 Aralık 2026 · **Sürüm:** v1.5 temeli, v1.6 güncellemesi

Aşağıdaki ölçümler Sable 1.6.0 ile alındı. v1.7 tel biçimi veya yük kodunu değiştirmez;
ikilisi 1.7.0 bildirir ancak yeni bir yük benchmark koşusu değildir.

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

Sable çözme tepesi Argon2id kimlik maliyetiyle uyumludur. Zorlanmış bellek limiti,
düşük bellek koşusu veya 10 GiB soğuk önbellek koşusu yapılmadı; bunlar fiziksel
bellek veya RSS garantisi değildir.

## 3. Henüz ölçülmeyenler

- jfcrypt ve pqfe zamanlanmadı. jfcrypt'in mevcut kaynağı Unix fd API'leri kullanıyor
  ve bu ortamda Windows için derlenmedi; pqfe değerlendirilmedi.
- Düşük bellek davranışı, CPU profili, çekişme, ısınma ve soğuk önbellek davranışı
  ölçülmedi. 10 GiB sonucu tek koşu.
- İmza, KEM ve Argon2id maliyetleri ayrıştırılmadı. Sable'ın `--sign` yolu,
  Ed25519/ML-DSA-65 doğrulama ve Windows DACL kontrolleri burada zamanlanmadı.
- 10 GiB testi seyrek sıfır dosya kullandı; rastgele veri ve soğuk önbellek
  davranışı farklı olabilir.
- Bunların hiçbiri yan kanal veya sabit zamanlılık kanıtı değil.

## 4. Sonraki ölçüm için kabul ölçütleri

1. En az 3 tekrar; medyan, min/max; CPU, derleyici ve komutlar kayıtlı.
   (Yukarıdaki 64/128 MiB ve 1 GiB koşuları için yapıldı; 10 GiB için yapılmadı.)
2. Aynı makinede tüm araçlarla 1 GiB ve 10 GiB ölçümü; sürüm ve parametreler
kayıtlı. (1 GiB: dört araç, 3 koşu; 10 GiB: dört araç, tek koşu.)
3. Uçtan uca CLI: keygen, encrypt, decrypt, verify; tepe çalışma kümesi ve süre.
   (1 ve 10 GiB'ta işletim sistemi bildirimli tepe çalışma kümesi ölçüldü; zorlanmış
   bellek limiti yok.)
4. Kayıtlı düşük bellek senaryosu ve soğuk önbellek koşusu; hata yok.
5. Sonuçlar sürüm başına `docs/BENCHMARK` altında arşivlenir; CI'ya regresyon
   eşiği eklenir.

Kaynaklar: [`examples/transform_bench.rs`](../examples/transform_bench.rs),
[ROADMAP_NEXT](ROADMAP_NEXT.md),
[age 1.4.0](https://github.com/FiloSottile/age/releases/tag/v1.4.0),
[fcrypt 0.3.8](https://github.com/ThoisoiThree/fcrypt/releases/tag/v0.3.8),
[pqcrypt 0.2.0](https://github.com/ewright3/pqcrypt/releases/tag/v0.2.0),
[v1.5 sürüm notları](../release-notes/RELEASE_NOTES_v1.5.md),
[v1.6 sürüm notları](../release-notes/RELEASE_NOTES_v1.6.md),
[v1.7 sürüm notları](../release-notes/RELEASE_NOTES_v1.7.md).
