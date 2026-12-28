# TPM 2.0 ile mühürlü parola — isteğe bağlı donanıma bağlı koruma

> **Türkçe** | [English](TPM.en.md)

**Durum:** v2.2.0 sonrası güncel geliştirme derlemesi (Windows ve Linux; yayınlanan
v2.2.0 varlıklarında yok). Beta / Experimental. Bağımsız denetim yok. TPM 2.0
mühürleme için üçüncü taraf `hardwareseal` 0.1.1 crate'i (Apache-2.0) kullanılır.

`sable tpm-seal`, bir Sable kimliğinin **parolasını** yerel TPM 2.0 ile mühürler ve
küçük bir metin dosyası yazar. Bu dosya Sable'ın `--passphrase-file` kabul ettiği her
yerde (şifre çözme, imzalama, rekey, `passwd`, age/OpenPGP çözme) kullanılabilir ve
kullanım sırasında TPM'den açılır. `.sdrk` biçimi ve Sable kriptografisi değişmez. Bu,
makineye bağlı bir sır deposudur; **donanım destekli Sable anahtarları değildir**:
parola açıldıktan sonra X25519, ML-KEM-768, Ed25519 ve ML-DSA-65 işlemleri hâlâ
yazılımda yapılır.

```sh
# Kimlik parolasını mühürle (önce alice.sdrk dosyasını açtığı doğrulanır)
sable tpm-seal --key alice.sdrk --passphrase-file parola.txt -o alice.sdrk.tpm

# Mühürlü dosyayı parola dosyası gibi kullan
sable decrypt rapor.sdr --key alice.sdrk --passphrase-file alice.sdrk.tpm -o rapor.txt
sable sign rapor.txt --key alice.sdrk --passphrase-file alice.sdrk.tpm -o rapor.sdr

# sable passwd sonrası eski TPM dosyası geçersizdir; yeni parolayı yeniden mühürleyin
sable passwd --key alice.sdrk --old-passphrase-file alice.sdrk.tpm \
  --new-passphrase-file yeni.txt
sable tpm-seal --key alice.sdrk --passphrase-file yeni.txt -o alice.sdrk.tpm --force
```

`tpm-seal`, `--passphrase-file` verilmezse mevcut parolayı etkileşimli sorar. `-o`
verilmezse çıktı `<anahtar>.tpm` olur; var olan çıktı `--force` ister. Unix'te dosya
`0600` yazılır; Windows'ta geçici dosya mümkün olduğunca ACL ile sıkılaştırılır ve
`--passphrase-file` sıradan parola dosyalarındaki özel izin/DACL kurallarını uygular.
Mühürlü dosya, kimliğin alıcı kimliğinden türetilen bir etiket
(`sable-passphrase-<alici-kimligi>`), biçim sürümü, donanım politikası ve Base64 TPM
zarfı taşır. Bilinmeyen alanlar, yanlış sürüm/politika, kanonik olmayan Base64,
yinelenen alanlar ve bozuk zarflar reddedilir; parola donanım sınırı nedeniyle en
fazla **64 bayt** olabilir ve daha uzun parolalar kısaltılmak yerine reddedilir.

## Gerçek donanımda doğrulandı (yerel, CI değil)

TPM 2.0 mevcut ve hazır bir Windows makinesinde [`scripts/check_tpm.py`](../scripts/check_tpm.py)
**12/12** kontrolü geçti:

- `tpm-seal` mühürlü dosyayı yazar; `decrypt`, gerçek bir Sable konteynerini düz parola
  yerine TPM mühürlü parolayla açar;
- düz parola hâlâ çalışır (sağlama) ve **kurcalanmış** TPM dosyası çıktısız reddedilir;
- Alice'in TPM dosyası Bob'un konteynerini açmaz;
- `sable passwd`, TPM mühürlü dosyayı eski parola olarak kabul eder; ardından eski TPM
  dosyası reddedilir ve yeniden mühürlenen dosya konteyneri yeniden açar.

`src/tpm.rs` içindeki birim testleri donanım gerektirmeden etiket/marker doğrulamasını
ve mühürlü parola dosyasının sıkı ayrıştırmasını kapsar. Donanım script'i kullanılabilir
TPM yoksa `SKIP` yazıp 0 ile çıkar (`--require-tpm` bunu hataya dönüştürür). GitHub'ın
barındırdığı CI runner'larında genellikle TPM yoktur; bu nedenle donanım yolu bloklayan
CI matrisinde değil, yerelde doğrulanır.

```sh
python scripts/check_tpm.py --sable target/debug/sable.exe
```

## Güvenlik modeli ve sınırlar

- **Donanımın varlığı yeterlidir.** Mühürlü dosya `AccessPolicy::None` kullanır: aynı
  TPM 2.0 ve etiketi kullanabilen her süreç parolayı açabilir. PIN, Windows
  Hello/biyometrik istem, kullanıcı varlığı denetimi veya PCR politikası **yoktur**.
  Kötü amaçlı yazılıma, root/admin'e, tuş kaydediciye veya aynı kullanıcı olarak çalışan
  koda karşı koruma sağlamaz.
- **Makineye bağlıdır, taşınabilir değildir.** Dosyayı başka makineye taşımak veya
  TPM'i temizlemek/değiştirmek açılamaz hâle getirir. TPM dosyası **yedek değildir** ve
  unutulan parolayı kurtarmaz; asıl parolayı ayrı güvenilir bir yerde saklayın. TPM veya
  dosya kaybolursa `.sdrk` yine parolasına ihtiyaç duyar.
- **Parola kullanım sırasında bellekte olur.** Sable'ın sayfa kilitleme/zeroize
  davranışı en iyi çabadır; OS swap, hibernation, çökme dökümleri ve hata ayıklama
  Sable'ın kontrolünde değildir.
- **Donanım destekli Sable anahtarları, KMS, HSM, ssh-agent, FIDO2 veya akıllı kart
  yoktur.** TPM, X25519/ML-KEM/ML-DSA veya Ed25519 işlemlerini yapmaz ve uzaktan
  attestation yoktur. Bunlar ayrı, uygulanmamış başlıklardır.
- **Üçüncü taraf kod.** `hardwareseal` 0.1.1 denetlenmemiştir ve Sable'ın güncel
  yığınının yanında eski bir RustCrypto nesli getirir; `deny.toml` yinelenen sürüm
  istisnalarını kaydeder. Sable TPM yolunu yalnız Windows ve Linux'ta derler; diğer
  platformlar TPM 2.0 desteklenmiyor hatası verir. Linux `/dev/tpmrm0` kullanır ve bu
  ortamda test edilmedi.
- KMS/HSM, `v3` üst veri gizliliği, bağımsız denetim veya üretim iddiası yoktur.
  Beta / Experimental. Bkz. [KEY_MANAGEMENT](KEY_MANAGEMENT.md),
  [THREAT_MODEL](THREAT_MODEL.md) ve [STATUS](STATUS.md).
