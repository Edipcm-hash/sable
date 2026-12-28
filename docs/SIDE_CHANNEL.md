# Yan kanal probları ve bellek kapsamı — v2.0 Beta / Experimental (Terra — Distribution & ASCII Armor Release)

> **Türkçe** | [English](SIDE_CHANNEL.en.md)

**Kapsam notu:** bu not v2.0 ölçümlerini kaydeder. v2.1–v2.3 özellikleri (SSH
alıcıları, paralel akış, age/OpenPGP köprüleri, TPM mühürlü parola) için yeni yan kanal
ölçümü yapılmadı.

Bu not, `examples/timing_probe.rs` içindeki **keşifsel DudeCT problarını** ve Sable
v2.0'nın bellek hijyeni kapsamını açıklar. Bir güvenlik denetimi, sabit zamanlılık
kanıtı, tam yan kanal değerlendirmesi veya maskeleme iddiası değildir.

## 1. Problar

| Prob | Sınıf Left | Sınıf Right | Girdi havuzu |
|---|---|---|---:|
| `x25519_scalar_bit3` | bit 3 kapalı rastgele skaler | bit 3 açık rastgele skaler | 50.000 |
| `mlkem_decapsulation_valid_vs_invalid` | geçerli ML-KEM-768 ciphertext | ilk biti değiştirilmiş ciphertext | 20.000 |
| `aes256gcm_tag_valid_vs_invalid` | geçerli AES-256-GCM etiketi | ilk biti değiştirilmiş etiket | 20.000 |
| `ed25519_verify_valid_vs_invalid` | geçerli Ed25519 imzası | ilk biti değiştirilmiş imza | 20.000 |
| `aes256gcm_key_bit` (v1.1) | ilk biti kapalı sabit AES-256 anahtarı | aynı anahtar, ilk bit açık | 20.000 |
| `hkdf_sha256_ikm_bit` (v1.1) | ilk biti kapalı sabit HKDF IKM | aynı IKM, ilk bit açık | 20.000 |

Toplamda altı prob vardır. **v1.2 notu:** parola teyit karşılaştırması (`keygen`/
decrypt) ve `decrypt --from` parmak izi karşılaştırması artık sabit zamanlıdır
(`subtle`); ML-DSA-65 imzalama artık hedged (rastgeleleştirilmiş) — FIPS 204
varsayılanı. Bu, zamanlama farkı vektörlerini azaltır; tam bir yan kanal
değerlendirmesi değildir.

Çalıştırma:

```powershell
cargo run --release --offline --example timing_probe -- --filter x25519
cargo run --release --offline --example timing_probe -- --filter mlkem
cargo run --release --offline --example timing_probe -- --filter aes256gcm
cargo run --release --offline --example timing_probe -- --filter ed25519
cargo run --release --offline --example timing_probe -- --filter aes256gcm_key
cargo run --release --offline --example timing_probe -- --filter hkdf
```

## 2. Yerel gözlemler (kanıt değil)

Aynı Windows x64 GNU makinesi, release profili. İlk dört prob önceki sürümlerde
gözlendi; yeni iki v1.1 probu üçer kez çalıştırıldı (`n` etkin örnek, `t` max t, `tau`
etki büyüklüğü):

| Prob | max t (3 çalıştırma) | tau (yaklaşık) | n |
|---|---|---|---:|
| AES-256-GCM etiketi (vB-0.7) | +1,48 · +11,77 · +12,83 | 0,010 · 0,083 · 0,091 | ~0,020M |
| Ed25519 doğrulama (vB-0.7) | +72,45 · −74,90 · −62,18 | ≈0,68–0,90 | ~0,007–0,008M |
| AES-256-GCM anahtar biti (v1.1) | −0,78 · +0,28 · −0,29 | ≈0,002–0,006 | ~0,020M |
| HKDF-SHA-256 IKM biti (v1.1) | +1,18 · +0,07 · +1,45 | ≈0,0005–0,010 | ~0,020M |

Yorum:

- **Ed25519** ve **AES-GCM etiketi** probları açık imza/etiket geçerliliğini
  karşılaştırır, gizli anahtar farkı değildir; büyük veya çalıştırmalar arasında değişen
  t değerleri tek başına gizli sızıntısı değildir. Doğrulama gecikmesi tehdit modelinde
  olsa yine incelenmelidir.
- Yeni **AES anahtar biti** ve **HKDF IKM biti** probları gizli bağımlı anahtarları
  diğer tüm girdiler sabitken karşılaştırır. Bu üç yerel çalıştırmada |t| 1,5 altında
  kaldı; bu **sabit zamanlılık kanıtı değildir**. DudeCT makineye, zamanlayıcıya, CPU
  frekansına ve örnek sayısına bağlıdır.
- Hiçbir probun istatistiksel güç garantisi yoktur; küçük t güvenlik kanıtı, büyük t
  güvenlik açığı kanıtı değildir.

## 3. v1.3 bellek kapsamı

- **Kilitli, en iyi çaba:** geçici parça düz metni ve kimlik sırrı serileştirmesi
  `LockedBuffer`; CEK/KEK, `shared_x`, `shared_ml` ve HKDF IKM tamponu `LockedKey`
  kullanır. Kilitleme en iyi çabadır (`VirtualLock`/`mlock`); OS reddederse sıfırlama
  yine uygulanır.
- **Açıkça sıfırlanan:** Argon2id çalışma blokları çağıranın `Vec<Block>`'u olup başarı/
  hata yolunda temizlenir. AES tur anahtarları, SHA-256/SHA-512 çekirdekleri, HMAC/HKDF
  durumu ve GHASH/Polyval durumu crate'lerin `zeroize` özelliklerine bağlıdır. x86/x86_64
  GHASH/Polyval arka uçları drop'ta sıfırlar; upstream aarch64 PMULL arka ucu bunu henüz
  uygulamaz, bu nedenle taşınabilir aarch64 garantisi verilmez.
- **Kilitli/sıfırlanmış değil:** uzun ömürlü `Identity`/imza anahtarları, Argon2id
  blokları, OS kopyaları (swap, hibernation, dump, sayfa kopyaları), allocator/derleyici
  kopyaları ve Sable dışında yapılan kopyalar. "Bağımlılık kopyaları" güvenli Rust
  kütüphanesiyle mutlak garanti edilemez.
- **v1.2:** decrypt CLI'ı düz metni ara `BufWriter` kopyası olmadan doğrudan geçici
  çıktı dosyasına yazar.
- **Maskeleme:** v1.3, AES-GCM, GHASH, HKDF/HMAC, X25519, ML-KEM veya ML-DSA için yan
  kanal maskesi **uygulamaz**. Maskeleme veya DPA dayanıklılığı iddiası yoktur.

## 4. Sınırlar ve sonraki adımlar

- Sonuçlar tek makine, tek derleyici, release profili ve kısa prob süreleriyle sınırlıdır;
  gürültü ve CPU frekansı çalıştırmalar arası farkı etkiler.
- Problar artık göstergesel bir `timing-probes` CI işinde de koşuyor (altı dudect
  probu, ubuntu, her biri 300 sn, continue-on-error). Bu iş gürültülü paylaşımlı bir
  ortamda çalışır; sayıları yalnızca göstergeseldir ve sabit zamanlılık kanıtı
  değildir. Yerelde problar `examples/` altında isteğe bağlı kalır. Test Me L4 seviyesi
  nasıl raporlanacağını anlatır.
- Daha güçlü bir değerlendirme sabit donanımda daha uzun/çoklu ölçüm, t dağılımı, sabit
  zamanlı kod incelemesi, maskeleme gereksinimi analizi, maskeli uygulamalar ve bağımsız
  uzman değerlendirmesi gerektirir. v1.2'de bunlar yoktur.
