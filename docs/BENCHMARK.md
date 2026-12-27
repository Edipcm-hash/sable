# Performans ölçümü — v1.5

> **Türkçe** | [English](BENCHMARK.en.md)

**Tarih:** 27 Aralık 2026 · **Sürüm:** v1.5 (Cyborg)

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

## Sıradaki ölçüm için kabul ölçütleri

1. En az 3 tekrar; medyan, min/max; CPU, derleyici ve komutlar belgeli.
2. Aynı makinede 64 MiB ve 1 GiB için rakip araçlarla ölçüm; sürüm ve parametreler
   belgeli.
3. Uçtan uca CLI: keygen, encrypt, decrypt, verify; tepe RSS ve süre.
4. 10 GiB akış ve düşük bellek senaryosu; hata yok.
5. Sonuçlar `docs/BENCHMARK` altında arşivlenir; regresyon eşiği CI'ya eklenir.

Kaynak: [`examples/transform_bench.rs`](../examples/transform_bench.rs),
[ROADMAP_NEXT](ROADMAP_NEXT.md), [v1.5 sürüm notları](../release-notes/RELEASE_NOTES_v1.5.md).
