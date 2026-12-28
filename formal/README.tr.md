# SMT / biçimsel çerçeveleme kontrolleri

> [English](README.md) | **Türkçe**

**Durum:** v2.3.0 için geçerlidir; yedi kontrol v1.1'de eklenmiştir ve değişmemiştir.

Kontrol betiği, `src/container.rs` içinde kullanılan parça çerçeveleme aritmetiği ve alan ayrımı
için model düzeyinde SMT kanıtları sağlar. Betik `scripts/check_formal.py`,
Z3 (`z3-solver==5.5.0.0`, isteğe bağlı Python paketi) kullanır; CI bunu `formal` işinde
çalıştırır.

Çalıştırma:

```powershell
python -m pip install --disable-pip-version-check z3-solver==5.5.0.0
python scripts/check_formal.py
```

Her özellik olumsuzlanır ve Z3'ün `unsat` (karşı örnek yok) döndürmesi gerekir:

1. Büyük-endian 32 bit sayaç kodlaması tüm `u32` değerlerinde tektir.
2. `nonce_prefix || BE32(counter)` sayaçta tüm `u32` değerleri için tektir.
3. `counter == u32::MAX` korumasından sonra son olmayan artış sarmalanamaz (`ULT`).
4. Her `0 <= chunk_length <= 65536` için `chunk_length + TAG_LEN` `u32`'ye sığar.
5. v1 ve v2 parça-AAD alanları farklıdır.
6. `domain_v{1,2} || BE32(counter) || final_byte`, `(version, counter, final)` üçlüsünde
   tektir.
7. v1 ve v2 HKDF info etiketleri farklıdır.

## Kapsam ve varsayımlar

- Bunlar aritmetik, bayt düzeni ve sabit alan adlarıyla ilgili **model düzeyinde**
  kanıtlardır; Rust uygulamasını, derleyici dönüşümünü, kriptografik primitifleri,
  KEM/KDF/AEAD güvenliğini veya imza kırılamazlığını kanıtlamaz.
- Modeller `src/container.rs` içindeki sabitlerin ve birleştirme sırasının betikle
  eşleştiğini varsayar; deterministik KAT ve roundtrip testleri bu bağı regresyonla korur.
- Kanıtlar yan kanal sızıntısını, bellek sıfırlamayı, bağımlılıkların iç hatalarını veya
  dosya sistemi/OS davranışını kapsamaz.
- Hiçbir SMT kanıtı "her yerde hata yok" demez; bu sınırlı, incelenebilir bir kanıt
  yükümlülüğü kümesidir, bağımsız denetim değildir.

`formal` CI işi sabitlenmiş Z3 paketini kurar ve aynı betiği çalıştırır. Z3 yerel olarak
kurulu değilse betik açık bir hata yazdırır ve 2 ile çıkar.
