# Native age v1 birlikte çalışabilirliği — yalnız klasik X25519

> **Türkçe** | [English](AGE_INTEROP.en.md)

**Durum:** v2.1.1 sonrası güncel geliştirme derlemesi (yayınlanan v2.1.1
varlıklarında henüz yok). Beta / Experimental. Bağımsız denetim yok.

Sable, **klasik X25519** alıcı türü (`age1…` / `AGE-SECRET-KEY-1…`) için sıradan
**age v1** dosyalarını okuyup yazabilir. Baytlar age'in tel biçimidir, Sable
konteyneri değildir.

```sh
# Sable bir age v1 dosyası şifreler (klasik age alıcısı)
sable age-encrypt rapor.txt -r age1... -o rapor.txt.age

# age 1.4 çözer
age -d -i age-key.txt -o rapor.txt rapor.txt.age

# age 1.4 şifreler; Sable çözer
age -r age1... -o rapor.txt.age rapor.txt
sable age-decrypt rapor.txt.age --age-identity age-key.txt -o rapor.txt
```

Klasik age anahtarı `age-keygen -pq=false -o age-key.txt` ile üretilir; alıcısı
`age-keygen -y age-key.txt` ile yazdırılır. age kimlik dosyası yorumlar ve birden
fazla kimlik satırı içerebilir; Sable her klasik kimliği dener ve eşleşen ilk
X25519 stanza'sını kullanır.

## Uygulananlar

- age v1 başlığı (`age-encryption.org/v1`), bir veya daha fazla `X25519` stanza'sı,
  başlık MAC'i (HKDF anahtarı `header` ile HMAC-SHA-256) ve yük STREAM'i
  (ChaCha20-Poly1305, 64 KiB parçalar, 11 bayt big-endian sayaç + son bayrak).
- X25519 dosya anahtarı sarma: `shared || eph_share || recipient` üzerinden
  HKDF-SHA-256, info `age-encryption.org/v1/X25519`, sıfır nonce'lu
  ChaCha20-Poly1305.
- Yük anahtarı: HKDF-SHA-256(`file_key`, salt = yük nonce'u, info `payload`).
- Kanonik padsiz Base64, yanlış HRP'lerin Bech32 reddi, sınırlı başlık/satır
  ayrıştırma, hiçbir yük düz metni yazılmadan önce başlık MAC doğrulaması, sabit
  zamanlı MAC doğrulaması, sıfır paylaşılan sırrın reddi.
- Sable CLI çıktıyı çıktı dizininde geçici dosyayla yazar ve hatada kaldırır;
  kimlik doğrulama hatasında düz metin serbest bırakılmaz.

## age 1.4.0 ile doğrulandı

Önbellekteki `age 1.4.0` binary'si ve `age-keygen -pq=false` klasik anahtarıyla:

| Yön | Boyutlar (bayt) | Sonuç |
|---|---|---|
| Sable `age-encrypt` → `age -d` | 0, 1, 65535, 65536, 65537, 131077 | hepsi eşleşti |
| `age -r` → Sable `age-decrypt` | 0, 1, 65535, 65536, 65537, 131077 | hepsi eşleşti |
| İki alıcı, iki yön, iki kimlik | 131077 | iki kimlik de eşleşti |
| `age1pq1` alıcısı / `AGE-SECRET-KEY-PQ-` kimliği | — | açıkça reddedildi |

Repodaki birim/CLI testleri sınır boyutlarını, kurcalama reddini, yanlış kimliği ve
açık PQ reddini de kapsar. Yukarıdaki gerçek-age karşılaştırması önbellekteki age
binary'siyle yerelde koşuldu; CI'nin parçası değildir.

## Açıkça desteklenmeyenler

- **age kuantum sonrası alıcıları (`age1pq1…`, `mlkem768x25519`)** ve
  `AGE-SECRET-KEY-PQ-…` kimlikleri. age 1.4 bunları varsayılan üretir; klasik
  anahtar için `age-keygen -pq=false` kullanın. Sable sessizce geri düşmez.
- **Sable hibrit PQ şifrelemesi veya Sable gönderen imzaları.** age dosyalarında
  Sable imzası yoktur; `age-encrypt` klasik X25519 + ChaCha20-Poly1305'tir ve
  kuantum sonrası alıcı gizliliği vermez. Bu yolda `--sign` yoktur.
- **scrypt/parola alıcıları**, SSH alıcıları, plugin'ler ve ASCII armor.
- **OpenPGP / RFC 9980** — hâlâ köprü veya uyumluluk yok. Bu yalnız age v1'dir.
- age v1'in sağladığı ötesinde meta veri gizliliği, ileri gizlilik veya anti-replay
  yok; bağımsız denetim veya üretim iddiası yok.

Mevcut Python yardımcısı [`scripts/interop_age.py`](../scripts/interop_age.py) ve
geçici dosya dönüşümü, parola/scrypt age dosyaları ve age1pq1 alıcıları için age CLI
üzerinden kullanılabilir; bu yerel biçim uyumluluğu değildir.
Bkz. [INTEROP](INTEROP.md), [THREAT_MODEL](THREAT_MODEL.md) ve [STATUS](STATUS.md).
