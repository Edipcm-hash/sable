# Gösterge niteliğinde performans ölçümü — v1.5

> **Türkçe** | [English](BENCHMARK.en.md)

**Tarih:** 27 Aralık 2026 · **Sürüm:** v1.5 (Cyborg) · **Durum:** tek geliştirme
makinesinde, tek çalıştırma; **garanti veya rakip karşılaştırması değildir**.

## 1. Ölçülen şey

`examples/transform_bench.rs` (bellek içi dönüşüm probu; dosya G/Ç, KEM, imza ve
string/CLI yükü **yoktur**):

```powershell
cargo run --release --offline --example transform_bench
```

Bu geliştirme makinesindeki çıktı:

| Girdi | Şifreleme | Çözme | Şifreli metin |
|---:|---:|---:|---:|
| 4 MiB | 876,9 MiB/s | 873,2 MiB/s | 4.196.883 B |
| 32 MiB | 895,0 MiB/s | 886,4 MiB/s | 33.566.419 B |

Donanım/derleyici: Windows x86_64 GNU, Rust release profili; tek koşu. Ölçüm
`transform_bench` çıktısından alınmıştır; CPU frekansı, arka plan yükü ve derleme
ortamı sonucu etkiler.

## 2. Neyi kanıtlamaz

- **Uçtan uca performans** değildir: Argon2id kimlik açma, X25519 + ML-KEM-768 KEM,
  Ed25519 + ML-DSA-65 imza/doğrulama, dosya G/Ç ve Windows DACL kontrolleri dahil değil.
- **Rakip karşılaştırması değildir.** age 1.4, jfcrypt, fcrypt, pqfe veya pqcrypt bu
  ölçümde çalıştırılmadı; "age'den hızlı" gibi bir iddia için aynı makinede aynı
  girdiyle yapılmış, komutları ve sürümleri belgeli bir karşılaştırma gerekir.
- **İstatistiksel sonuç değildir.** Tek koşu; medyan/dağılım, 1 GiB/10 GiB ve düşük
  bellek senaryoları henüz ölçülmedi.
- Yan kanal/sabit zamanlılık kanıtı değildir.

## 3. Yol haritası hedefiyle ilişki

ROADMAP_NEXT hedefi "1 GiB'de age 1.4 hızının en az %80'i"dir. Bu belge o hedefi
**doğrulamaz**; yalnızca v1.5'te ölçülebilir bir temel (baseline) sağlar. Karşılaştırmalı
benchmark, karşı tarafların sürüm/komutlarıyla birlikte ayrı bir ölçüm işidir ve bu
ufukta tamamlanmamıştır.

## 4. Sonraki ölçüm için kabul ölçütleri

1. En az 3 tekrar, medyan ve min/max; CPU/derleyici/komut kaydı.
2. Aynı makinede 64 MiB ve 1 GiB için rakip araçlarla ölçüm (sürüm ve parametre belgeli).
3. Uçtan uca CLI: keygen, encrypt, decrypt, verify; tepe RSS ve süre.
4. 10 GiB akış + düşük bellek senaryosu; sıfır hata.
5. Sonuçlar `docs/BENCHMARK` altında sürüm/sürüm arşivlenir; regresyon eşiği CI'ya eklenir.

## 5. Kaynak

- [`examples/transform_bench.rs`](../examples/transform_bench.rs)
- [ROADMAP_NEXT.md](ROADMAP_NEXT.md) / [English](ROADMAP_NEXT.en.md)
- [v1.5 sürüm notları](../release-notes/RELEASE_NOTES_v1.5.md)
