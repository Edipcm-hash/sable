# SSH Ed25519 anahtarları Sable alıcısı olarak (classical-only)

> **Türkçe** | [English](SSH_KEYS.en.md)

**v2.1 durumu:** `sable encrypt -R ~/.ssh/id_ed25519.pub` ve
`sable decrypt --ssh-key ~/.ssh/id_ed25519` uygulandı. **Açıkça classical-only'dir
(suite 2): X25519 kullanılır, ML-KEM yoktur.** Bu yolu kuantum sonrası alıcı
şifrelemesi diye tanımlamayın. `--sign` istenirse gönderen imzası normal hibrit
Ed25519 + ML-DSA-65 v2 footer'ı olarak kalır.

## Kullanım

```sh
# Alice, Bob'un mevcut SSH açık anahtarına şifreler ve Sable kimliğiyle imzalar
sable encrypt rapor.pdf -R ~/.ssh/id_ed25519.pub \
  --sign alice.sdrk --armor -o rapor.pdf.sdr.asc

# Bob, Alice'in hibrit imzasını doğrular, sonra SSH gizli anahtarıyla çözer
sable verify rapor.pdf.sdr.asc --from alice.sigpub
sable decrypt rapor.pdf.sdr.asc --ssh-key ~/.ssh/id_ed25519 \
  --from alice.sigpub -o rapor.pdf
```

- `-R`/`--ssh-recipient`, OpenSSH `ssh-ed25519 AAAA…` açık anahtar dosyasını alır.
- `--ssh-key`, eşleşen OpenSSH Ed25519 gizli anahtarını alır. Şifresiz ve parola
  korumalı OpenSSH gizli anahtarları desteklenir; otomasyon için
  `--passphrase-file <özel-dosya>` verin veya parolayı istemde girin.
- `--to` (Sable `.sdrpub`) ve `-R` (SSH) farklı suite'ler kullandığı için tek
  konteynerde karıştırılamaz. Karışık alıcı kümesi için ayrı konteynerler üretin.
- RSA, ECDSA ve SSH sertifika anahtarları reddedilir; yalnız `ssh-ed25519` desteklenir.
  `-R`, `--armor` ve `--sign` ile çalışır.
- `sable inspect` şunu gösterir: `Suite: 2 (X25519 (SSH Ed25519, classical-only; no ML-KEM))`.

## Yapı

1. SSH Ed25519 açık anahtarı çözülür ve Montgomery X25519 açık anahtarına dönüştürülür.
   Gizli anahtar tohumu, `ed25519-dalek`'in X25519 dönüşüm sözleşmesine göre hash/clamp
   edilerek eşleşen X25519 sırrı elde edilir.
2. Konteyner **suite 2** kullanır; başlık/alıcı girdisi boyutları ve sürüm alanı v1/v2
   ile aynıdır; ML-KEM şifreli metin alanı 1088 sıfır bayt, alıcı işaretçisinin ML-KEM
   açık anahtar yarısı 1184 sıfır bayttır.
3. `IKM = X25519(geçici, alıcı) || eph_pub || recipient_x25519`;
   `KEK = HKDF-SHA-256(salt=file_id, IKM, info="sable/v{1,2}/hkdf-x25519-ssh-to-kek")`.
   CEK sarma AES-256-GCM ve aynı AAD düzeniyle; yük aynı parçalı AES-256-GCM yapısıyla.
4. Gönderen imza doğrulaması değişmez: suite 2, v2 Ed25519 + ML-DSA-65 imza footer'ını
   zayıflatmaz.

Tam bayt düzeni: [FORMAT](FORMAT.md) §3.2.

## Güvenlik sınırları — bunu okuyun

- **Alıcı gizliliği kuantum sonrası değildir.** X25519'u kırmak (veya SSH gizli
  anahtarını ele geçirmek) çözmeyi sağlar. Ed25519 SSH anahtarında ML-KEM sırrı yoktur;
  açık anahtardan türetmek anlamsız olur.
- **Anahtar yeniden kullanımı.** `ed25519-dalek` imza anahtarının Diffie-Hellman için
  yeniden kullanılmasını önermez. Ayrı bir Sable kimliği (hibrit PQ) veya yalnız
  şifreleme için ayrı SSH anahtarı tercih edin; yüksek değerli SSH anahtarını hem imza
  hem çözme için kullanmayın.
- **Uzun ömürlü anahtarlar.** SSH anahtarları genellikle uzun ömürlüdür; uzun ömürlü
  anahtarla X25519 ECDH ileri gizlilik sağlamaz. Gelecek v3 tasarımı geçici alıcı
  konularını değerlendirebilir.
- **Gizli anahtar işleme.** OpenSSH anahtarı süreç belleğinde okunur/çözülür; parola
  işleme diğer Sable otomasyonuyla aynı `--passphrase-file` özel dosya kontrollerini
  izler. ssh-agent veya donanım token desteği yoktur.
- **Kendi kriptografisi yok.** Ayrıştırma `ssh-key`; dönüşüm `ed25519-dalek`'in belgelenmiş
  X25519 metotları; ECDH `x25519-dalek`.
- Bağımsız denetim ve dış test hâlâ yoktur.

Ayrıca bkz.: [STATUS](STATUS.md), [KEY_MANAGEMENT](KEY_MANAGEMENT.md),
[FORMAT](FORMAT.md), [THREAT_MODEL](THREAT_MODEL.md).
