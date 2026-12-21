# Güvenlik Politikası — Sable

> **Türkçe** | [English](SECURITY.en.md)

## Desteklenen sürümler

Sable **vB-0.9 Beta (Johnny Bravo) bir BETA/sürüm adayıdır** ve bağımsız denetimden geçmemiştir. Üretim kullanımı için
desteklenen bir sürüm yoktur. Yalnızca en son beta geliştirme sürümü için güvenlik
düzeltmeleri yapılır; bu bir üretim SLA'sı değildir.

## Güvenlik açığı bildirimi

Bu depo özel/erken aşama bir projedir. Bir güvenlik açığı bulduysanız lütfen:

- genel bir issue/PR açmayın;
- proje sahibiyle özel bir iletişim kanalından paylaşın (proje sahibi bir güvenlik
  adresi/kanalı yayımladıysa onu kullanın).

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
  (`tests/acvp.rs`), deterministik sağlamlık testleri ve fuzz hedefleri vardır; resmi
  tam ACVP doğrulaması, kapsamlı fuzzing kampanyası ve kapsamlı yan kanal ölçümü yoktur.
- Bellek kilitleme yalnızca kısa ömürlü düz metin parçası ve kimlik sırrı
  serileştirme tamponlarında, en iyi çaba düzeyindedir; işletim sistemi kilidi
  reddederse tampon yine sıfırlanır ama kilitlenmez. Uzun ömürlü anahtar nesneleri,
  çekirdek dump'ları, hibernation ve soğuk bellek saldırıları kapsam dışıdır.
  CEK/KEK, paylaşılan sırlar, geçici anahtarlar, parola tamponları ve Argon2id belleği
  `zeroize` edilir ama kilitlenmez.
  `examples/timing_probe.rs` keşifsel bir DudeCT probudur; sabit zamanlılık kanıtı
  veya tam yan kanal ölçümü değildir.
- Kullanılan kütüphanelerin bağımsız denetimi garanti edilmez; `ml-kem` ve `ml-dsa`
  crate'lerinin README'leri bağımsız denetim olmadığını belirtir.
- Biçim v1/v2 ve kimlik v1/v2 deneysel beta amaçlıdır; 1.0 öncesi kararlılık sözü
  verilmez. SL-128, ayrı Sable Lab deposunda deneysel araştırmadır.

## Sorumlu açıklama

Bir açık doğrulandıktan sonra düzeltme yayımlanana kadar ayrıntıların gizli tutulmasını,
düzeltme sonrası kısa bir etki açıklaması yapılmasını amaçlıyoruz. Proje bir yayın
açıklama takvimi veya hata ödülü programı taahhüt etmez.
