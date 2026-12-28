# Birlikte çalışabilirlik notu — age 1.4, RFC 9980, SAFE

> **Türkçe** | [English](INTEROP.en.md)

**Durum:** v1.5'te yazıldı, v2.0'de geçerli. 27 Aralık 2026.

> **Güncelleme (28 Aralık 2026, v2.2.0 sonrası):** güncel geliştirme derlemesi
> **klasik X25519, scrypt parola ve OpenSSH `ssh-ed25519` alıcıları** için yerel age
> v1 birlikte çalışabilirliği ekler (`sable age-encrypt` / `sable age-decrypt`).
> X25519 v2.2.0'da yayınlandı; scrypt, `ssh-ed25519` ve sıkı ASCII armor daha yeni ve
> yayınlanmadı. `age1pq1` kuantum sonrası alıcılar, `ssh-rsa` ve plugin'ler
> desteklenmez. Ayrı bir **klasik OpenPGP** köprüsü artık rpgp ile açık anahtarlı
> şifreleme/çözme sunar; gömülü OpenPGP imzaları `--verify-key` ile doğrulanabilir ve
> RFC 9980 kuantum sonrası OpenPGP'yi uygulamaz. Bkz. [AGE_INTEROP](AGE_INTEROP.md) ve
> [OPENPGP_INTEROP](OPENPGP_INTEROP.md).

Bu not age 1.4, RFC 9980/OpenPGP ve SAFE ile Sable arasındaki farkları ve hangi
köprülerin yapılmadığını anlatır. Bir uyumluluk taahhüdü değildir.

## Kısa karar

Sable v2.0 itibarıyla age 1.4 veya OpenPGP/RFC 9980 dosyalarını doğrudan açmaz ve
onların okuyacağı dosya üretmez. v1/v2 biçimleri dondurulmuş durumda. Tam köprü yeni
bir biçim ve uygulama yüzeyi gerektiriyor; bu dönemde ertelendi. Sable'ın odağı
imzalı ve alıcıya özel dosya teslimi.

Sable'ın primitifleri RFC 9980'in zorunlu profiliyle aynı. Ama aynı primitifleri
kullanmak aynı dosya biçimi anlamına gelmiyor.

age kullanıcıları için yardımcı bir dönüşüm aracı var; bu bir biçim köprüsü değil:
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

Bileşenler aynı olsa da Sable dosyaları GnuPG `--allow-9980`, RNP 0.19 veya
Thunderbird gibi OpenPGP istemcileriyle açılmaz. Tam OpenPGP uygulaması ayrı bir
ürün büyüklüğünde; bu dönemde yapılmadı.

## age 1.4

| Özellik | Sable | age 1.4 |
|---|---|---|
| KEM | X25519 + ML-KEM-768, HKDF-SHA-256 | `mlkem768x25519` HPKE KEM |
| AEAD | AES-256-GCM, 64 KiB | ChaCha20-Poly1305, 64 KiB |
| Parola | Argon2id (kimlik dosyası) | scrypt |
| Gönderen imzası | Gömülü Ed25519 + ML-DSA-65 | Yok |
| Biçim | Özel Sable v1/v2 | C2SP age v1.4 |
| Ekosistem | Sable CLI/kütüphane | age/rage/plugin ekosistemi |

Köprü için iki yol düşünüldü: Sable anahtarlarını age eklentisi olarak sunmak veya
age dosyalarını Sable tarafında doğrulama/imzalama için sarmak. İkisi de yeni bir güven
sözleşmesi ve test yüzeyi gerektiriyor; ayrıca age zarfı Sable'ın gömülü imzasını
taşımaz. Uygulama yapılmadı. Kullanıcı talebi gelirse ayrı iş olarak ele alınacak.

### Yardımcı dönüşüm (yalnızca age 1.4)

[`scripts/interop_age.py`](../scripts/interop_age.py), tek dosya için `sable-to-age` ve `age-to-sable` sunar.
Sable ve age CLI'larını (`--sable`, `--age`) gerektirir; özel bir geçici dosyaya
çözer, diğer araçla yeniden şifreler ve başarıda veya ele alınan hatada geçici dizini
silinir. Geçici düz metin için `--temp-dir` ile yazılabilir bir konum seçilebilir.

Bu, yerel age uyumluluğu değil: tel biçimleri hâlâ farklı, Sable'ın gönderen imzası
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
bağımsız bir entegrasyon kararı. "age uyumlu" veya "OpenPGP uyumlu" demeden önce
resmi test vektörleriyle doğrulanmış bir uygulama gerekir.

Kaynaklar: [age 1.4](https://github.com/FiloSottile/age/releases/tag/v1.4.0),
[C2SP age](https://c2sp.org/age),
[RFC 9980](https://www.rfc-editor.org/info/rfc9980),
[SAFE taslağı](https://datatracker.ietf.org/doc/draft-sullivan-safe/00/).
