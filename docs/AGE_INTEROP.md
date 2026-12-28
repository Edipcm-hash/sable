# Native age v1 birlikte çalışabilirliği — X25519, scrypt, ssh-ed25519 ve ASCII armor

> **Türkçe** | [English](AGE_INTEROP.en.md)

**Durum:** klasik X25519 köprüsü **v2.2.0** (Nightwing) sürümünde yayınlandı. Yerel
**scrypt**, **ssh-ed25519** ve sıkı **ASCII armor** desteği ile sıkılaştırılmış başlık
ayrıştırıcısı v2.2.0 sonrası güncel geliştirme derlemesindedir (yayınlanan v2.2.0
varlıklarında henüz yok). Beta / Experimental. Bağımsız denetim yok.

Sable, sıradan **age v1** dosyalarını üç alıcı türü için okuyup yazabilir: klasik
X25519 (`age1…` / `AGE-SECRET-KEY-1…`), scrypt parolaları ve eski OpenSSH
`ssh-ed25519` alıcısı. Baytlar age'in tel biçimidir, Sable konteyneri değildir. Üçü de
**klasik** alıcı türüdür; hiçbiri kuantum sonrası değildir. Dosyalar ikili veya
ASCII zırhlı (sıkı `AGE ENCRYPTED FILE` PEM) olabilir.

```sh
# 1) X25519
sable age-encrypt rapor.txt -r age1... -o rapor.txt.age
age -d -i age-key.txt -o rapor.txt rapor.txt.age
age -r age1... -o rapor.txt.age rapor.txt
sable age-decrypt rapor.txt.age --age-identity age-key.txt -o rapor.txt

# 2) scrypt parola (alıcı yok; --work-factor isteğe bağlı, varsayılan 18)
sable age-encrypt rapor.txt --passphrase-file parola.txt -o rapor.txt.age
# etkileşimli: sable age-encrypt rapor.txt --passphrase -o rapor.txt.age
age -p -o rapor.txt.age rapor.txt
sable age-decrypt rapor.txt.age --passphrase-file parola.txt -o rapor.txt
# etkileşimli: sable age-decrypt rapor.txt.age --passphrase -o rapor.txt

# 3) OpenSSH ssh-ed25519 (bu köprüde parolasız gizli anahtar)
sable age-encrypt rapor.txt --ssh-key ~/.ssh/id_ed25519.pub -o rapor.txt.age
age -d -i ~/.ssh/id_ed25519 -o rapor.txt rapor.txt.age
age -R ~/.ssh/id_ed25519.pub -o rapor.txt.age rapor.txt
sable age-decrypt rapor.txt.age --age-identity ~/.ssh/id_ed25519 -o rapor.txt

# 4) ASCII zırhlı çıktı; çözme armorlu veya ikili girdiyi otomatik algılar
sable age-encrypt rapor.txt -r age1... --armor -o rapor.txt.age
age -a -r age1... -o rapor.txt.age rapor.txt
sable age-decrypt rapor.txt.age --age-identity age-key.txt -o rapor.txt
```

X25519 ve `ssh-ed25519` alıcıları aynı dosyada karıştırılabilir; `--age-identity`
tekrarlanabilir ve `sable age-decrypt` verilen her kimliği dener. scrypt dosyasında
scrypt stanza'sı tek stanza olmalıdır (age kuralı); bu nedenle diğer alıcılarla
karıştırılamaz. Klasik age anahtarı `age-keygen -pq=false -o age-key.txt` ile üretilir;
alıcısı `age-keygen -y age-key.txt` ile yazdırılır.

## Uygulananlar

- age v1 başlığı (`age-encryption.org/v1`), kanonik padsiz Base64, 64 sütunluk gövde
  satırları, tam VCHAR argümanları ve büyük/küçük harf duyarlı alıcı türleriyle genel
  stanza ayrıştırma. Bilinmeyen stanza türleri (örneğin GREASE veya gelecekteki
  alıcılar) ayrıştırılır, başlık MAC'ine dahil edilir ve atlanır. Desteklenen türlerin
  work factor, argüman sayısı, tuz/pay uzunluğu ve gövde uzunluğu kuralları ayrıştırma
  sırasında uygulanır; bozuk başlıklar hiçbir yüke dokunulmadan başarısız olur.
- **X25519:** `shared` üzerinden HKDF-SHA-256, salt `eph_share || recipient`, info
  `age-encryption.org/v1/X25519`; sıfır nonce'lu ChaCha20-Poly1305 sarma. Sıfır
  paylaşılan sır, belirtimin gerektirdiği gibi şifre çözmeyi iptal eder.
- **scrypt:** dosya başına 16 baytlık rastgele tuz, `scrypt(N = 2^work, r = 8, p = 1,
  dkLen = 32, S = "age-encryption.org/v1/scrypt" || salt, P = passphrase)`, ardından
  sıfır nonce'lu ChaCha20-Poly1305 sarma. Work factor kanonik ondalıktır
  (`^[1-9][0-9]*$`). Şifreleme varsayılan **18** kullanır ve 10–22 arasını kabul eder
  (`--work-factor`); şifre çözme **22** üzerindeki work factor'ları age'in varsayılan
  sınırı gibi reddeder. 23 hemen reddedilir, hesaplanmaz.
- **ssh-ed25519:** 4 baytlık etiket `SHA-256(SSH açık anahtar tel bloğu)[:4]`'ün
  Base64'üdür; Ed25519 açık anahtarı Montgomery X25519 açık anahtarına dönüştürülür.
  Paylaşılan sır `X25519(tweak, X25519(ephemeral, recipient))`'tir; burada
  `tweak = HKDF-SHA-256(ikm = boş, salt = SSH tel bloğu, info =
  "age-encryption.org/v1/ssh-ed25519")` ve sarma anahtarı aynı etiketi
  `eph_share || recipient_x25519` tuzuyla kullanır. Kimlik, **parolasız** bir OpenSSH
  gizli anahtarındaki 32 baytlık Ed25519 seed'idir ve referans `agessh` paketiyle
  birebir aynı biçimde dönüştürülür.
- Başlık MAC'i (HKDF anahtarı `header` ile HMAC-SHA-256) hiçbir yük düz metni
  yazılmadan önce doğrulanır. Yük STREAM'i: ChaCha20-Poly1305, 64 KiB parçalar,
  11 bayt big-endian sayaç + son bayrak; sondaki fazladan veri ve ilk olmayan boş son
  parça reddedilir.
- **ASCII armor:** tam `AGE ENCRYPTED FILE` işaretleriyle sıkı PEM, kanonik dolgulu
  standart Base64, 64 sütunluk satırlar (son satır daha kısa veya tam 64 sütun
  olabilir), LF veya CRLF satır sonları ve yalnız blok öncesi/sonrasında boşluk.
  `sable age-decrypt` armorlu girdiyi otomatik algılar. Başlıklar, PGP sağlama satırı,
  blok içinde boş satır, çıplak CR, fazla uzun veya erken kısa satırlar, kanonik
  olmayan/eksik dolgulu Base64 ve blok öncesi/sonrası çöp reddedilir. `age-encrypt`
  üzerindeki `--armor` armorlu çıktı yazar.
- Sable CLI çıktıyı çıktı dizininde geçici dosyayla yazar ve hatada kaldırır; başarısız
  şifre çözme çıktı dosyası bırakmaz.

## Doğrulandı

Önbellekteki **age 1.4.0** binary'siyle yerelde (bloklayan CI'nin parçası değil):

| Yön | Boyutlar / vektörler | Sonuç |
|---|---|---|
| Sable `age-encrypt` → `age -d` (X25519) | 0, 1, 65535, 65536, 65537, 131077 bayt | hepsi eşleşti |
| `age -r` → Sable `age-decrypt` (X25519) | aynı altı boyut | hepsi eşleşti |
| X25519 iki alıcı, iki yön, iki kimlik | 131077 bayt | ikisi de eşleşti |
| Sable `age-encrypt --ssh-key` → `age -d -i` | aynı altı boyut | hepsi eşleşti |
| `age -R` → Sable `age-decrypt --age-identity` | aynı altı boyut | hepsi eşleşti |
| Karışık X25519 + ssh-ed25519, iki yön | 3.000 bayt; her iki kimlik | hepsi eşleşti |
| ASCII zırhlı age dosyaları, iki yön (`age -a` ↔ `sable ... --armor`) | 16 bayt | eşleşti |
| scrypt: testkit `scrypt` vektörü (age üretimi, work factor 10, parola `password`) | yük SHA-256 | `013f5440…2fd2ab` eşleşti |
| C2SP/CCTV age testkit, desteklenen kapsam | X25519 + scrypt + ASCII armor + başlık/akış vektörleri | **128 geçti, 0 başarısız** (19 atlandı: hibrit PQ) |

[`scripts/check_age_testkit.py`](../scripts/check_age_testkit.py) betiği testkit
koşusunu yeniden üretir. İlk kullanımda C2SP/CCTV vektörlerini pinli bir commit'ten
indirir ve CI'ın ana test işinde koşar. Yukarıdaki gerçek-age karşılaştırmaları
yerelde koşuldu; repodaki birim/CLI testleri sınır boyutlarını, kurcalama reddini,
yanlış kimlik/parolayı, büyük/küçük harf duyarlı stanza adlarını ve karışık alıcıları
kapsar.

## Açıkça desteklenmeyenler

- **age kuantum sonrası alıcıları (`age1pq1…`, `mlkem768x25519`)** ve
  `AGE-SECRET-KEY-PQ-…` kimlikleri. age 1.4 bunları varsayılan üretir; klasik anahtar
  için `age-keygen -pq=false` kullanın. Sable sessizce geri düşmez. age 1.4'ün bazı
  donanım/plugin yollarındaki PQ alıcıları da kapsam dışıdır.
- age köprüsünde **`ssh-rsa` alıcıları, ECDSA SSH anahtarları ve parola korumalı
  OpenSSH gizli anahtarları**. (Sable'ın kendi SSH alıcı kipi parola korumalı SSH
  anahtarlarını destekler; bu farklı, Sable konteyneri yoludur.)
- **Plugin'ler** ve etiketli donanım alıcı türleri (`p256tag`, `mlkem768p256tag`).
- **Sable hibrit PQ şifrelemesi veya Sable gönderen imzaları.** age dosyalarında Sable
  imzası yoktur; `age-encrypt` kuantum sonrası alıcı gizliliği vermez ve bu yolda
  `--sign` yoktur.
- **OpenPGP / RFC 9980** — bu yol yalnız age v1'dir. Ayrı bir klasik OpenPGP köprüsü
  vardır (`openpgp-encrypt` / `openpgp-decrypt`); ancak RFC 9980 kuantum sonrası
  OpenPGP'yi uygulamaz; gömülü OpenPGP imzaları `--verify-key` ile doğrulanabilir; bkz.
  [OPENPGP_INTEROP](OPENPGP_INTEROP.md).
- `ssh-ed25519` **anonim değildir**: başlık SSH açık anahtarının 32-bit parmak izini
  taşır. scrypt parola tabanlıdır ve kriptografik katmanda alıcı anonimliği sunmaz;
  güçlü ve benzersiz bir parola kullanın. Bu yolların hiçbiri age v1'in kendi
  özelliklerinin ötesinde anahtar taahhüdü, ileri gizlilik veya anti-replay sunmaz.
  Bağımsız denetim veya üretim iddiası yoktur.

Mevcut Python yardımcısı [`scripts/interop_age.py`](../scripts/interop_age.py) age1pq1
alıcıları için age CLI üzerinden kullanılmaya devam eder; yerel biçim uyumluluğu
değildir ve yerel X25519, scrypt, `ssh-ed25519` veya armor yolları için gerekmez.
Bkz. [INTEROP](INTEROP.md), [THREAT_MODEL](THREAT_MODEL.md) ve [STATUS](STATUS.md).
