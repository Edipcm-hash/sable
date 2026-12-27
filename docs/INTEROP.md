# Birlikte çalışabilirlik notu — age 1.4, RFC 9980, SAFE

> **Türkçe** | [English](INTEROP.en.md)

**Durum:** v1.5 (Cyborg) araştırma/karar notu · 27 Aralık 2026
**Kapsam:** age 1.4, RFC 9980/OpenPGP ve SAFE ile Sable arasındaki farklar; hangi
köprülerin bu ufukta yapılacağı/yapılmayacağı. Bu belge **uyumluluk iddiası değildir**.

## 1. Kısa karar

Sable v1.5 itibarıyla **age 1.4 veya OpenPGP/RFC 9980 ile doğrudan dosya uyumluluğu
sunmaz**. Ana biçim v1/v2 dondurulmuş kalır. Tam köprü, yeni bir biçim/uygulama
yüzeyi ve ek denetim gerektirdiği için bu ufukta **ertelendi**; Sable'ın odağı
"imzalı ve alıcıya özel dosya teslimi"dir.

Bu, rakipleri yok saymak değildir: Sable'ın primitifleri RFC 9980'in zorunlu profiliyle
aynıdır; ancak **uyumlu primitif ≠ uyumlu dosya biçimi**.

## 2. RFC 9980 / OpenPGP eşlemesi

| Katman | Sable | RFC 9980 (zorunlu profil) | Uyumlu mu? |
|---|---|---|---|
| KEM | X25519 + ML-KEM-768, HKDF-SHA-256 | ML-KEM-768 + X25519 (composite KEM) | Aynı bileşenler; farklı kombinasyon/KDF kodlaması |
| İmza | Ed25519 + ML-DSA-65 | ML-DSA-65 + Ed25519 (composite) | Aynı bileşenler; farklı transkript/paket |
| AEAD | AES-256-GCM, 64 KiB parça | OpenPGP SEIPD/OCB (AES-256 önerilir) | Farklı zarf/paket |
| KDF | Argon2id (kimlik) + HKDF | OpenPGP S2K/paket kuralları | Farklı |
| Biçim | Özel Sable v1/v2 | OpenPGP v6/v4 paketleri | **Uyumsuz** |
| PKI | Yok; `.sigpub` pin/trust store | Sertifika/anahtar grafiği | Farklı güven modeli |

**Sonuç:** Sable'ın kripto seçimleri RFC 9980 ile uyumlu bir profil oluşturur; ancak
dosyalar OpenPGP istemcileri (GnuPG `--allow-9980`, RNP 0.19, Thunderbird) tarafından
açılamaz. Tam OpenPGP uygulaması ayrı bir ürün büyüklüğünde iştir; bu ufukta yapılmaz.

## 3. age 1.4 eşlemesi

| Özellik | Sable | age 1.4 |
|---|---|---|
| KEM | X25519 + ML-KEM-768, HKDF-SHA-256 | `mlkem768x25519` HPKE KEM |
| AEAD | AES-256-GCM, 64 KiB | ChaCha20-Poly1305, 64 KiB |
| Parola | Argon2id (kimlik dosyası) | scrypt |
| Gönderen imzası | Gömülü Ed25519 + ML-DSA-65 | Yok |
| Biçim/spesifikasyon | Özel Sable v1/v2 | C2SP age v1.4 |
| Ekosistem | Sable CLI/kütüphane | age/rage/plugin ekosistemi |

**Köprü seçenekleri:**

1. **age-plugin uyumu:** Sable anahtarlarını age ekosistemine bir plugin ile sunmak.
   Ana Sable biçimi korunur; ancak age zarfı Sable imza/transkriptini taşımaz.
2. **Dışa/içe aktarma:** age dosyasını Sable tarafında doğrulama/imzalama için sarmak.
   Yeni bir güven sözleşmesi ve test yüzeyi gerektirir.
3. **Hiçbiri:** odak Sable'ın kendi imzalı teslim akışında kalmak.

**v1.5 kararı:** 1 ve 2 için yalnızca tasarım seçenekleri kaydedilir; uygulama yok.
Kullanıcıların ihtiyacı ölçülürse v1.6 sonrası ayrı bir iş olarak ele alınır.

## 4. SAFE (IETF draft)

SAFE (`draft-sullivan-safe`) büyük dosya, çoklu alıcı, çok faktörlü kilit ve rastgele
erişim gibi benzer hedefler taşır; ML-KEM-768 ve Argon2id gibi bileşenler kullanır.
Ancak bir **İnternet taslağıdır**, olgun bir uygulama ve Sable istemcisi yoktur;
Sable biçimini SAFE'ye dönüştürmek yeni bir format çalışmasıdır. Bu ufukta takip
edilir, uygulanmaz.

## 5. v3 ve ileri ufuk

- Metadata gizliliği, key commitment, çok faktörlü alıcı ve geri oynatma/tazelik
  istekleri **v3** araştırmasına aittir; v1/v2'yi değiştirmeden yapılamaz.
- age/OpenPGP köprüsü, v3'ten bağımsız bir **entegrasyon** kararıdır; ileride ayrı
  bir PoC olarak değerlendirilebilir.
- Hiçbir koşulda "age uyumlu" veya "OpenPGP uyumlu" denmeden önce resmi test
  vektörleriyle doğrulanmış bir implementasyon gerekir.

## 6. Kaynaklar

- [age 1.4 sürüm notları](https://github.com/FiloSottile/age/releases/tag/v1.4.0)
- [C2SP age specification](https://c2sp.org/age)
- [RFC 9980 — Post-Quantum Cryptography in OpenPGP](https://www.rfc-editor.org/info/rfc9980)
- [SAFE Internet-Draft](https://datatracker.ietf.org/doc/draft-sullivan-safe/00/)
