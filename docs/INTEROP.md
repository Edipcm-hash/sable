# Birlikte çalışabilirlik notu — age 1.4, RFC 9980, SAFE

> **Türkçe** | [English](INTEROP.en.md)

**Durum:** v1.5'te yazıldı; **v2.5.0** (Killer Frost) için güncellendi. 28 Aralık 2026.

> **Güncelleme (28 Aralık 2026, v2.3.0):** Sable artık **klasik X25519, scrypt parola
> ve OpenSSH `ssh-ed25519` alıcıları** için yerel age v1 birlikte çalışabilirliği ve
> sıkı ASCII armor sunar (`sable age-encrypt` / `sable age-decrypt`). X25519 v2.2.0'da;
> scrypt, `ssh-ed25519` ve armor v2.3.0'da yayınlandı. `age1pq1` kuantum sonrası
> alıcılar, `ssh-rsa` ve plugin'ler desteklenmez. Ayrı bir **klasik OpenPGP** köprüsü
> rpgp (SEIPD v1) ile açık sertifikalı şifreleme, çözme ve doğrulama yapar. OpenPGP
> imzalama (ayrık, clearsigned, yalnız imzalı ve imzalı+şifreli) v2.4.0'da, parola
> tabanlı (simetrik) OpenPGP mesajları v2.5.0'da yayınlandı; RFC 9980 kuantum sonrası
> OpenPGP yoktur. Bkz.
> [AGE_INTEROP](AGE_INTEROP.md) ve [OPENPGP_INTEROP](OPENPGP_INTEROP.md).

Bu not age 1.4, RFC 9980/OpenPGP ve SAFE ile Sable arasındaki farkları ve hangi
köprülerin yapılmadığını anlatır. Bir uyumluluk taahhüdü değildir.

## Kısa karar

Sable'ın kendi v1/v2 konteyneri bir age veya OpenPGP dosyası değildir ve onların
güven/biçim anlamlarını taşımaz. v1/v2 biçimleri değişmedi. v2.3.0 iki ayrı klasik
köprü ekler: age v1 (X25519, scrypt, `ssh-ed25519`, ASCII armor) ve OpenPGP (açık
anahtarlı ve parola tabanlı SEIPD v1 şifreleme/çözme ve açık sertifikalı doğrulama). Bu
köprü dosyaları Sable gönderen imzası taşımaz ve RFC 9980 kuantum sonrası OpenPGP
uygulanmaz. Sable'ın odağı imzalı ve alıcıya özel dosya teslimi olarak kalır.

Sable'ın primitifleri RFC 9980'in zorunlu profiliyle aynı. Ama aynı primitifleri
kullanmak aynı dosya biçimi anlamına gelmiyor.

age kullanıcıları için yerel köprüden ayrı bir yardımcı dönüşüm aracı da var:
[`scripts/interop_age.py`](../scripts/interop_age.py) tek dosyayı bir CLI ile çözüp
diğeriyle yeniden şifreler. OpenPGP/RFC 9980 için böyle bir yardımcı yok.

## RFC 9980 / OpenPGP

| Katman | Sable | RFC 9980 (zorunlu profil) |
|---|---|---|
| KEM | X25519 + ML-KEM-768, HKDF-SHA-256 | ML-KEM-768 + X25519 (composite KEM) |
| İmza | Ed25519 + ML-DSA-65 | ML-DSA-65 + Ed25519 (composite) |
| AEAD | AES-256-GCM, 64 KiB parça | OpenPGP SEIPD/OCB (AES-256 önerilir) |
| KDF | Argon2id (kimlik) + HKDF | OpenPGP S2K/paket kuralları |
| Biçim | Özel Sable v1/v2 | OpenPGP v6/v4 paketleri |
| PKI | Yok; `.sigpub` pin ve güven deposu | Sertifika/anahtar grafiği |

Bileşenler aynı olsa da Sable konteynerleri GnuPG `--allow-9980`, RNP 0.19 veya
Thunderbird gibi OpenPGP istemcileriyle açılmaz. v2.3.0 köprüsü açık sertifikalar için
ayrı bir klasik OpenPGP SEIPD v1 yoludur. OpenPGP imzalama (isteğe bağlı imzalı+şifreli
mesajlar dahil) v2.4.0'da ve parola tabanlı (simetrik) mesajlar (isteğe bağlı imzalı)
v2.5.0'da yayınlandı; RFC 9980 PQ, güven ağı veya politika motoru uygulamaz ve tam bir
OpenPGP ürünü değildir.

## age 1.4

| Özellik | Sable | age 1.4 |
|---|---|---|
| KEM | X25519 + ML-KEM-768, HKDF-SHA-256 | `mlkem768x25519` HPKE KEM |
| AEAD | AES-256-GCM, 64 KiB | ChaCha20-Poly1305, 64 KiB |
| Parola | Argon2id (kimlik dosyası) | scrypt |
| Gönderen imzası | Gömülü Ed25519 + ML-DSA-65 | Yok |
| Biçim | Özel Sable v1/v2 | C2SP age v1.4 |
| Ekosistem | Sable CLI/kütüphane | age/rage/plugin ekosistemi |

v2.3.0 köprüsü klasik X25519, scrypt parolaları ve OpenSSH `ssh-ed25519` alıcıları
için age v1 dosyalarını, sıkı ASCII armor dahil, uygular. Sable anahtarlarını age
eklentisi olarak sunmaz, age dosyalarına Sable'ın gömülü imzasını eklemez ve
`age1pq1` kuantum sonrası alıcıları, `ssh-rsa` veya plugin'leri desteklemez. Tam
kapsam için [AGE_INTEROP](AGE_INTEROP.md) belgesine bakın.

### Yardımcı dönüşüm (yalnızca age 1.4)

[`scripts/interop_age.py`](../scripts/interop_age.py), tek dosya için `sable-to-age` ve `age-to-sable` sunar.
Sable ve age CLI'larını (`--sable`, `--age`) gerektirir; özel bir geçici dosyaya
çözer, diğer araçla yeniden şifreler ve başarıda veya ele alınan hatada geçici dizini
silinir. Geçici düz metin için `--temp-dir` ile yazılabilir bir konum seçilebilir.

Yardımcı yerel köprü değildir: tel biçimleri hâlâ farklı, Sable'ın gönderen imzası
age'e taşınmaz, age üst verisi Sable'a kopyalanmaz, düz metin yükü dışında üst veri
korunmaz ve akış yolu yoktur. Çökme veya zorla sonlandırma geçici düz metni bırakabilir.
Yardımcı mevcut çıktının üzerine yazmayı reddeder. OpenPGP/RFC 9980 kapsam dışıdır.

## SAFE

SAFE (`draft-sullivan-safe`) büyük dosya, çoklu alıcı, çok faktörlü kilit ve
rastgele erişim gibi benzer hedefler taşıyor; ML-KEM-768 ve Argon2id kullanıyor.
Ancak bir İnternet taslağı ve olgun bir uygulaması yok. Sable biçimini SAFE'ye
dönüştürmek yeni bir biçim çalışması; bu dönemde yapılmadı.

## v3 ile ilişkisi

Metadata gizliliği, key commitment, çok faktörlü alıcı, geri oynatma/tazelik gibi
konular v3'e ait; v1/v2 değiştirilmeden eklenemez. age/OpenPGP köprüsü ise v3'ten
bağımsız bir entegrasyon kararı. Yerel age köprüsü, belgelenen kapsamda age 1.4.0 ve
sabitlenmiş C2SP/CCTV testkit'ine karşı denenir; bunu tam age uyumluluğu veya
OpenPGP/RFC 9980 uyumluluk iddiası olarak okumayın.

Kaynaklar: [age 1.4](https://github.com/FiloSottile/age/releases/tag/v1.4.0),
[C2SP age](https://c2sp.org/age),
[RFC 9980](https://www.rfc-editor.org/info/rfc9980),
[SAFE taslağı](https://datatracker.ietf.org/doc/draft-sullivan-safe/00/).
