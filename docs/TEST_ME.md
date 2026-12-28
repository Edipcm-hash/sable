# Test Me — Sable'ı Test Etme ve Değerlendirme Yol Haritası

> **Türkçe** | [English](TEST_ME.en.md)

Bu sayfa Sable'ı kendi ortamında denemek, kırmaya çalışmak veya bağımsız olarak
değerlendirmek isteyenler içindir. Bir güvenlik denetimi raporu değildir; bir **davet
ve yol haritasıdır**. Sable v2.3.0 Beta / Experimental, bağımsız bir dış denetimden
geçmemiştir.

> **Güvenlik notu:** Yalnızca sentetik/yedeklenmiş verilerle ve izole bir ortamda test
> edin. Gerçek sırlarınızı, üretim anahtarlarınızı veya vazgeçemeyeceğiniz dosyaları
> kullanmayın. Bir açık bulursanız herkese açık ayrıntı paylaşmadan önce
> [SECURITY.md](../SECURITY.md) sürecini izleyin.

## 0. Hızlı başlangıç: Test Me v11 smoke

Depo kökünden:

```powershell
cargo build --release --locked --offline
python scripts/test_me.py --binary target/release/sable.exe
```

Unix'te binary yolu `target/release/sable` olur; Windows dışında `.exe` yazmayın.
`scripts/test_me.py` yalnızca Python standart kütüphanesini kullanır ve geçici bir
klasörde sentetik kimlikler/dosyalar üretir. `--keep` klasörü inceleme için bırakır;
`--work-dir <dizin>` başka bir geçici dizin seçer; `--timeout` her komutun süre
sınırıdır.

Betik şu anda **86 kontrol** yapar: iki kimlik üretimi, yardım/sürüm, 64 KiB parça sınırını
aşan 70.000 baytlık imzalı v2 şifreleme/çözme, `verify --json` ve `inspect --json`
alanları, yanlış alıcı/parola/sabitlenmiş gönderen reddi, imza veya gövde bozulması,
imzasız v1 doğrulama reddi/çözme roundtrip'i, mevcut çıktıyı koruma ve `identity --json`
alanları. v3; yardım/sürüm durumunu, pinsiz verify'ı, v1 inspect'i, eksik girdi hata
biçimini ve `--force` altında dizin çıktısının reddini eklemişti. v4; `doctor` (JSON, insan
çıktısı, parola dosyası, sürüm/durum), tam `quickstart` turu ve yardımda komut görünürlüğünü
eklemişti. v5; yerel güven deposunu (`trust add/list/check/remove`), `--trusted` ile
bilinmeyen imzalayan reddini ve trusted verify/decrypt roundtrip'ini ekler. v6–v10
beklenen sürümü 1.9.0'a kadar güncellemişti; v11 2.0.0'a güncelledi, sonraki sürümler
ise güncel 2.3.0'a taşır. Kontrol sayısı değişmez. Daha yeni `passwd`, `rekey`, age,
OpenPGP (`openpgp-sign` ve `openpgp-encrypt --sign-key` dahil) ve TPM yolları Rust/CLI testleri ile `check_age_testkit.py`,
`check_openpgp_interop.py` ve `check_tpm.py` betikleriyle kapsanır; bu 86 kontrollük
smoke kapsamında değildir. İnsan okunur CLI çıktısı ve `--help` yalnız Türkçedir;
komut adları, bayraklar ve JSON anahtarları kararlı tanımlayıcılardır. v2'nin JSON tam alan kümeleri, tipleri, hex uzunlukları ve hata çıktısı kontrolleri
korunur. Bu **dar bir duman testidir**; tüm API'leri, fuzz'i, yan kanalı veya tedarik
zincirini kapsamaz.

Negatif vakalarda çıkış kodu, stdout'un boş olması ve stderr'in boş olmaması kontrol
edilir; stderr metninin içeriği veya JSON hata şemaları gibi ek ayrıntılar betiğin
kapsamı dışındadır.

## 1. Yol haritası: seviyeden seviyeye değerlendirme

| Seviye | Süre (yaklaşık) | Ne yapar | Çıktı |
|---|---:|---|---|
| **L0 — Smoke** | 10 dk | Release binary'yi derle; `scripts/test_me.py` çalıştır; sürüm/commit ve binary SHA-256 kaydet | PASS/FAIL, ortam bilgisi |
| **L1 — İşlevsel** | 30–60 dk | Kendi sentetik dosyalarınla çoklu alıcı, imzalı/imzasız, büyük dosya, JSON ve hata çıkış kodları | Adım adım komut günlüğü |
| **L2 — Dayanıklılık** | 1–2 saat | Başlık/gövde/imza mutasyonları, kesme, fazladan bayt, geçersiz uzunluk/bayrak, yanlış parola; kaynak tüketimi | Bulgular + yeniden üretim |
| **L3 — Kriptografi/biçim incelemesi** | Günler | `FORMAT`, `ARCHITECTURE`, `THREAT_MODEL`; HKDF bağlamı, KEM birleştiricisi, AAD, parça alanları, imza transcript'i | Teknik not/issue |
| **L4 — Yan kanal** | Günler | `examples/timing_probe.rs`, DudeCT probları, ortam ve örnek sayısı; sonuçların belirsizliği | Ölçüm raporu (kanıt değil) |
| **L5 — Bellek/dosya sistemi** | Günler | `LockedBuffer`/`LockedKey` kapsamı, `zeroize`, geçici çıktı davranışı, `--force`, izinler; sınırları belgele | Gözlem + sınır notu |
| **L6 — Tedarik zinciri** | 1–2 gün | SBOM şeması/üretimi, `cargo deny`, lockfile, iki derleme, `check_reproducible.py`, bağımlılık incelemesi | Uyum/tekrarlanabilirlik notu |
| **L7 — Bağımsız değerlendirme** | Haftalar | Daha uzun fuzz kampanyası, farklı derleyici/platform, uzman kripto incelemesi, bulgu yönetimi | Bağımsız rapor |

### L1 — işlevsel kontrol listesi

- `keygen`, `encrypt`, `decrypt`, `verify`, `inspect`, `identity` komutlarını
[README](../README.tr.md) ve `sable --help` üzerinden dene.
- İki alıcıya şifrele; yalnızca bir alıcının anahtarıyla çöz; diğerini yanlış alıcı
  olarak reddet.
- İmzalı v2 ve imzasız v1 konteynerlerde `inspect --json`, `verify --json` ve hata
  çıkış kodlarını karşılaştır. `inspect` imza doğrulamaz; `signature_verified`
  `null`'dır (kontrol edilmedi); doğrulanmış sonuç için `verify --json` /
  `decrypt --json` kullanın.
- 64 KiB parça sınırının hemen altı/üstü ve en az bir büyük dosyayla (ör. 1 GiB)
  bellek ve süre davranışını gözle; çıktıyı byte-byte karşılaştır.
- Mevcut çıktı üzerine yazma çağrısının `--force` olmadan reddedildiğini doğrula.

### L2 — dayanıklılık için fikirler

- Konteyner başlığı, parça uzunluğu/bayrağı, ciphertext, imza footer'ı ve sona
  eklenen baytlarda tek-bit mutasyonları; her birinde çökme/panik/yanlış başarı olup
  olmadığını kaydet.
- Kesik dosya, dev uzunluk, geçersiz UTF-8/JSON bağlamı, boş dosya, çok alıcılı
  başlık ve sıfır/çok parça sınırlarını dene.
- `tests/robustness.rs`, `tests/known_answer.rs` ve fuzz hedeflerini oku; yeni bir
  vaka bulursan en küçük yeniden üretimi (girdi dosyası + komut) ekle.
- Fuzz hedefleri: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`,
  `valid_mutations`; nasıl
  çalıştırılacağı [fuzz/README.tr.md](../fuzz/README.tr.md) ve
  `.github/workflows/fuzz.yml` içindedir.

### L3–L6 — derinlemesine inceleme

- **Biçim:** [docs/FORMAT.md](FORMAT.md) (64 KiB chunk, AAD alanları, v1/v2
  başlık, imza transcript'i). `src/container.rs` ile karşılaştır.
- **Yapı:** [docs/ARCHITECTURE.md](ARCHITECTURE.md) — hibrit KEM
  birleştiricisi, HKDF-SHA-256, AES-256-GCM ve bellek kapsamı.
- **Tehdit modeli:** [docs/THREAT_MODEL.md](THREAT_MODEL.md) — neyin
  korunmadığını özellikle oku.
- **Yan kanal:** `examples/timing_probe.rs`; DudeCT sonucu küçük t değeri sabit
  zamanlılık kanıtı değildir. CPU, OS, derleyici ve örnek sayısını raporla.
- **Bellek:** `src/mem.rs`; `LockedKey` yalnızca geçici CEK/KEK kapsar. Uzun ömürlü
  anahtarlar, Argon2id belleği, paylaşılan sır/IKM tamponları kilitli değildir.
- **Tedarik zinciri:** `sbom.cdx.json`, `deny.toml`, `Cargo.lock`,
  `scripts/check_reproducible.py`; yeniden üretilebilirlik yalnızca kontrollü aynı
  ortamda gösterilmiştir.

## 2. Nasıl iyi bir değerlendirme raporu yazılır?

1. **Ortam:** İşletim sistemi, CPU, derleyici sürümü, binary SHA-256, depo commit'i ve
   sürüm etiketi.
2. **Kapsam:** Hangi seviyeleri denedin, hangilerini atladın?
3. **Yeniden üretim:** Tam komutlar, sentetik girdi (veya üretici betiği), beklenen
   ve gerçek çıktı, çıkış kodu.
4. **Kanıt:** Hata çıktısı, log veya test adı; gerçek sırları ve kişisel verileri
   maskele.
5. **Önem:** Bloklayıcı / yüksek / orta / düşük / bilgi; gerekçe ve öneri.
6. **Bilinen sınırlar:** "Test edilmedi" ile "başarısız oldu"yu ayır. Bağımsız denetim
   iddiası, fuzz kapsamı veya sabit zamanlılık iddiası ekleme.

Güvenlik açıkları için lütfen [SECURITY.md](../SECURITY.md) sürecini izleyin;
hassas olmayan değerlendirme notlarını GitHub issue/PR olarak paylaşabilirsiniz.

## 3. Bilinen sınırlar (özet)

- **Stable Untested; bağımsız dış denetim yok.** Sable üretimde kullanılmamalıdır.
- Yalnızca kısmi NIST ACVP vektörleri (ML-KEM/ML-DSA) vardır; resmi sertifikasyon
  yoktur. Konteyner KAT'leri deterministik regresyon vektörleridir.
- Kapsamlı fuzzing kampanyası, bağımsız yan kanal ölçümü, imzalı sürüm ve ortamlar
  arası tekrarlanabilirlik garantisi yoktur.
- `verify` yalnızca imza transcript'ini doğrular; AEAD geçerliliği/içerik
  çözülebilirliği/anahtar sahipliği/tazelik sağlamaz.
- PKI, anahtar iptali/rotasyonu, ileriye dönük gizlilik ve metadata gizliliği yoktur.

## 4. Değerlendirme matrisi (doldurulabilir)

| Alan | Durum (PASS/FAIL/KAPSAM DIŞI) | Not |
|---|---|---|
| L0 smoke | | |
| L1 işlevsel | | |
| L2 dayanıklılık | | |
| L3 kriptografi/biçim | | |
| L4 yan kanal | | |
| L5 bellek/dosya sistemi | | |
| L6 tedarik zinciri | | |
| L7 bağımsız inceleme | | |

Teşekkürler: Sable'ı denemek, sınırlarını belgelemek ve bulguları sorumlu biçimde
paylaşmak bu projenin gelişmesinin en değerli parçasıdır. Test sonuçlarınız, bir
sonraki beta sürümünde [ROADMAP](ROADMAP.md) ve sürüm notlarında ele alınabilir.
