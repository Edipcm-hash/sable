# v3 karar kaydı — Beast Boy / v1.6 Decision Release

> **Türkçe** | [English](V3_DECISION.en.md)

**Tarih:** 27 Aralık 2026
**Sürüm:** v1.6 Format-Frozen, Unaudited (Beast Boy — Decision Release)
**Karar:** **Biçim v3 bu ufukta uygulanmayacak; v1/v2 dondurulmuş kalacak.**
**İnceleme tetikleyicisi:** bağımsız değerlendirme veya yeterli dış kullanıcı talebi.

## 1. Karar özeti

Sable v1.6 itibarıyla **v1 ve v2 tel biçimleri değişmeden** kalır. Aşağıdaki v3
adayları bu ufukta **uygulanmadı**:

- İsteğe bağlı metadata gizliliği (dosya adı, alıcı kimlikleri)
- Anahtar bağlılığı (key commitment) ve bağlam bağlama
- Çok faktörlü alıcı (parola + anahtar) ve kurumsal onay akışı
- Geri oynatma/tazelik ve ileri gizlilik
- Algoritma çevikliği / yeni primitif profili
- age 1.4 veya OpenPGP/RFC 9980 ile doğrudan köprü

Bu, "bu özellikler gereksiz" demek değildir. Kararın gerekçesi ve yeniden açılma
koşulları aşağıdadır.

## 2. Gerekçe

1. **Bağımsız test/denetim bu ufkun dışında.** Yeni bir şifreli zarf, metadata
   gizliliği veya key commitment gibi güvenlik iddiası taşıyan değişiklikler
   bağımsız değerlendirme olmadan yayımlanmamalıdır. v1.6'da bu değerlendirme yoktur;
   bu nedenle biçim yüzeyi büyütülmez.
2. **Biçim değişikliği tek başına bir sürüm değildir.** v3; yeni spesifikasyon, KAT
   vektörleri, v1/v2 çift-okuma, göç/geri alma planı, tehdit modeli ve bağımsız biçim
   incelemesi gerektirir. Bunlar bu ufukta tamamlanmadı.
3. **Kullanıcı ihtiyacı henüz doğrulanmadı.** Metadata gizliliği veya key commitment
   için somut dış talep/geri bildirim yok. Önce "imzalı teslim" ve güven deposu
   akışının gerçek kullanımda değer üretmesi gerekir.
4. **Bakım ve güvenlik önceliği.** v1/v2'nin okunabilirliği, testler, güncel
   bağımlılıklar ve kullanım kolaylığı, yeni bir zarf denemesinden daha yüksek
   önceliklidir.
5. **Birlikte çalışabilirlik ayrı bir karardır.** age/OpenPGP köprüsü v3'ten bağımsız
   bir entegrasyon işidir; v1.5 INTEROP notu bu işi ayrı tutar ve resmi test vektörleri
   olmadan uyumluluk iddiası yapılmaz.

## 3. Ne değişmiyor

- v1/v2 konteyner biçimi, v1/v2 kimlik biçimi, CLI JSON sözleşmesi dondurulmuş kalır.
- `doctor`, `quickstart`, `trust`, `--trusted`, `verify`, `decrypt` ve `inspect`
  davranışları v1.4/v1.5'teki gibidir.
- Sürüm etiketi `Format-Frozen, Unaudited`; bağımsız denetim/dış test yoktur.
- Bağımsız test olmadan "denetlenmiş", "üretime hazır" veya "FIPS uyumlu" denmez.

## 4. Yeniden açılma koşulları

v3 araştırması şu koşullardan en az biri gerçekleşirse yeniden açılır:

- Fonlanmış bağımsız değerlendirme/denetim ve yayınlanabilir kapsam
- En az 3 dış kullanıcıdan somut metadata gizliliği/key commitment/geri oynatma talebi
- age/OpenPGP köprüsünü zorunlu kılan bir entegrasyon veya kullanıcı sözleşmesi
- Yeni bir standart/regülasyon gereksinimi
- Kriptografik incelemede v1/v2 ile ilgili kabul edilemez bir bulgu (acil düzeltme
  yolu ayrı değerlendirilir)

Yeniden açıldığında ilk adım yeni bir tasarım belgesi + tehdit modeli + KAT vektörleri
+ göç planıdır; doğrudan kod yazılmaz.

## 5. Sonraki ufuk

- v1.6 sonrası: **bakım modu** — bağımlılık/güvenlik düzeltmeleri, dokümantasyon,
  yaşanabilirlik ve topluluk geri bildirimi.
- İstenirse ayrı iş: age-plugin PoC, OpenPGP/RFC 9980 köprüsü, KMS/HSM, GUI, donanım
  anahtarı, bağımsız değerlendirme.
- v3 kararı bu belgeyle kayda geçer; istisna yeni bir karar kaydıyla yapılır.

## 6. Kaynaklar

- [ROADMAP_NEXT.md](ROADMAP_NEXT.md) / [English](ROADMAP_NEXT.en.md)
- [INTEROP.md](INTEROP.md) / [English](INTEROP.en.md)
- [BENCHMARK.md](BENCHMARK.md) / [English](BENCHMARK.en.md)
- [v1.6 sürüm notları](../release-notes/RELEASE_NOTES_v1.6.md) / [English](../release-notes/RELEASE_NOTES_v1.6.en.md)
