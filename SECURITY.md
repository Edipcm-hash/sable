# Güvenlik Politikası — Sable

> **Türkçe** | [English](SECURITY.en.md)

## Desteklenen sürümler

| Sürüm | Durum |
|---|---|
| v2.3.0 Beta / Experimental (Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü) | En son sürüm; güvenlik düzeltmeleri yalnızca bu sürüm için yapılır |
| v2.2.0 Beta / Experimental (Nightwing — Paralel Akış ve age Köprüsü Sürümü) | Önceki sürüm; tarihsel Beta / Experimental etiketi |
| v2.1.1 Beta / Experimental (Bumblebee — Windows ARM64 ve bağımlılık tazeleme) | Önceki sürüm; tarihsel Beta / Experimental etiketi |
| v2.1.0 Beta / Experimental (Bumblebee — SSH Klasik Alıcı Sürümü) | Önceki sürüm; tarihsel Beta / Experimental etiketi |
| v2.0.1 Beta / Experimental (Terra — ASCII Armor düzeltmesi) | Önceki sürüm; tarihsel Beta / Experimental etiketi |
| v2.0.0 Beta / Experimental (Terra — Dağıtım ve ASCII Armor Sürümü) | Önceki sürüm; tarihsel Beta / Experimental etiketi |
| v1.9 Format-Frozen, Unaudited (Speedy — Doğrulama ve Prototip Sürümü) | Önceki sürüm; tarihsel Format-Frozen etiketi |
| v1.8 Format-Frozen, Unaudited (Kid Flash — Bağımlılık Geçişi) | Önceki sürüm; dondurulmuş biçim/API'ler korunur |
| v1.7 Format-Frozen, Unaudited (Aqualad — Bakım Sürümü) | Önceki sürüm; dondurulmuş biçim/API'ler korunur |
| v1.6 Format-Frozen, Unaudited (Beast Boy — Karar Sürümü) | Önceki sürüm; dondurulmuş biçim/API'ler korunur |
| v1.5 Format-Frozen, Unaudited (Cyborg) | Önceki sürüm; dondurulmuş biçim/API'ler korunur |
| v1.4 Format-Frozen, Unaudited (Starfire) | Önceki sürüm; dondurulmuş biçim/API'ler korunur |
| v1.3 Format-Frozen, Unaudited (Raven) | Önceki sürüm; dondurulmuş biçim/API'ler korunur |
| v1.2 Format-Frozen, Unaudited | Önceki sürüm; dondurulmuş biçim/API'ler korunur |
| v1.1 Stable Untested (Blossom) | Önceki sürüm; dondurulmuş biçim/API'ler korunur |

Sable **v2.3.0 Beta / Experimental (Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü)** güncel sürümdür. SSH Ed25519 alıcıları, age v1 köprüsü ve OpenPGP köprüsü klasik kriptografi kullanır (ML-KEM yok; age ve OpenPGP dosyalarında Sable imzası yok) ve gizlilik açısından kuantum sonrası değildir; Sable alıcıları ve gönderen imzaları hibrit kalır. OpenPGP imza doğrulaması yalnız açık sertifikalara dayanır (güven ağı, iptal veya son kullanma politikası yok). İsteğe bağlı TPM mühürlü parola, bir parolayı yerel TPM 2.0 ile bekleyişte korur (yalnız donanım varlığı; PIN/biyometrik/PCR politikası yok) ve donanım destekli Sable anahtarı değildir. v1.0–v1.9'un Format-Frozen etiketi kaldırıldı; proje Experimental etiketi taşırken biçimler değişebilir. Dışarıdan test edilmemiş ve bağımsız denetlenmemiştir. Üretim kullanımı için desteklenen bir sürüm
yoktur. Yalnızca en son sürüm için güvenlik düzeltmeleri yapılır; bu bir üretim
SLA'sı değildir.

## Güvenlik açığı bildirimi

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
- Biçim v1/v2, kimlik v1/v2 ve CLI JSON sözleşmesi v1.0'dan beri dondurulmuştur ve
  v1.9 Format-Frozen, Unaudited (Speedy — Doğrulama ve Prototip Sürümü)'da korunur; bu bir uyumluluk hedefidir, güvenlik veya üretim
  uygunluğu iddiası değildir. SL-128, ayrı Sable Lab deposunda deneysel araştırmadır.
- Windows ACL sertleştirmesi kısmidir: `--passphrase-file` DACL denetimi ve `.sdrk`/
  geçici dosya kısıtlaması Windows'ta uygulanır (en iyi çaba); isteğe bağlı TPM 2.0
  mühürlü parola bir parola dosyasını yerel TPM ile korur; ancak KMS/HSM entegrasyonu,
  donanım destekli Sable anahtarı, PIN/biyometrik/PCR politikası ve ssh-agent
  entegrasyonu yoktur.

## Sorumlu açıklama

Bir açık doğrulandıktan sonra düzeltme yayımlanana kadar ayrıntıların gizli tutulmasını,
düzeltme sonrası kısa bir etki açıklaması yapılmasını amaçlıyoruz. Proje bir yayın
açıklama takvimi veya hata ödülü programı taahhüt etmez.
