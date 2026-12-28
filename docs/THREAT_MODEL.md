# Sable Tehdit Modeli — v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü)

> **Türkçe** | [English](THREAT_MODEL.en.md)

> Durum: v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü); bağımsız denetim
> yok. Bu belge bir güvenlik kanıtı değil; tasarım
> varsayımlarını ve bilinen boşlukları görünür kılmak içindir.

## 1. Kapsam ve korunan varlıklar

Kapsam: Sable ile bir dosyanın alıcı(lar)ın açık anahtarına şifrelenmesi, konteynerin
saklanması/taşınması ve alıcının gizli anahtarıyla çözülmesi.

| Varlık | Önemi |
|---|---|
| Düz metin içeriği | Gizlilik hedefi |
| İçerik anahtarı (CEK), KEK, paylaşılan sırlar | Gizlilik; açığa çıkarsa dosya açılır |
| Gizli kimlik (X25519 + ML-KEM-768 ve v2'de Ed25519 + ML-DSA-65 gizli anahtarları) | Alıcı kimliği ve gönderen kimliği; açığa çıkarsa geçmiş/gelecek dosyalar açılır veya sahte imza üretilebilir |
| Kimlik dosyası parolası | Gizli anahtarın çevrimdışı koruması |
| Açık anahtar bütünlüğü | Alıcıyı ve dosyanın hedefini doğrulamak |
| Gönderen imza açık anahtarı / imza bütünlüğü | v2 imzalı konteynerin gerçekten beklenen göndericiden geldiğini doğrulamak (anahtar bant dışı doğrulanmışsa) |
| Meta veri: dosya boyutu, alıcı sayısı/kimlikleri, file_id | Gizlilik (v0.2'de de korunmuyor) |
| Düz metin çıktısının bütünlüğü | Doğru ve değiştirilmemiş içerik |

## 2. Varsayımlar

1. **Uç noktalar güvenilir.** Çalışan işletim sistemi, bellek, süreçler ve kullanıcı hesabı
   zararlı yazılımdan arındırılmış; tuş kaydedici, hata ayıklayıcı veya bellek okuyucu yok.
2. **Alıcı açık anahtarı bant dışı doğrulanmıştır** (parmak izi güvenilir kanaldan
   karşılaştırılır). Sable'ın kendisi PKI, sertifika veya iletişim kanalı sağlamaz.
3. **İşletim sistemi CSPRNG'si doğru çalışır** ve `getrandom`/`OsRng` yeterli entropi
   üretir. RNG arızası tespit edilmediğinde güvenlik kaybolur.
4. **Parola yeterince güçlüdür** ve gizli tutulur. Argon2id çevrimdışı tahmini yavaşlatır;
   zayıf parolayı güvenli kılmaz.
5. **Kullanılan kütüphaneler doğru uygulanmıştır.** ML-KEM-768 FIPS 203 uyumlu RustCrypto
   `ml-kem 0.3.8` ile; X25519 `x25519-dalek 3.0.0`, Ed25519 `ed25519-dalek 3.0.0`
   (ikisi `curve25519-dalek 5.1.0`), AES-256-GCM `aes-gcm 0.10.3` ve Argon2id
   `argon2 0.5.3` ile gelir. Bu kütüphaneler bağımsız olarak denetlenmemiş olabilir;
   `ml-kem` README'si açıkça bağımsız denetim olmadığını söyler.
6. **ML-KEM-768 güvenlidir** (FIPS 203, NIST kategorisi 3) ve **X25519 en azından klasik
   varsayımlar altında** güvenlidir. Hibrit birleştiricimiz bağımsız kriptografik
   inceleme görmemiştir.
7. **İkili/uygulama bütünlüğü**: kullanıcı doğru `sable` ikilisini ve doğru kaynak
   deposunu çalıştırır; tedarik zinciri saldırısı yoktur.
8. **Gönderenin imza açık anahtarı güvenilir kanaldan doğrulanmıştır** (parmak izi
   karşılaştırması veya `--from <alice.sigpub>`). Gömülü imza anahtarı tek başına
   "bu dosya Alice'ten" demez; yalnızca "bu dosyayı bu anahtar imzaladı" der.
9. **Ed25519 ve ML-DSA-65 en az birinin güvenli olduğu varsayılır.** ML-DSA-65
   RustCrypto `ml-dsa 0.1.3` ile gelir; bağımsız denetlenmemiştir. İki imza da
   doğrulanmadan başarı dönülmez; biri kırılsa bile diğeri ayakta kalırsa hibrit
   tasarımın koruma hedefi sürer.

## 3. Aktörler ve yetenekler

| Aktör | Yetenek |
|---|---|
| **A1 — Pasif kayıtçı** | Konteyneri yakalar/saklar; trafiği veya dosyayı sonradan okuma umuduyla toplar. Bugün çözemese de "şimdi topla, sonra çöz" (harvest-now-decrypt-later) yapar. |
| **A2 — Aktif kurcalayan** | Konteyneri değiştirebilir: başlık alanları, alıcı girdileri, şifreli metin, parça sırası, uzunluk, kesme/ekleme. |
| **A3 — Kuantum yetenekli saldırgan** | Yeterince büyük kuantum bilgisayarıyla Shor'u çalıştırabilir; RSA/ECC/DH'yı kırar. Grover ile simetrik kaba kuvveti karekök hızlandırır. |
| **A4 — Kötü niyetli alıcı** | Dosyayı geçerli biçimde açabilen bir alıcı; düz metni ve CEK'yi bilir, yeniden şifreleyebilir. |
| **A5 — Yerel saldırgan** | Aynı makinede dosya sistemi/bellek erişimi, süreç izleme, yedek/geçici dosya okuma, parola dosyasını ele geçirme. |
| **A6 — Tedarik zinciri saldırganı** | Derleme araçları, bağımlılıklar veya dağıtılan ikiliyi değiştirme. |
| **A7 — Çok kiracılı sunucu / bulut sağlayıcısı** | Hipervizör bellek anlık görüntüsü, sunucu disk erişimi, ortak kiracı yan kanalları; Sable'ın bellek kilitleme/sıfırlaması düşmanca bir hipervizör karşısında etkisiz kalır; kötü niyetli bir sunucuya karşı koruma kapsam dışıdır (Varsayım 1). |

## 4. Tehditler, karşı önlemler, artık risk

| # | Tehdit | v0.2 önlemi | Artık risk / not |
|---|---|---|---|
| T1 | **Harvest-now-decrypt-later:** bugün kaydedilen dosyanın gelecekte kuantum bilgisayarla açılması | Alıcı başına ML-KEM-768 + X25519 hibrit KEM. CEK 256 bit rasgele; AES-256-GCM. | ML-KEM-768'in kırılması veya hibrit birleştiricinin kusuru gerekir. Anahtar gizliliği korunmalıdır. |
| T2 | Klasik ECC'nin (X25519) kırılması | Aynı CEK, ML-KEM paylaşılan sırrıyla da sarılır; iki sır HKDF'ye birlikte girer. | En az bir bileşen güvenli olmalı. Birleştirici kanıtlanmış standardımız değil; inceleme gerekli. |
| T3 | Başlık/sarma alanlarının değiştirilmesi (alıcı, param., file_id, nonce, geçici anahtar) | Sarma AAD'si bütün alıcı önekini, içerik AAD'si tüm başlığı kapsar. AEAD etiketi doğrulanmadan açma yok. | Geçerli yapıdaki değişiklikler AEAD tarafından `Authentication` ile reddedilir; yapısal ihlaller (sihir, sürüm, uzunluk, ayrılmış alan) `Format`/`Unsupported` hatası verir. Yanlış alıcı/anahtar da genel `Authentication` hatası verir. |
| T4 | Parçaların yeniden sıralanması/tekrarlanması/karıştırılması | Sayaç her parçada artar; sayaç hem nonce'ta hem AAD'de; başlık ve son bayrağı AAD'de. | Sayaç 2³²'de taşarsa hata (pratikte ulaşılamaz). |
| T5 | Kesme, son parçayı gizleme veya sona veri ekleme | "Son parça" bayrağı AEAD AAD'sindedir; v1'de son bayraktan sonra EOF, v2'de zorunlu imza footer'ı (5365 B) ve sonra EOF beklenir; son olmayan parça tam 64 KiB olmalıdır. | Düz metin boyutu parça sayısıyla sızar (kapsam dışı). v2'de footer'ın kendisi AEAD dışındadır; güvenilirliği imzadandır. |
| T6 | Nonce tekrarı | Dosya başına taze rastgele CEK; nonce = 8 B rastgele önek + 4 B tekil sayaç; sarma nonce'u her alıcıda rastgele ve KEK taze. | CEK veya KEK ele geçerse o dosyanın/alanın gizliliği gider. Rastgelelik kaynağı arızası varsayım dışı. |
| T7 | Hatalı alıcı/etiket için ayrıntılı hata sızdırma (oracle) | Kimlik doğrulama hataları tek tip `Authentication`; alıcı yoksa da aynı hata. | Altı keşifsel DudeCT probu var (X25519, ML-KEM, AES-GCM etiketi, Ed25519 doğrulama, AES anahtar-biti, HKDF IKM-biti); yeni çiftler üçer yerel çalıştırma ile gözlendi ve açık veri farklarıdır, kanıt değildir. Kapsamlı yan kanal incelemesi veya sabit zamanlılık kanıtı yok. Biçim hataları ile AEAD hatası ayrıdır; biçim doğrulaması saldırganın bildiği veriyle ilgilidir. |
| T8 | Gizli anahtar dosyasının çevrimdışı parola tahmini | Argon2id (varsayılan 19 MiB, t=2, p=1) + rastgele 16 B tuz; AES-256-GCM. | Zayıf parola kırılabilir; varsayılan maliyet güçlü parola varsayar. Argon2id belleği kilitlenmez; bellek sertleştirmesi sınırlıdır. |
| T9 | Bellekte kalan gizli malzeme | `zeroize`: gizli anahtar, paylaşılan sırlar, CEK, parola tamponları; `StaticSecret`/`ml-kem`/`ml-dsa` zeroize özellikleri. v1.1: çağıranın Argon2 blokları, AES tur anahtarları, SHA-2 çekirdekleri, HMAC/HKDF ve GHASH/Polyval durumu zeroize özelliklerini kullanır (x86/x86_64 GHASH/Polyval Drop; upstream aarch64 PMULL TODO). `LockedKey` CEK/KEK, `shared_x`, `shared_ml`, IKM; `LockedBuffer` düz metin parça/kimlik sırrı serileştirmesini kapsar (en iyi çaba; kilit reddedilirse yine sıfırlanır). | OS/allocator/derleyici/bağımlılık kopyaları, uzun ömürlü anahtarlar, swap/hibernation, dump ve soğuk bellek için mutlak silinme garantisi yok. Maskeleme/DPA dayanıklılığı yok. |
| T10 | Başarısız/bozuk çözümde kısmi düz metin yayımlama | CLI çıktıyı geçici dosyaya yazar, hata olursa siler; başarıda hedefe taşır. Kütüphane belgesi kısmi çıktı uyarısı verir. | Kütüphaneyi doğrudan kullanan çağıran bu kurala uymazsa kısmi düz metin yazılmış olur. |
| T11 | Girdinin veya anahtarın yanlışlıkla üzerine yazılması | Girdi==çıktı ve anahtar==çıktı kontrolleri; mevcut çıktı için varsayılan hayır, `--force` gerekir; `keygen` mevcut dosyanın üzerine yazmaz. | Yol karşılaştırması canonicalize/absolute ile yapılır; hardlink, yarış durumu (TOCTOU) ve sembolik bağlantı saldırıları tam olarak ele alınmadı. |
| T12 | Sürüm/suite düşürme (downgrade) | Sürüm 1 (imzasız) / 2 (imzalı) ve suite 1 başlıktadır; bilinmeyen değerler reddedilir. `--from` verilmişse imzasız v1 reddedilir. | Kullanıcı `--from` kullanmazsa imzasız v1 kabul edilir; CLI bunu açıkça yazar. v2 başlığını v1'e çevirmek AEAD'yi kırar; ama bildiği alıcı açık anahtarına yeni bir imzasız v1 dosyası üretebilen bir saldırgan (T16) için `--from` veya güvenilir imza anahtarı şarttır. |
| T13 | Kötü niyetli başlıkla bellek/CPU tüketimi | Alıcı sayısı ≤ 1024; parça uzunluğu ≤ 65552; Argon2id parametreleri sınırlı (m ≤ 256 MiB). | 1024 alıcıya kadar başlık ~1.2 MB; kabul edilebilir. Çok büyük dosya gövdesi doğal olarak işlenir. Hizmet engelleme (DoS) kapsam dışıdır. |
| T14 | Yanlış açık anahtarın kullanılması (key substitution) | Alıcı kimliği ve tam SHA-256 parmak izi gösterilir; kullanıcıdan doğrulaması istenir. | Doğrulama yapılmazsa saldırgan kendi açık anahtarını alıcı gibi verebilir. `.sdrk`/`.sdrpub`/`.sigpub` dosyalarının toptan değiştirilmesi yalnızca bant dışı parmak izi doğrulamasıyla fark edilir; sabitleme yapmadan `--passphrase-file` kullanan otomasyon hatları açıktadır. Sable PKI sağlamaz. |
| T15 | Tedarik zinciri / kütüphane kusuru | `Cargo.lock` pinleri; `#![forbid(unsafe_code)]`; saf Rust kripto kütüphaneleri; RustSec audit-check, CycloneDX SBOM ve `deny.toml` ile `cargo deny check` (advisory, lisans, ban, kaynak). `scripts/check_reproducible.py` iki release derlemesini yol eşleme + `SOURCE_DATE_EPOCH=0` ile karşılaştırır (CI `reproducible` işi). Ed25519 + ML-DSA-65 hibrit imza; ikisi de doğrulanır. | Bağımsız denetim yok. v1.2 release artefaktları SSH anahtarıyla imzalanmıştı (`release-keys/sable-release.pub`); v2.3.0 varlıkları checksum, SBOM, manifest ve sürüm dosyası attestation'ı içerir; v2.4.0, CI'da derlenen altı platform paketi (yedi ZIP doğrulandı) için build-time SLSA provenance'ı paket build workflow'larının içine ekler. Yerelde derlenen Windows GNU paketi ve birleşik sürüm dosyaları sürüm dosyası attestation'ı olarak kalır. Kod imzalama sertifikası veya imza paketi yoktur. Bu bütünlük/provenance kanıtıdır, kod imzası veya notarization değildir. Tekrarlanabilirlik kontrollü yerel ortamda ve Windows GNU için GNU-host Rust 1.100.0 sabitli hosted işte doğrulandı (iki hosted derleme bayt-özdeş; önceki fark MSVC-host PE zaman damgası/PDB GUID idi). Hosted ve yerel hash'lerin eşitliği iddia edilmez. `ml-dsa 0.1.3` README'si denetim olmadığını belirtir. Bu makinedeki derleme için yerel araç zinciri kullanılıyor. |
| T16 | Sahte gönderen / imzasız konteyner / imza tekrarı (replay) | v2'de başlık+alıcı girdileri+tüm parçalar+açık anahtarlar SHA-512 transcript'iyle imzalanır; Ed25519 **ve** ML-DSA-65 zorunludur. CLI doğrulanan imza parmak izini yazdırır; `--from` imzayı ve beklenen anahtarı zorunlu kılar. `sable verify` aynı imza kontrolünü şifre çözmeden/parola olmadan yapar ve `--from` ile anahtarı sabitler. | İmza isteğe bağlıdır: `--sign` kullanılmazsa v1 imzasız kalır. İmza gerçek bir göndereni kanıtlamaz, yalnızca "bu imza anahtarı bu dosyayı imzaladı" der. Aynı imzalı dosya tekrar oynatılabilir (tazelik/nonce protokolü yok). İmza, imzalandığı andaki anahtara bağlıdır; anahtar iptali/rotasyonu yoktur. |

## 5. Kapsam dışı — v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü)'de korunmuyor

- **Gönderen kimlik doğrulaması yalnızca koşulludur.** v0.2'de `--sign` ile v2 imzalı
  konteyner üretilebilir; Ed25519 + ML-DSA-65 imzaları doğrulanır. Ancak imza
  isteğe bağlıdır, imzasız v1 kabul edilir (aksi `--from` ile açıkça zorlanmalıdır).
  İmza açık anahtarının sahibi PKI olmadan kanıtlanmaz; parmak izi/`--from` gerekir.
  İnkâr edilemezlik hukuki/operasyonel bir güvence değildir; anahtar hırsızlığı,
  saat/tazelik yoktur ve imza tekrar oynatılabilir.
- **Meta veri gizliliği.** Dosya boyutu, alıcı sayısı ve `recipient_id` değerleri açıktır;
  dosya adı konteynerde yoktur ama dış ortamda görülebilir. Dolgu/padding yoktur.
- **İleriye dönük gizlilik (forward secrecy) ve post-compromise security.** Alıcının
  uzun vadeli gizli anahtarı sonradan ele geçirilirse, daha önce kaydedilmiş konteynerler
  çözülebilir (KEM alıcının statik anahtarına yapılır). X25519 geçici olsa da ML-KEM
  paylaşılan sırrı alıcının uzun vadeli `dk`'sıyla açılır.
- **Uç nokta güvenliği:** kötü amaçlı yazılım, root/admin, tuş kaydedici, ekran görüntüsü,
  bellek dump'ı, swap/hibernation, güvenli olmayan geçici klasörler.
- **Anahtar yönetimi ve politika:** HSM/TPM destekli anahtar işlemleri, smart card,
  anahtar rotasyonu, iptal, kurtarma, kurumsal politika, çok kullanıcılı yetkilendirme,
  denetim günlüğü, yedekleme. İsteğe bağlı TPM 2.0 mühürlü parola ve çevrimdışı eşikli
  kurtarma paylaşımları aşağıda ele alınır.
- **Yan kanal ve fiziksel saldırılar:** ölçülmüş sabit zamanlılık iddiası yok; elektromanyetik
  / güç / önbellek saldırıları, hata enjeksiyonu bu sürümde ele alınmamıştır.
- **Post-kuantum iddiasının sınırı:** dayanıklılık ML-KEM-768'in güvenliğine ve
  birleştiricinin doğruluğuna bağlıdır; resmi bir güvenlik kanıtı veya sertifikasyon yoktur.
- **Birlikte çalışabilirlik köprüleri (age v1, OpenPGP):** bu yollar Sable'ın
  konteynerinden ve imzalarından ayrıdır. Klasiktir (kuantum sonrası değil); age
  dosyaları Sable imzası taşımaz. `--verify-key` olmadan `openpgp-decrypt` OpenPGP
  imzalarını doğrulamaz ve bunu bildirir; `--verify-key` veya `openpgp-verify` ile
  gömülü, bağımsız, ayrık veya clearsigned imzaları yalnız açıkça verilen
  sertifikalara karşı doğrular (güven ağı, anahtar sunucusu veya iptal/son kullanma
  politikası yoktur; clearsigned düz metin çıkarımı desteklenmez). `openpgp-sign`
  verilen gizli anahtarla klasik ayrık, clearsigned veya yalnız imzalı imza üretir;
  şifrelemez. `openpgp-encrypt --sign-key` şifrelemeden önce böyle bir imza ekler; alıcı
  doğrulamayı zorunlu kılmak için `--verify-key` kullanmalıdır. İptal/son kullanma
  politikası uygulanmaz. `openpgp-encrypt --symmetric` ve `openpgp-decrypt --symmetric`
  bir mesaj parolası kullanır (SKESK v4 + SEIPD v1, AES-256) ve S2K yinelemeli-tuzlu
  SHA-256'dır; bu KDF bellek-sert değildir ve çevrimdışı parola tahminine karşı Argon2
  sınıfı direnç sunmaz, bu nedenle sınırlayıcı etken mesaj parolasının gücüdür.
  Simetrik mesajlar alıcı sertifikalarıyla karıştırılamaz. OpenPGP imzası Sable gönderen
  imzası değildir. OpenPGP anahtar politikası, akıllı kartlar ve güven yönetilmez. Değiş
  tokuş edilen dosyalar age/OpenPGP'nin üst veri ve güvenlik özelliklerini devralır.
- **TPM mühürlü parola (`tpm-seal`):** parolayı yalnız donanım varlığıyla yerel TPM
  2.0'e mühürler (`AccessPolicy::None`); PIN/biyometrik kullanıcı varlığı veya
  PCR/attestation politikası yoktur, donanım destekli Sable anahtarları yoktur ve aynı
  kullanıcı olarak çalışan kötü amaçlı yazılıma karşı koruma yoktur. Temizlenen/
  değiştirilen TPM veya taşınan dosya açılamaz; mühürlü dosya yedek değildir. Bkz.
  [TPM](TPM.md).
- **Kurtarma paylaşımları (`recovery-split` / `recovery-combine`, v2.6.0):** parolayı
  GF(256) üzerinde Shamir gizli paylaşımıyla 2–32 paylaşıma böler (eşik 2 veya daha
  büyük). Eşiğin altındaki paylaşımlar parola hakkında bilgi vermez; paylaşımlarda
  çevrimdışı tahmine imkân veren parola hash'i veya doğrulayıcı yoktur. Herhangi eşik
  sayıda paylaşım parolayla eşdeğerdir; paylaşım sahiplerine güvenilmeli ve paylaşımlar
  birbirinden ve `.sdrk` dosyasından ayrı saklanmalıdır. Bozuk veya kötü niyetli bir
  paylaşım yanlış parola üretir ve yalnız yeniden oluşturulan parola `.sdrk` dosyasını
  açamadığında tespit edilir; doğrulanabilir paylaşım, paylaşım yenileme/yeniden
  paylaştırma, paylaşım iptali veya hile tespiti yoktur. Parolayı `passwd` ile değiştirmek
  mevcut paylaşımları geçersiz kılar. Kurtarma yine de `.sdrk` dosyasını gerektirir; bu
  bir kurtarma servisi veya escrow değildir ve depo içi GF(256) kodunun bağımsız denetimi
  veya yan kanal iddiası yoktur. Bkz. [RECOVERY](RECOVERY.md).
- **Biçim kararlılığı, uyumluluk, FIPS 140-3, Common Criteria, ACVP ve bağımsız denetim.**

## 6. Yanlış kullanım ve operasyonel tehditler

| Yanlış kullanım | Sonuç / önlem |
|---|---|
| Aynı parola dosyasını veya parolayı her yerde kullanmak | Bir sızıntı diğer anahtarları da etkiler. Ayrı, güçlü parolalar kullanın. |
| Gizli anahtarı yedeklememek | Parola veya dosya kaybı = veri kaybı; kurtarma servisi yoktur. Çevrimdışı eşikli paylaşımlar unutulan parolayı yalnız `.sdrk` dosyası ve en az eşik sayıda paylaşımla kurtarır. |
| Açık anahtar parmak izini doğrulamamak | Anahtar değiştirme saldırısı (T14). |
| Parolayı komut satırı argümanı olarak vermek | Süreç listesinde görünür. CLI parolayı argüman olarak kabul etmez; dosya veya etkileşimli okuma kullanın. |
| Aynı çıktı dosyasının üzerine `--force` ile yazmak | Önceki içerik kaybolur. |
| Düz metni şifreledikten sonra silmemek | Şifreli dosya kadar düz metin de korunmalıdır; güvenli silme garanti edilemez. |
| Bozuk `ml-kem`/RustCrypto kütüphanesine güvenmek | Upstream denetlenmemiş; bağımsız inceleme yol haritasında. |

## 7. Güvenlik iddiaları ve iddia edilmeyenler

**İddia (koşullu):** Varsayımlar sağlandığında, bir saldırgan alıcının gizli anahtarına
ve parolasına erişemeden, hem X25519 hem ML-KEM-768 güvenli olduğu sürece konteynerin
içeriğini okuyamaz; bütünlük ihlalleri AEAD doğrulamasıyla reddedilir. Ayrıca v2 imzalı
bir konteynerde ve gönderenin imza açık anahtarı güvenilir biçimde sabitlenmişse,
gönderenin gizli imza anahtarları olmadan başlık, içerik veya footer değiştirilirse
Ed25519 veya ML-DSA-65 doğrulaması başarısız olur (en az biri güvenliyse).

**İddia edilmeyenler:** üretim güvenliği, bağımsız denetim, biçimsel kanıt, yan kanal
direnci, PKI/anahtar sahipliği, inkâr edilemezlik, meta veri gizliliği, ileriye dönük gizlilik,
FIPS 140-3/ACVP uyumu, anahtar yönetimi çözümü.

## 8. Açık sorular ve sonraki inceleme

1. Hibrit KEM birleştiricisi (HKDF IKM sırası, `salt=file_id`, bilinen açık anahtarların
   eklenmesi) için bağımsız kriptograflardan görüş alınması.
2. Kapsamlı sabit zamanlılık/yan kanal ölçümleri; mevcut altı `dudect` probu (v1.1+)
   keşifsel yerel çalıştırmalardır, sabit zamanlılık kanıtı değildir.
3. Kısa ömürlü tamponlar için en iyi çaba bellek kilitleme eklendi; uzun ömürlü anahtar
   nesneleri, DPAPI/TPM/HSM ve daha derin Windows ACL kapsamının gözden geçirilmesi sürüyor.
4. AAD/başlık biçiminin resmi güvenlik analizi ve kapsamlı fuzzing; `inspect`,
   `decrypt`, `public_keys`, `identity` hedefleri var, kapsamlı kampanya yok.
5. ACVP/KAT vektörleri; ML-DSA + Ed25519 hibrit imza kurgusunun bağımsız incelemesi,
   imza biçimi ve `--from` kullanımı için kullanılabilirlik incelemesi.
6. 2030/2035 NIST geçiş takvimi (IR 8547) doğrultusunda sürüm ve çeviklik planı.
7. **v1.2 sertleştirme notu:** parola teyit ve `--from` karşılaştırmaları artık sabit
   zamanlı, `--passphrase-file` izinleri Unix'te denetleniyor ve Windows'ta DACL
   denetimi yapılıyor (Everyone/Authenticated Users/Users/Guests erişimi reddedilir),
   `.sdrk` yazımı ve encrypt/decrypt geçici dosyaları Windows'ta owner+SYSTEM'e
   kısıtlanıyor (en iyi çaba), ML-DSA-65 imzalama hedged (FIPS 204 varsayılanı),
   `decrypt_checked` kütüphane API'si düz metin yazmadan önce imzayı doğruluyor,
   `--force` yedek adları rastgele, `decrypt --json`/`--require-signature` mevcut,
   imzasız `encrypt` uyarı veriyor ve `keygen`, OWASP eşiğinin altındaki Argon2
   parametreleri için uyarıyor. Bunlar belirli sızıntı vektörlerini azaltır; bir yan
   kanal denetimi veya eksiksizlik iddiası değildir.
