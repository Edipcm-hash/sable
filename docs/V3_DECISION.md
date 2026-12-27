# v3 kararı

> **Türkçe** | [English](V3_DECISION.en.md)

**Tarih:** 27 Aralık 2026
**Sürüm:** v1.9 (Speedy — Doğrulama ve Prototip Sürümü)
**Karar:** Biçim v3 bu aşamada uygulanmayacak. v1/v2 dondurulmuş kalıyor.
**Yeniden inceleme:** bağımsız değerlendirme veya yeterli dış kullanıcı talebi olduğunda.

Sable v1.9 ile v1 ve v2 tel biçimleri değişmedi. v3 için konuşulan şu başlıklar
uygulanmadı: metadata gizliliği (dosya adı, alıcı kimlikleri), key commitment, çok
faktörlü alıcı, geri oynatma/tazelik, ileri gizlilik, algoritma çevikliği ve age 1.4
ya da OpenPGP/RFC 9980 ile doğrudan köprü.

## Neden şimdi değil?

Bağımsız test/denetim bu dönemin kapsamı dışındaydı. Yeni bir şifreli zarf, metadata
gizliliği veya key commitment gibi güvenlik iddiası taşıyan değişiklikler bağımsız
değerlendirme olmadan yayımlanmamalı. Ayrıca v3 tek başına bir sürüm değil; yeni
spesifikasyon, KAT vektörleri, v1/v2 çift-okuma, göç ve geri alma planı, tehdit modeli
ve biçim incelemesi gerektiriyor. Bunlar bu dönemde tamamlanmadı.

Dış kullanıcılardan metadata gizliliği veya key commitment için somut bir talep de
gelmedi. Öncelik, v1/v2'nin okunabilirliği, testler, güncel bağımlılıklar ve imzalı
dosya teslimi akışının gerçek kullanımda işe yaramasıydı. age/OpenPGP köprüsü ise
v3'ten bağımsız bir entegrasyon işi; v1.5'teki [INTEROP](INTEROP.md) notunda ayrı
tutuldu.

## Ne değişmedi?

v1/v2 konteyner ve kimlik biçimleri, CLI JSON sözleşmesi, `doctor`, `quickstart`,
`trust`, `--trusted`, `verify`, `decrypt` ve `inspect` davranışları aynı. Sürüm etiketi
`Format-Frozen, Unaudited`; bağımsız denetim veya dış test yok. Bu nedenle
"denetlenmiş", "üretime hazır" veya "FIPS uyumlu" demiyoruz.

## Hangi durumda yeniden açılır?

- Fonlanmış ve yayınlanabilir kapsamı olan bağımsız değerlendirme/denetim
- En az üç dış kullanıcıdan somut metadata gizliliği, key commitment veya
  geri oynatma talebi
- age/OpenPGP köprüsünü zorunlu kılan bir entegrasyon sözleşmesi
- Yeni bir standart veya regülasyon gereksinimi
- v1/v2 ile ilgili kabul edilemez bir kriptografik bulgu (acil düzeltme ayrı değerlendirilir)

Yeniden açılırsa ilk adım yeni bir tasarım belgesi, tehdit modeli, KAT vektörleri ve
göç planı olur. Doğrudan kod yazılmaz.

## Sonrası

v1.6 sonrası proje bakım modunda; v1.7 ilk bakım, v1.8 bağımlılık geçişi, v1.9 ise
doğrulama/prototip sürümüdür. Öncelik bağımlılık ve güvenlik düzeltmeleri, belge
düzeltmeleri, hata bildirimleri. age-plugin, OpenPGP/RFC 9980 köprüsü, KMS/HSM, GUI,
donanım anahtarı veya bağımsız değerlendirme istenirse ayrı iş olarak ele alınır.
Bu kararın istisnası yeni bir karar kaydıyla yapılır.

Kaynaklar: [ROADMAP_NEXT](ROADMAP_NEXT.md), [INTEROP](INTEROP.md),
[BENCHMARK](BENCHMARK.md), [v1.9 sürüm notları](../release-notes/RELEASE_NOTES_v1.9.md).
