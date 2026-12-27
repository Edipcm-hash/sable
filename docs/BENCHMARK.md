# Performans ölçümü — v1.5–v1.6

> **Türkçe** | [English](BENCHMARK.en.md)

**Tarih:** 27 Aralık 2026 · **Sürüm:** v1.5 temeli, v1.6 güncellemesi

Bu, tek bir geliştirme makinesinde bir kez alınmış bir ölçüm. Garanti değil ve rakip
karşılaştırması değil.

## Ne ölçüldü?

`examples/transform_bench.rs` bellek içi bir dönüşüm probu. Dosya G/Ç, KEM, imza ve
CLI yükü yok.

```powershell
cargo run --release --offline --example transform_bench
```

Bu makinedeki çıktı:

| Girdi | Şifreleme | Çözme | Şifreli metin |
|---:|---:|---:|---:|
| 4 MiB | 876,9 MiB/s | 873,2 MiB/s | 4.196.883 B |
| 32 MiB | 895,0 MiB/s | 886,4 MiB/s | 33.566.419 B |

Platform: Windows x86_64 GNU, Rust release profili. Tek koşu. CPU frekansı, arka plan
yükü ve derleme ortamı sonucu etkiler.

## Neyi kapsamıyor?

- Argon2id kimlik açma, X25519 + ML-KEM-768 KEM, Ed25519 + ML-DSA-65 imza/doğrulama,
  dosya G/Ç ve Windows DACL kontrolleri yok.
- age 1.4, jfcrypt, fcrypt, pqfe veya pqcrypt bu ölçümde çalıştırılmadı. "age'den
  hızlı" gibi bir iddia için aynı makinede, aynı girdiyle, sürüm ve komutları belgeli
  bir karşılaştırma gerekir.
- Tek koşu. Medyan/dağılım, 1 GiB ve 10 GiB, düşük bellek senaryoları ölçülmedi.
- Yan kanal veya sabit zamanlılık kanıtı değil.

ROADMAP'taki "1 GiB'de age 1.4 hızının en az %80'i" hedefi bu ölçümle doğrulanmadı.
Buradaki sonuç yalnızca v1.5'teki temel değer.

## age 1.4 ile karşılaştırma (27 Aralık 2026)

İlk karşılaştırmalı ölçüm aynı Windows x86_64 makinesinde yapıldı. Sable 1.6.0
(`01d2f170…`) ve age 1.4.0 ile 64 MiB ve 128 MiB rastgele dosyalar 3 kez şifrelenip
çözüldü; aşağıdakiler medyan süreler. Sable tarafında `keygen` varsayılan Argon2id
ayarlarıyla (19 MiB, t=2) yapıldı; `decrypt` süresine kimlik açma da dahil. age
tarafında varsayılan `age1pq1` alıcısı kullanıldı ve kimlik dosyası parola korumalı
değildi. Her iki araçta da süre dosya okuma/yazma ve süreç başlatma içerir.

| Girdi | Araç | Şifreleme | Çözme |
|---:|---|---:|---:|
| 64 MiB | Sable | 0,124 s — 515,9 MiB/s | 0,137 s — 468,6 MiB/s |
| 64 MiB | age 1.4.0 | 0,058 s — 1.094,9 MiB/s | 0,053 s — 1.205,8 MiB/s |
| 128 MiB | Sable | 0,240 s — 533,3 MiB/s | 0,248 s — 517,1 MiB/s |
| 128 MiB | age 1.4.0 | 0,100 s — 1.277,4 MiB/s | 0,097 s — 1.324,5 MiB/s |

Bu koşuda Sable, age 1.4 hızının şifrelemede yaklaşık **%42–47'si**, çözmede
yaklaşık **%39'u**. Yol haritasındaki %80 hedefi karşılanmadı. Farkın bir kısmı
Sable'ın Argon2id kimlik açma maliyeti ve süreç başlatma; bir kısmı da AES-GCM
yolunun age'in ChaCha20-Poly1305 yolundan yavaş olması olabilir. Hangisinin ne kadar
payı olduğunu ayırmak için imza/KEM/Argon2id bileşenleri ayrı ölçülmeli.

Bu sonuç performans işinin kapandığı anlamına gelmiyor; aksine açık bir performans
borcu olduğunu gösteriyor.

## Sıradaki ölçüm için kabul ölçütleri

1. En az 3 tekrar; medyan, min/max; CPU, derleyici ve komutlar belgeli.
2. Aynı makinede 64 MiB ve 1 GiB için rakip araçlarla ölçüm; sürüm ve parametreler
   belgeli.
3. Uçtan uca CLI: keygen, encrypt, decrypt, verify; tepe RSS ve süre.
4. 10 GiB akış ve düşük bellek senaryosu; hata yok.
5. Sonuçlar `docs/BENCHMARK` altında arşivlenir; regresyon eşiği CI'ya eklenir.

Kaynak: [`examples/transform_bench.rs`](../examples/transform_bench.rs),
[ROADMAP_NEXT](ROADMAP_NEXT.md), [v1.5 sürüm notları](../release-notes/RELEASE_NOTES_v1.5.md),
[v1.6 sürüm notları](../release-notes/RELEASE_NOTES_v1.6.md).
