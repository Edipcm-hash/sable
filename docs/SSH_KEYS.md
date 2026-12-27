# SSH anahtarları ve Sable alıcıları

> **Türkçe** | [English](SSH_KEYS.en.md)

**v2.0 durumu:** doğrudan `sable encrypt -R ~/.ssh/id_ed25519.pub` **uygulanmadı**.
Bu not, bunun neden tek satırlık bir dönüşüm olmadığını ve güvenli bir tasarımın nasıl
görüneceğini açıklar.

## Neden bir Ed25519 SSH açık anahtarı hibrit Sable alıcısı değildir?

Sable'ın alıcı anahtarı **X25519 açık anahtarı + ML-KEM-768 kapsülleme anahtarı**
çiftidir (1216 bayt). Şifreleme X25519 ECDH ve ML-KEM kapsüllemesi yapar, iki paylaşılan
sırrı HKDF-SHA-256'da birleştirerek KEK üretir (bkz. [FORMAT](FORMAT.md)).

`ssh-ed25519` açık anahtarı Ed25519 eğrisinde bir noktadır. Klasik ECDH için Montgomery
X25519 açık anahtarına eşlenebilir; gizli anahtar da çözme için dönüştürülebilir. Ancak
içinde **ML-KEM gizli yarısı yoktur**. Gönderen, yalnızca klasik açık anahtarı kullanarak
gelecekteki kuantum saldırganına karşı korunan bir sır üretemez; gönderen tarafında
ML-KEM anahtar çifti üretip sırrını X25519 altında sarmak da güvenliği X25519'a indirger.

Böyle bir yolu "hibrit kuantum sonrası" diye adlandırmak yanıltıcı olur. v2.0 bu yüzden
`-R` desteği vaat etmez.

## Dürüst olacak tasarımlar

1. **Açıkça klasik suite.** Yalnız dönüştürülmüş X25519 anahtarını kullanan bir
   `X25519-SSH` suite'i (ML-KEM yok). CLI `-R` kabul edebilir ama konteyner
   `classical-only` diye etiketlenmelidir; biçim suite kimliği, KDF alan ayrımı ve
   eşleşen bir SSH gizli anahtar yolu (`sable decrypt --ssh-key`) gerektirir. Bu,
   OpenSSH gizli anahtarlarını (şifreliler dahil) ayrıştırmayı ve dikkatli bir geçiş
   hikâyesini gerektirir. Kolaylıktır, PQ iddiası değildir.
2. **Çevrimdışı SSH → Sable kimlik içe aktarımı.** Yerelde SSH anahtar tohumundan Sable
   kimliği türetip .sdrk olarak saklamak. Bu bir anahtar yönetimi iş akışıdır; rastgele
   alıcılar için `-R` değildir ve açık rotasyon/yedekleme rehberi ister.
3. **age tarzı SSH stanza'sı.** age SSH alıcı kurallarını ayrı bir uyumluluk katmanı
   olarak kullanmak; tel biçimi değişir ve v1/v2'ye yapıştırılmak yerine v3 kararıyla
   değerlendirilmelidir.

İstenen kullanım deneyimine en yakını klasik suite'tir ve muhtemelen sonraki adımdır.
Kuantum sonrası olarak tanımlanmamalıdır. O zamana kadar `sable keygen` ile bir Sable
kimliği üretin (veya alıcı üretsin) ve `.sdrpub` / `.sigpub` dosyalarını güvenilir bir
kanaldan değiştirin.

Ayrıca bkz.: [STATUS](STATUS.md), [KEY_MANAGEMENT](KEY_MANAGEMENT.md),
[FORMAT](FORMAT.md), [V3_DECISION](V3_DECISION.md).
