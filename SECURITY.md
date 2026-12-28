# Güvenlik Politikası — Sable

> **Türkçe** | [English](SECURITY.en.md)

## Desteklenen sürümler

| Sürüm | Durum |
|---|---|
| v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü) | En son sürüm; güvenlik düzeltmeleri yalnızca bu sürüm için yapılır |
| Önceki sürümler (v0.1–v2.5.0) | Tarihsel, desteklenmez; bkz. [durum sürüm geçmişi](docs/STATUS.md#sürüm-geçmişi) |

Sable **v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü)** güncel sürümdür. SSH Ed25519 alıcıları, age v1 köprüsü ve OpenPGP köprüsü klasik kriptografi kullanır (ML-KEM yok; age ve OpenPGP dosyalarında Sable imzası yok) ve gizlilik açısından kuantum sonrası değildir; Sable alıcıları ve gönderen imzaları hibrit kalır. OpenPGP imzalama, imzalı+şifreli mesajlar, parola tabanlı (simetrik) mesajlar ve imza doğrulaması açıkça verilen anahtarlarla veya bir mesaj parolasıyla klasik OpenPGP kriptografisi kullanır; doğrulama yalnız açık sertifikalara dayanır (güven ağı, iptal veya son kullanma politikası yok). Parola tabanlı OpenPGP mesajları AES-256'yı yinelemeli-tuzlu SHA-256 S2K ile kullanır; bu bellek-sert değildir, mesaj parolası güçlü olmalıdır. Kimlik parolası için çevrimdışı N-of-K eşikli kurtarma paylaşımları (`recovery-split` / `recovery-combine`) v2.6.0'da eklendi; GF(256) üzerinde Shamir gizli paylaşımı kullanır, paylaşımlarda parola doğrulayıcı yoktur ve parola ancak `.sdrk` dosyasıyla birlikte kurtarılır. İsteğe bağlı TPM mühürlü parola, bir parolayı yerel TPM 2.0 ile bekleyişte korur (yalnız donanım varlığı; PIN/biyometrik/PCR politikası yok) ve donanım destekli Sable anahtarı değildir. v1.0–v1.9'un Format-Frozen etiketi kaldırıldı; proje Experimental etiketi taşırken biçimler değişebilir. Dışarıdan test edilmemiş ve bağımsız denetlenmemiştir. Üretim kullanımı için desteklenen bir sürüm
yoktur. Yalnızca en son sürüm için güvenlik düzeltmeleri yapılır; bu bir üretim
SLA'sı değildir.

**Bağımsız denetim durumu:** 28 Aralık 2026'da bağımsız inceleme için başvurular
gönderildi: OTF Security Lab (başvuru `#24991`, inceleme altında), OSTIF intake (erken
aşama olduğu için projeyi şu anda üstlenemeyeceğini bildirdi) ve Anthropic OSS Scanner
kaydı ([PR #1935](https://github.com/anthropics/oss-scanner/pull/1935), kayıt
yapılmadan kapatıldı). Henüz hiçbir denetim veya dış test kabul edilmedi/tamamlanmadı,
tarama yapılmadı, denetim raporu yoktur ve bağımsız denetim ya da dış test iddiası
yoktur. Bkz.
[STATUS](docs/STATUS.md#bağımsız-denetim-durumu-yalnızca-başvuru).

## Güvenlik açığı bildirimi

**Güvenlik iletişimi:** `edipcam0@icloud.com` (proje sorumlusu, Edipcm-hash). Tercih
edilen kanal aşağıdaki GitHub özel güvenlik açığı bildirimidir; e-posta adresi yedek
kanaldır ve OSS Scanner / Security Lab iletişim doğrulaması içindir.

Bu depo **GitHub özel güvenlik açığı bildirimi** kullanır. Bir güvenlik açığı
bulduysanız lütfen:

- genel bir issue/PR açmayın;
- özel olarak
  [github.com/Edipcm-hash/sable/security/advisories/new](https://github.com/Edipcm-hash/sable/security/advisories/new)
  adresinden bildirin;
- bu sayfa kullanılamıyorsa proje sahibiyle özel bir kanaldan iletişime geçin.

Gerçek sırları veya üretim verilerini rapora eklemeyin.

Bildiriminizde mümkünse şunları ekleyin: etkilenen sürüm/commit, saldırı senaryosu,
tekrar adımları veya kavramsal kanıt (PoC), beklenen etki ve varsa önerilen düzeltme.
Hassas verilerinizi veya gerçek gizli anahtarlarınızı PoC'ye koymayın.

Kapsam: bu depodaki Rust kodu ve biçim/tehdit tasarımı. Üçüncü taraf kütüphanelerdeki
(`ml-kem`, `ml-dsa`, `ed25519-dalek`, `x25519-dalek`, `aes-gcm`, `argon2`, `hkdf`,
`sha2`, `getrandom` vb.)
açıklar kendi upstream güvenlik politikalarına tabidir; ilgili kütüphaneye de bildirim
yapılması önerilir.

## Öncelikli bilinen sınırlar

Ayrıntılar için [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md) ve
[docs/ROADMAP.md](docs/ROADMAP.md) belgelerine bakın. Kısaca:

- Gönderen imzası isteğe bağlıdır: v2 `--sign` + Ed25519/ML-DSA-65 hibrit imza vardır;
  v1 imzasız kabul edilir. `--from` veya bant dışı doğrulanmış `.sigpub` olmadan imza
  anahtarının sahibi kanıtlanmaz; PKI, iptal/rotasyon ve imza tazeliği yoktur.
- Meta veri gizliliği, ileriye dönük gizlilik ve uç nokta güvenliği kapsam dışıdır.
- Bağımsız kriptografik/kod incelemesi yoktur. NIST ACVP kısmi vektör testleri
  (`tests/acvp.rs`), deterministik sağlamlık testleri, SMT çerçeveleme kontrolleri ve fuzz
  hedefleri vardır; resmi tam ACVP doğrulaması, kapsam kanıtı veya kapsamlı yan kanal
  ölçümü/maskeleme yoktur.
- Bellek kilitleme en iyi çaba düzeyindedir: `LockedBuffer` kısa ömürlü düz metin parçası
  ve kimlik sırrı serileştirmesini; `LockedKey` CEK/KEK, `shared_x`, `shared_ml` ve HKDF
  IKM tamponunu kapsar. OS kilidi reddederse tampon yine sıfırlanır. Uzun ömürlü anahtar
  nesneleri, çekirdek dump'ları, hibernation ve soğuk bellek saldırıları kapsam dışıdır.
  Argon2id çalışma blokları çağıranın sahipliğindedir ve başarı/hata yolunda temizlenir;
  AES tur anahtarları, SHA-256/SHA-512 çekirdekleri, HMAC/HKDF durumu ve GHASH/Polyval
  durumu bağımlılıkların `zeroize` özellikleriyle sıfırlanır. x86/x86_64 GHASH/Polyval
  arka uçları drop'ta sıfırlar; upstream aarch64 PMULL arka ucu bunu henüz uygulamaz, bu
  nedenle taşınabilir aarch64 garantisi verilmez. Bu sahiplenilen nesneler dışındaki OS,
  allocator, derleyici ve bağımlılık kopyaları için silinme garantisi verilmez.
  `examples/timing_probe.rs` keşifsel DudeCT problarıdır; sabit zamanlılık kanıtı veya
  tam yan kanal ölçümü değildir; maskeleme/DPA dayanıklılığı uygulanmamıştır.
- Kullanılan kütüphanelerin bağımsız denetimi garanti edilmez; `ml-kem` ve `ml-dsa`
  crate'lerinin README'leri bağımsız denetim olmadığını belirtir.
- Biçim v1/v2, kimlik v1/v2 ve mevcut CLI JSON alan kümeleri v1.0'dan beri uyumlu
  tutulmuştur ve v2.6.0'da okunabilir kalır. Proje Beta / Experimental olduğu sürece bu
  bir uyumluluk hedefidir; garanti, güvenlik veya üretim uygunluğu iddiası değildir.
  SL-128, ayrı Sable Lab deposunda deneysel araştırmadır.
- Windows ACL sertleştirmesi kısmidir: `--passphrase-file` DACL denetimi ve `.sdrk`/
  geçici dosya kısıtlaması Windows'ta uygulanır (en iyi çaba); isteğe bağlı TPM 2.0
  mühürlü parola bir parola dosyasını yerel TPM ile korur; ancak KMS/HSM entegrasyonu,
  donanım destekli Sable anahtarı, PIN/biyometrik/PCR politikası ve ssh-agent
  entegrasyonu yoktur.

## Sorumlu açıklama

Bir açık doğrulandıktan sonra düzeltme yayımlanana kadar ayrıntıların gizli tutulmasını,
düzeltme sonrası kısa bir etki açıklaması yapılmasını amaçlıyoruz. Proje bir yayın
açıklama takvimi veya hata ödülü programı taahhüt etmez.
