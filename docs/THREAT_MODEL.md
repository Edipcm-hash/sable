# Sable Tehdit Modeli — v0.1.0

> Durum: MVP, bağımsız denetim yok. Bu belge bir güvenlik kanıtı değil; tasarım
> varsayımlarını ve bilinen boşlukları görünür kılmak içindir.

## 1. Kapsam ve korunan varlıklar

Kapsam: Sable ile bir dosyanın alıcı(lar)ın açık anahtarına şifrelenmesi, konteynerin
saklanması/taşınması ve alıcının gizli anahtarıyla çözülmesi.

| Varlık | Önemi |
|---|---|
| Düz metin içeriği | Gizlilik hedefi |
| İçerik anahtarı (CEK), KEK, paylaşılan sırlar | Gizlilik; açığa çıkarsa dosya açılır |
| Gizli kimlik (X25519 + ML-KEM-768 gizli anahtarları) | Alıcı kimliği; açığa çıkarsa geçmiş ve gelecek dosyalar açılır |
| Kimlik dosyası parolası | Gizli anahtarın çevrimdışı koruması |
| Açık anahtar bütünlüğü | Alıcıyı ve dosyanın hedefini doğrulamak |
| Meta veri: dosya boyutu, alıcı sayısı/kimlikleri, file_id | Gizlilik (v0.1'de korunmuyor) |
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
   `ml-kem 0.2.3` ile, X25519 `x25519-dalek 2.0.1` ile, AES-256-GCM `aes-gcm 0.10.3` ile,
   Argon2id `argon2 0.5.3` ile gelir. Bu kütüphaneler bağımsız olarak denetlenmemiş
   olabilir; `ml-kem` README'si açıkça bağımsız denetim olmadığını söyler.
6. **ML-KEM-768 güvenlidir** (FIPS 203, NIST kategorisi 3) ve **X25519 en azından klasik
   varsayımlar altında** güvenlidir. Hibrit birleştiricimiz bağımsız kriptografik
   inceleme görmemiştir.
7. **İkili/uygulama bütünlüğü**: kullanıcı doğru `sable` ikilisini ve doğru kaynak
   deposunu çalıştırır; tedarik zinciri saldırısı yoktur.

## 3. Aktörler ve yetenekler

| Aktör | Yetenek |
|---|---|
| **A1 — Pasif kayıtçı** | Konteyneri yakalar/saklar; trafiği veya dosyayı sonradan okuma umuduyla toplar. Bugün çözemese de "şimdi topla, sonra çöz" (harvest-now-decrypt-later) yapar. |
| **A2 — Aktif kurcalayan** | Konteyneri değiştirebilir: başlık alanları, alıcı girdileri, şifreli metin, parça sırası, uzunluk, kesme/ekleme. |
| **A3 — Kuantum yetenekli saldırgan** | Yeterince büyük kuantum bilgisayarıyla Shor'u çalıştırabilir; RSA/ECC/DH'yı kırar. Grover ile simetrik kaba kuvveti karekök hızlandırır. |
| **A4 — Kötü niyetli alıcı** | Dosyayı geçerli biçimde açabilen bir alıcı; düz metni ve CEK'yi bilir, yeniden şifreleyebilir. |
| **A5 — Yerel saldırgan** | Aynı makinede dosya sistemi/bellek erişimi, süreç izleme, yedek/geçici dosya okuma, parola dosyasını ele geçirme. |
| **A6 — Tedarik zinciri saldırganı** | Derleme araçları, bağımlılıklar veya dağıtılan ikiliyi değiştirme. |

## 4. Tehditler, karşı önlemler, artık risk

| # | Tehdit | v0.1 önlemi | Artık risk / not |
|---|---|---|---|
| T1 | **Harvest-now-decrypt-later:** bugün kaydedilen dosyanın gelecekte kuantum bilgisayarla açılması | Alıcı başına ML-KEM-768 + X25519 hibrit KEM. CEK 256 bit rasgele; AES-256-GCM. | ML-KEM-768'in kırılması veya hibrit birleştiricinin kusuru gerekir. Anahtar gizliliği korunmalıdır. |
| T2 | Klasik ECC'nin (X25519) kırılması | Aynı CEK, ML-KEM paylaşılan sırrıyla da sarılır; iki sır HKDF'ye birlikte girer. | En az bir bileşen güvenli olmalı. Birleştirici kanıtlanmış standardımız değil; inceleme gerekli. |
| T3 | Başlık/sarma alanlarının değiştirilmesi (alıcı, param., file_id, nonce, geçici anahtar) | Sarma AAD'si bütün alıcı önekini, içerik AAD'si tüm başlığı kapsar. AEAD etiketi doğrulanmadan açma yok. | Geçerli yapıdaki değişiklikler AEAD tarafından `Authentication` ile reddedilir; yapısal ihlaller (sihir, sürüm, uzunluk, ayrılmış alan) `Format`/`Unsupported` hatası verir. Yanlış alıcı/anahtar da genel `Authentication` hatası verir. |
| T4 | Parçaların yeniden sıralanması/tekrarlanması/karıştırılması | Sayaç her parçada artar; sayaç hem nonce'ta hem AAD'de; başlık ve son bayrağı AAD'de. | Sayaç 2³²'de taşarsa hata (pratikte ulaşılamaz). |
| T5 | Kesme, son parçayı gizleme veya sona veri ekleme | "Son parça" bayrağı AEAD AAD'sindedir; son bayraktan sonra EOF zorunludur; son olmayan parça tam 64 KiB olmalıdır. | Düz metin boyutu parça sayısıyla sızar (kapsam dışı). |
| T6 | Nonce tekrarı | Dosya başına taze rastgele CEK; nonce = 8 B rastgele önek + 4 B tekil sayaç; sarma nonce'u her alıcıda rastgele ve KEK taze. | CEK veya KEK ele geçerse o dosyanın/alanın gizliliği gider. Rastgelelik kaynağı arızası varsayım dışı. |
| T7 | Hatalı alıcı/etiket için ayrıntılı hata sızdırma (oracle) | Kimlik doğrulama hataları tek tip `Authentication`; alıcı yoksa da aynı hata. | Zamanlama farkları ölçülmedi (yan kanal incelemesi yok). Biçim hataları ile AEAD hatası ayrıdır; biçim doğrulaması saldırganın bildiği veriyle ilgilidir. |
| T8 | Gizli anahtar dosyasının çevrimdışı parola tahmini | Argon2id (varsayılan 19 MiB, t=2, p=1) + rastgele 16 B tuz; AES-256-GCM. | Zayıf parola kırılabilir; varsayılan maliyet güçlü parola varsayar. Bellek sertleştirmesi yok. |
| T9 | Bellekte kalan gizli malzeme | `zeroize`: gizli anahtar, paylaşılan sırlar, CEK, parola tamponları; `StaticSecret`/`ml-kem` zeroize özellikleri. | Kopyalar, derleyici optimizasyonları, swap/hibernation, çekirdek dump'ları ve soğuk bellek saldırıları tamamen kapsanmaz. `mlock` yok. |
| T10 | Başarısız/bozuk çözümde kısmi düz metin yayımlama | CLI çıktıyı geçici dosyaya yazar, hata olursa siler; başarıda hedefe taşır. Kütüphane belgesi kısmi çıktı uyarısı verir. | Kütüphaneyi doğrudan kullanan çağıran bu kurala uymazsa kısmi düz metin yazılmış olur. |
| T11 | Girdinin veya anahtarın yanlışlıkla üzerine yazılması | Girdi==çıktı ve anahtar==çıktı kontrolleri; mevcut çıktı için varsayılan hayır, `--force` gerekir; `keygen` mevcut dosyanın üzerine yazmaz. | Yol karşılaştırması canonicalize/absolute ile yapılır; hardlink, yarış durumu (TOCTOU) ve sembolik bağlantı saldırıları tam olarak ele alınmadı. |
| T12 | Sürüm/suite düşürme (downgrade) | Sürüm ve suite aynı başlıkta izlenir; bilinmeyen değerler reddedilir; sabit v1. | Gelecekte çeviklik eklenirken downgrade koruması yeniden değerlendirilmeli. Algoritma seçimi başlıkta değil, sabit suite'tedir. |
| T13 | Kötü niyetli başlıkla bellek/CPU tüketimi | Alıcı sayısı ≤ 1024; parça uzunluğu ≤ 65552; Argon2id parametreleri sınırlı (m ≤ 256 MiB). | 1024 alıcıya kadar başlık ~1.2 MB; kabul edilebilir. Çok büyük dosya gövdesi doğal olarak işlenir. Hizmet engelleme (DoS) kapsam dışıdır. |
| T14 | Yanlış açık anahtarın kullanılması (key substitution) | Alıcı kimliği ve tam SHA-256 parmak izi gösterilir; kullanıcıdan doğrulaması istenir. | Doğrulama yapılmazsa saldırgan kendi açık anahtarını alıcı gibi verebilir. Sable PKI sağlamaz. |
| T15 | Tedarik zinciri / kütüphane kusuru | `Cargo.lock` pinleri; `#![forbid(unsafe_code)]`; saf Rust kripto kütüphaneleri. | Bağımsız denetim, SBOM/`cargo audit`, tekrarlanabilir derleme ve imzalı sürüm yok. Bu makinedeki derleme için yerel araç zinciri kullanılıyor. |

## 5. Kapsam dışı (v0.1.0'da korunmuyor)

- **Gönderen kimlik doğrulaması ve inkâr edilemezlik.** İmza yoktur. Alıcının açık
  anahtarını bilen herkes alıcının çözebileceği dosya üretebilir; dosyanın kaynağı veya
  bütünlüğü gönderen açısından kanıtlanmaz. (Hedef: hibrit Ed25519 + ML-DSA imza.)
- **Meta veri gizliliği.** Dosya boyutu, alıcı sayısı ve `recipient_id` değerleri açıktır;
  dosya adı konteynerde yoktur ama dış ortamda görülebilir. Dolgu/padding yoktur.
- **İleriye dönük gizlilik (forward secrecy) ve post-compromise security.** Alıcının
  uzun vadeli gizli anahtarı sonradan ele geçirilirse, daha önce kaydedilmiş konteynerler
  çözülebilir (KEM alıcının statik anahtarına yapılır). X25519 geçici olsa da ML-KEM
  paylaşılan sırrı alıcının uzun vadeli `dk`'sıyla açılır.
- **Uç nokta güvenliği:** kötü amaçlı yazılım, root/admin, tuş kaydedici, ekran görüntüsü,
  bellek dump'ı, swap/hibernation, güvenli olmayan geçici klasörler.
- **Anahtar yönetimi ve politika:** HSM/TPM, smart card, anahtar rotasyonu, iptal, kurtarma,
  kurumsal politika, çok kullanıcılı yetkilendirme, denetim günlüğü, yedekleme.
- **Yan kanal ve fiziksel saldırılar:** ölçülmüş sabit zamanlılık iddiası yok; elektromanyetik
  / güç / önbellek saldırıları, hata enjeksiyonu bu sürümde ele alınmamıştır.
- **Post-kuantum iddiasının sınırı:** dayanıklılık ML-KEM-768'in güvenliğine ve
  birleştiricinin doğruluğuna bağlıdır; resmi bir güvenlik kanıtı veya sertifikasyon yoktur.
- **Biçim kararlılığı, uyumluluk, FIPS 140-3, Common Criteria, ACVP ve bağımsız denetim.**

## 6. Yanlış kullanım ve operasyonel tehditler

| Yanlış kullanım | Sonuç / önlem |
|---|---|
| Aynı parola dosyasını veya parolayı her yerde kullanmak | Bir sızıntı diğer anahtarları da etkiler. Ayrı, güçlü parolalar kullanın. |
| Gizli anahtarı yedeklememek | Parola veya dosya kaybı = veri kaybı; kurtarma mekanizması yoktur. |
| Açık anahtar parmak izini doğrulamamak | Anahtar değiştirme saldırısı (T14). |
| Parolayı komut satırı argümanı olarak vermek | Süreç listesinde görünür. CLI parolayı argüman olarak kabul etmez; dosya veya etkileşimli okuma kullanın. |
| Aynı çıktı dosyasının üzerine `--force` ile yazmak | Önceki içerik kaybolur. |
| Düz metni şifreledikten sonra silmemek | Şifreli dosya kadar düz metin de korunmalıdır; güvenli silme garanti edilemez. |
| Bozuk `ml-kem`/RustCrypto kütüphanesine güvenmek | Upstream denetlenmemiş; bağımsız inceleme yol haritasında. |

## 7. Güvenlik iddiaları ve iddia edilmeyenler

**İddia (koşullu):** Varsayımlar sağlandığında, bir saldırgan alıcının gizli anahtarına
ve parolasına erişemeden, hem X25519 hem ML-KEM-768 güvenli olduğu sürece konteynerin
içeriğini okuyamaz; bütünlük ihlalleri AEAD doğrulamasıyla reddedilir.

**İddia edilmeyenler:** üretim güvenliği, bağımsız denetim, biçimsel kanıt, yan kanal
direnci, gönderen kimlik doğrulaması, meta veri gizliliği, ileriye dönük gizlilik,
FIPS 140-3/ACVP uyumu, anahtar yönetimi çözümü.

## 8. Açık sorular ve sonraki inceleme

1. Hibrit KEM birleştiricisi (HKDF IKM sırası, `salt=file_id`, bilinen açık anahtarların
   eklenmesi) için bağımsız kriptograflardan görüş alınması.
2. Sabit zamanlılık/yan kanal ölçümleri (`dudect`, derlenmiş ikili üzerinde).
3. Bellek kilitleme, Windows ACL/DPAPI/TPM ve Unix izinlerinin gözden geçirilmesi.
4. AAD/başlık biçiminin resmi güvenlik analizi ve fuzzing (cargo-fuzz).
5. ACVP/KAT vektörleri; ML-DSA gelince imza ve hibrit imza tasarımı.
6. 2030/2035 NIST geçiş takvimi (IR 8547) doğrultusunda sürüm ve çeviklik planı.
