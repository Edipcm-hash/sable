# Yan kanal probları — vB-0.7 Beta

> **Türkçe** | [English](SIDE_CHANNEL.en.md)

Bu not, Sable'ın kullandığı kriptografik yapı taşları için `examples/timing_probe.rs`
içindeki **keşifsel DudeCT problarını** açıklar. Bir güvenlik denetimi, sabit zamanlılık
kanıtı veya yan kanal değerlendirmesi değildir.

## 1. Problar

| Proba | Sınıf Left | Sınıf Right | Girdi havuzu |
|---|---|---|---:|
| `x25519_scalar_bit3` | bit 3 açık rastgele skaler | bit 3 kapalı rastgele skaler | 50.000 |
| `mlkem_decapsulation_valid_vs_invalid` | geçerli ML-KEM-768 ciphertext | ilk biti değiştirilmiş ciphertext | 20.000 |
| `aes256gcm_tag_valid_vs_invalid` (vB-0.7) | geçerli AES-256-GCM etiketi | ilk biti değiştirilmiş etiket | 20.000 |
| `ed25519_verify_valid_vs_invalid` (vB-0.7) | geçerli Ed25519 imzası | ilk biti değiştirilmiş imza | 20.000 |

Çalıştırma:

```powershell
cargo run --release --offline --example timing_probe -- --filter x25519
cargo run --release --offline --example timing_probe -- --filter mlkem
cargo run --release --offline --example timing_probe -- --filter aes256gcm
cargo run --release --offline --example timing_probe -- --filter ed25519
```

## 2. vB-0.7 yerel gözlemi (kanıt değil)

Aynı Windows x64 GNU makinesinde, release profiliyle, yeni iki prob üç kez çalıştırıldı
(`n` probun örnek sayısı, `t` max t değeri, `tau` etki büyüklüğü):

| Proba | max t (3 çalıştırma) | tau (yaklaşık) | n |
|---|---|---|---:|
| AES-256-GCM etiketi | +1,48 · +11,77 · +12,83 | 0,010 · 0,083 · 0,091 | ~0,020M |
| Ed25519 doğrulama | +72,45 · −74,90 · −62,18 | ≈0,68–0,90 | ~0,007–0,008M |

Bu sayılar yalnızca bu makinenin bu derlemesi içindir. Yorum:

- **Ed25519 probu** geçerli/geçersiz imzayı karşılaştırır; imza ve mesaj **açık
  veridir**, gizli anahtar değildir. Gözlenen fark, doğrulama sonucunun hata yoluna
  girmesinden veya geçersiz imza kod çözümünden kaynaklanabilir; tek başına gizli
  anahtar sızıntısı değildir. Yine de doğrulama gecikmesinin tehdit modeline girmesi
  hâlinde incelenmesi gerekir.
- **AES-GCM probu** da geçerli/geçersiz **açık** etiketi karşılaştırır; sonuç
  çalıştırmalar arasında değişti (ilk çalıştırmada küçük, sonraki ikisinde daha yüksek
  t). Bu, tek bir ölçümün sabit zamanlılık kanıtı olmadığını gösterir; doğrulama
  yolunun ve sonuç dalının incelenmesi gerekir, ancak sır taşıyan bir girdi farkı
  değildir.
- Daha büyük |t| değeri **tek başına** bir güvenlik açığı veya sızıntı kanıtı değildir.
  Küçük t değeri de güvenli olduğunu kanıtlamaz. DudeCT, ölçülen ortamda istatistiksel
  fark arar; güç/EM kanalları, önbellek, spekülatif yürütme ve işletim sistemi
  etkileri bu probun kapsamı dışındadır.
- Bu problar **sabit zamanlılık iddiası için kullanılmamalıdır**. Bağımsız ölçüm,
  farklı donanım/yazılım ve uzman incelemesi yoktur.

## 3. Bellek kapsamı

vB-0.7'de yeni bir bellek iddiası eklenmedi: kısa ömürlü parça düz metni/kimlik
serileştirmesi `LockedBuffer`, geçici CEK/KEK `LockedKey` ile kilitlenir; kilit en iyi
çaba düzeyindedir. Uzun ömürlü `Identity`/imza anahtarları, Argon2id çalışma belleği,
`shared_x`/`shared_ml`/`ikm` ara tamponları ve bağımlılık kopyaları kilitli değildir.
Sabit zamanlılık ve bellek sıfırlama kapsamı ayrı kavramlardır; bu not ikisini de
kanıtlamaz.

## 4. Sınırlar ve sonraki adımlar

- Sonuçlar tek makine, tek derleyici, release profili ve kısa prob süreleriyle sınırlıdır;
  gürültü ve CPU frekansı çalıştırmalar arası farkı etkiler.
- Bu problar CI'da koşmaz; yalnızca `examples/` altında isteğe bağlıdır. Test Me
  seviyesi L4 bunların nasıl raporlanacağını anlatır.
- Daha güçlü bir değerlendirme: sabit donanımda daha uzun/çoklu ölçüm, t değerlerinin
  dağılımı, kodun sabit zamanlılık incelemesi, maskeleme gereksinimi analizi ve
  bağımsız uzman değerlendirmesidir. Bunlar yapılmamıştır.
