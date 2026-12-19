# Güvenlik Politikası — Sable

## Desteklenen sürümler

Sable **v0.1.0 bir MVP'dir** ve bağımsız denetimden geçmemiştir. Üretim kullanımı için
desteklenen bir sürüm yoktur. Yalnızca en son 0.1.x geliştirme sürümü için güvenlik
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
(`ml-kem`, `x25519-dalek`, `aes-gcm`, `argon2`, `hkdf`, `sha2`, `getrandom` vb.)
açıklar kendi upstream güvenlik politikalarına tabidir; ilgili kütüphaneye de bildirim
yapılması önerilir.

## Öncelikli bilinen sınırlar

Ayrıntılar için [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md) ve
[docs/ROADMAP.md](docs/ROADMAP.md) belgelerine bakın. Kısaca:

- Gönderen kimlik doğrulaması (imza) yoktur.
- Meta veri gizliliği, ileriye dönük gizlilik ve uç nokta güvenliği kapsam dışıdır.
- Bağımsız kriptografik/kod incelemesi, resmi ACVP/KAT, fuzzing ve yan kanal ölçümü
  henüz yapılmamıştır.
- Kullanılan kütüphanelerin bağımsız denetimi garanti edilmez; `ml-kem` crate'inin
  README'si bağımsız denetim olmadığını belirtir.
- Biçim v1 deney amaçlıdır; 1.0 öncesi kararlılık sözü verilmez.

## Sorumlu açıklama

Bir açık doğrulandıktan sonra düzeltme yayımlanana kadar ayrıntıların gizli tutulmasını,
düzeltme sonrası kısa bir etki açıklaması yapılmasını amaçlıyoruz. Proje bir yayın
açıklama takvimi veya hata ödülü programı taahhüt etmez.
