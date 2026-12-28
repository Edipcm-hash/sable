# Sable'ın altı yılı

> **Türkçe** | [English](STORY.en.md)

Bu, kodun arkasındaki hikâye; bakımcı tarafından yazıldı. Bir güvenlik iddiası değildir;
güncel durum [STATUS](STATUS.md) belgesindedir. Bu yazı v2.0 sürümünde yazıldı; sonraki
yetenekler ve sınırlar README ve STATUS belgelerinde kayıtlıdır.

## Nasıl başladı?

Altı yıl önce "kuantum sonrası dosya şifreleme"nin, primitifler yalnızca çağrılmakla
kalmayıp birleştirildiğinde gerçekten ne anlama geldiğini anlamak istedim. Basit bir
soruyla başladı: küçük, okunabilir bir Rust aracı, bir dosyayı anahtarı hem klasik hem
de kuantum sonrası olan bir alıcıya şifreleyebilir ve alıcı yine de gönderenin kim
olduğunu bilebilir mi?

İlk sürümler bilinçli olarak küçüktü: hibrit KEM, parçalı AES-GCM yükü, parolayla
korunan anahtar dosyası. Sürümlere Cartoon Network karakter adları verdim; mühendislik
biraz da eğlenceli olmalı. Finn, Samurai Jack, Dexter, Raven, Starfire, Beast Boy,
Aqualad, Kid Flash, Speedy ve v2.0 için **Terra**.

## Neyin zorlaştığı

- **Kriptografiyi birleştirmek zor kısımdır.** ML-KEM veya AES-GCM çağırmak birkaç
  satırdır; alıcı anahtarlarını, imzaları, parça sayaçlarını, son bayrağını, nonce'ları
  ve alan ayırıcılarını tek doğrulanmış bir transcript'e bağlamak çok daha uzun sürdü.
  Başka bir uygulamada her alanın belirsizlik taşımaması gerekir.
- **"Dondurulmuş" henüz tutamayacağım bir sözdü.** Biçimi v1.0'da bağımsız denetim
  olmadan dondurdum. Bu disiplinli hissettiriyordu, ancak her yararlı geri bildirimi
  etiketle çatışmaya dönüştürdü. v2.0'da Format-Frozen'ı kaldırıp **Beta /
  Experimental**'a döndüm. Kod dikkatli; iddia da gerçekle eşleşmeli.
- **Zor kenar yalnızca şifre değil.** Tampon kilitleme, zeroize, geçici dosyalar,
  Windows ACL'leri, parola işleme ve yanlışlıkla üzerine yazma davranışı matematikten
  daha çok hata üretti. `doctor`, `quickstart`, `trust` gibi küçük operasyonel
  komutlar ve testler eklemeyi sürdürdüm; kullanıcı ürünü buralarda hissediyor.
- **Sınırlar tasarımın parçası.** Neyin korunmadığını açıkça yazdım: üst veri, ileri
  gizlilik, anahtar kurtarma, donanım anahtarları, yan kanallar. Şeklini söyleyen bir
  aracı değerlendirmek daha kolay. Ayrı SL-128 araştırmasının bu depodan çıkması da
  bu yüzden: bir öğrenme projesiydi, hiçbir zaman Sable primitifi değildi ve buradaki
  varlığı Sable'ın ne kullandığı hakkında yanlış izlenim yaratabilirdi.

## Değişmeyen

Yalnızca standart primitifler: X25519 + ML-KEM-768, HKDF-SHA-256, AES-256-GCM,
Argon2id, Ed25519 + ML-DSA-65. Üründe kendi şifremiz yok. Deterministik KAT'ler,
yerel güven deposu, tekrarlanabilir derlemeler, SBOM, çoklu platform paketleri, fuzz
ve işlevsel Test Me smoke. Bir de yol boyunca test eden, tartışan, bildiren ve
cesaretlendiren insanlar. Takma adları depo ana sayfasında; her birine minnettarım.

## v2.0 nereye gidiyordu?

v2.0 bilinçli bir açılım:

- **Dağıtım.** Herkesin klonlayıp derlemesini istemek yerine tek satırlık kurucular ve
  hazır Cargo metadata'sı.
- **ASCII armor.** E-posta ve sohbetle taşınabilen bir yük.
- **Daha anlaşılır giriş.** Sable'ın ne olduğunu ve otuz saniyede nasıl deneneceğini
  anlatan README; mühendislik kanıtları docs altında.

Dürüst bir SSH anahtar yolu, dış incelemeyle gelişebilen bir konteyner biçimi ve daha
iyi operasyonel sertleştirme hâlâ yapmak istediklerim arasında. Bunları erken iddia
etmek yerine dikkatlice yayınlamayı tercih ediyorum. Buraya kadar okuduğunuz için
teşekkürler — ve projeyi yüksek standartta tuttuğunuz için.
