# Neden Sable?

> **Türkçe** | [English](WHY_SABLE.en.md)

Sable, bir dosyanın gizli kalması **ve** alıcının onu kimin ürettiğini bilmesi
gerektiği an içindir; alıcıdan ikinci bir araç kurmasını veya ayrı bir imza dosyası
yapıştırmasını istemez. `sable encrypt rapor.pdf --to bob.sdrpub --sign alice.sdrk`
tek bir doğrulanmış konteyner üretir: Bob için hibrit kuantum sonrası şifreleme ve
Alice'ten hibrit gönderen imzası.

## age/rage ile minisign arasındaki boşluk

- **age / rage** hibrit X25519 + ML-KEM-768 alıcı şifrelemesi yapar; gönderen
  doğrulaması ayrı bir imza aracına bırakılır. Ayrı `.sig` kaybolabilir, yanlış
  dosyayla eşleşebilir veya dosyadan bağımsız doğrulanabilir.
- **minisign** dosyayı imzalar ama şifrelemez; imzası hibrit kuantum sonrası bir
  alıcı zarfına bağlı değildir.
- **Sable** ikisini bağlar: Ed25519 + ML-DSA-65 footer'ı konteynerin içindedir ve
  başlığı, şifreli çerçeveleri ve son bayrağını kapsar. `decrypt --from alice.sigpub`
  düz metni yazmadan önce imzalayanı doğrular; `verify` parola veya gizli anahtar
  olmadan kontrol eder.

## Somut senaryo: imzalı sürüm yedeği

Bir sürüm işi, daha sonra doğrulanıp geri yüklenecek şifreli bir artefakt yayınlamak
ister; derleme makinesine çözme anahtarı verilmez:

```sh
# derleme makinesi: olay müdahale alıcısı için şifrele, sürüm kimliğiyle imzala
sable encrypt build-artifact.tar --to oncall.sdrpub --sign release.sdrk --armor -o build-artifact.tar.sdr.asc

# nöbetçi dizüstü: imzalayanı doğrula, sonra nöbetçi anahtarıyla çöz
sable verify build-artifact.tar.sdr.asc --from release.sigpub
sable decrypt build-artifact.tar.sdr.asc --key oncall.sdrk --from release.sigpub -o build-artifact.tar
```

Armor bloğu bilet, e-posta veya sürüm notuyla taşınabilir. İmza sürüm kimliğini
kanıtlar; hibrit alıcı katmanı içeriği şimdi topla/sonra çöz saldırısına karşı korur.
Bu bir iş akışı örneğidir; Sable'ın üretim için sertleştirildiği veya denetlendiği
iddiası değildir.

## Sable bilinçli olarak nerede farklı?

- **Kendi şifresi yok.** Yalnız standart primitifler: X25519, ML-KEM-768 (FIPS 203),
  HKDF-SHA-256, AES-256-GCM, Argon2id, Ed25519 ve ML-DSA-65 (FIPS 204).
- **Tek dosya, tek komut.** `encrypt --sign` ana yoldur; doğrulama sonradan eklenmez.
- **Metin dostu.** `--armor` aynı doğrulanmış konteyneri yapıştırılabilir yapar.
- **Dürüst durum.** Beta / Experimental; denetim iddiası yok. Eski Format-Frozen
  etiketi, konteyner dış geri bildirimle gelişebilsin diye kaldırıldı.

## Ne değildir?

- OpenPGP/RFC 9980 yerine geçmez. Sable'ın kendi konteyneri age ile tel uyumlu
  değildir; ayrı bir klasik age v1 köprüsü (X25519, scrypt, ssh-ed25519) vardır —
  bkz. [AGE_INTEROP](AGE_INTEROP.md).
- Anahtar yönetim servisi, HSM/KMS istemcisi, üst veri koruyan mesajlaşma aracı veya
  güvenli silme aracı değildir.
- Bağımsız denetimin yerine geçmez. Bkz. [STATUS](STATUS.md),
  [THREAT_MODEL](THREAT_MODEL.md) ve [SSH_KEYS](SSH_KEYS.md).
