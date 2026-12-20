# GFN Literatürü ve SL-128 v0.1 İçin Uygulanabilirlik Notu

> **Türkçe** | [English](gfn.en.md)

## 1. Kısa özet

SL-128 v0.1, dört eşit dallı, döngüsel sola kaydırmalı Tip-2 GFN'dir. Kaynaklar bu sınıfın bilinen ve 4 dal için optimal difüzyona sahip olduğunu doğruluyor: tam kelime difüzyonu 4 tur, yani 32 turda 8 çevrimdir; bu bir güvenlik kanıtı değildir. Andığınız IACR duyurusu gerçektir, fakat **27 Temmuz 2026** tarihli **ePrint 2026/1519**'a aittir; 2025 değildir. Yalnız 2–3 turlu Tip-2 GFN'de kara kutu tur fonksiyonlarıyla tam plaintext recovery iddia eder; 32 turluk SL-128'e saldırı değildir. Daha önemli güncel uyarı, non-invertible F'leri hedefleyen jenerik doğrusal çerçevenin 4×32-bit parametrelerle 11 tura kadar ayırt etme ve 256-bit anahtar sınıfında 16 tura kadar anahtar kurtarma öngörmesidir. 32 tur bunların dışındadır; ancak CCA güvenlik kanıtı da zayıftır. Öncelik F'nin gerçek yapısı ve anahtar programıdır.

## 2. Kaynaklı bulgular

### 2.1 Yapı, difüzyon ve SP motivasyonu

- Suzaki–Minematsu [6], döngüsel Tip-2 GFS'de bir dal girdisinin bütün çıktı dallarına yayıldığı tur sayısı olan `DRmax` değerinin dal sayısı `k`'ye eşit olduğunu gösterir: SL-128 için `k=4`, dolayısıyla `DRmax=4`. Yazarların k=4 için optimal shuffle aramasında döngüsel kaydırmaya göre kazanç yoktur; iyileştirmeler k≥6'da başlar. Tasarım belgesindeki tam kelime bağımlılığı, bu sembolik bağımlılık ölçüsüyle uyumludur; bit düzeyinde karışma değildir.
- Aynı makale, Tip-2 GFS'de tur fonksiyonunun tersinir olması gerekmediğini açıkça belirtir. Ancak yazarların saturation (integral) saldırısı tersinir F'ye ve bir permütasyonun tam girdi uzayı üzerindeki XOR toplamının sıfır olmasına dayanır; diferansiyel/doğrusal değerlendirmeleri de SP-tipli F ve S-box'larla yapılır. Bu sonuçlar ARX tabanlı F'ye doğrudan taşınamaz.
- Bogdanov–Shibutani [7a, 7b], dört dallı, tur başına tek kaydırmalı GFN'ler arasında sözleşmeyen sınıfların özünde yalnız Tip-1 ve Tip-2 olduğunu gösterir. Çift SP (SPS) fonksiyon ve MDS difüzyonla, tek SP'ye kıyasla Tip-1'de %33'e, Tip-2'de %50'ye kadar daha yüksek diferansiyel/doğrusal aktif S-box oranı rapor eder. Bu, F'nin iç yapısına bağlı bir güvenlik kazancıdır; SL-128'in ARX F'si için sayısal karşılığı yoktur. Erişilebilir kaynaklarda Bogdanov'un “telescopic diffusion” adlı bir çalışmasını doğrulayamadım; bu terim kaynak gibi kullanılmamalıdır.

### 2.2 İdealize modelde güvenlik ve sınırları

- Hoang–Rogaway [5], bağımsız random fonksiyon modunda Tip-1/2/3, unbalanced ve alternating GFN'lerin yeterince çok turla CCA'da `q ≈ N^(1−ε)` sorguya kadar güvenli olduğunu kanıtlar; burada `N` tur fonksiyonunun tanım kümesidir. SL-128'in 32-bit F'si için `N=2^32`'dir. Sonuç, yeterli tur sayısının sorgu miktarıyla birlikte büyüdüğünü ve anahtar programının/ARX yapısının kanıt dışında kaldığını gösterir.
- Shen–Guo–Wang [4], Tip-2 için `r=2kt+1` turda CCA avantajını `2q^(t+1)(2k(k−1)q/2^n)^t` ile sınırlar (buradaki `k` dal sayısıdır). `k=4, n=32` için `t=3` (25 tur) sınırı `27648·q^7/2^96`'dır; `t=4`'ün eşiği 33 turdur. `q=2^16` için üst sınır `≈2^30.8`, `q=2^10` için `≈2^-11.2` olduğundan 32 tur, bu teoremden pratik sorgu hacminde anlamlı CCA payı çıkarmaz.
- AutoEGFN [3] ise dört dallı Tip-2 için PRP eşiğini 5, SPRP eşiğini 8 tur verir; EGFN'i non-invertible F'lerden kurulu permütasyon olarak modeller. Bunlar sabit-tur güvence eşikleridir; 128-bit güvenlik ya da yukarıdaki zayıf sorgu üst sınırının aksini iddia etmez.

### 2.3 Güncel saldırı sonuçları

- Zhu vd. [1], Tip-2'de (`d≥4`) 2 turu CPA'da 3 şifreleme, 3 turu CCA'da 1 şifreleme + 2 deşifreleme sorgusuyla tam plaintext recovery yapar; sorgu sayısı `d`'den bağımsızdır. Tip-1'de `d` tur CPA'da `d+1`, `2d` tur CCA'da `d` sorgudur. Saldırılar tur fonksiyonlarını kara kutu sayar; düşük turda topolojik zayıflığı gösterir, 32 tura veya anahtar kurtarmaya uzanmaz. Resmi PDF erişilemedi; ayrıntılar resmi özet ve IACR duyurusuyla sınırlıdır.
- Özdemir–Rijmen [2], bağımsız random ve **non-invertible** F'ler için KPA'da çok boyutlu doğrusal saldırıyı sistematikleştirir. Tip-2'de ayırt etme `2t+3`, 256-bit anahtar için anahtar kurtarma `4t` tura çıkar; SL-128'in even-odd kaydırmasında dal permütasyonu bunu değiştirmez. `t=4, n=32` bu 11 turluk ayırt edici, 16 turluk anahtar kurtarma demektir; 9 turluk ayırt edicinin veri karmaşıklığı `2^96` mertebesindedir. Çerçeve gerçek SL-128 F'sini ve bağımlı anahtar programını kanıtlamaz; indirgenmiş turlu testlerde en yüksek öncelikli saldırı ailesidir.
- CLEFIA, dört dallı Tip-2 ailesindendir. Hadipour vd. [10] CLEFIA için 9 turluk boomerang ayırt edici ve 11 turluk anahtar kurtarma rapor eder. Wu–Wang [11] otomatik aracıyla CLEFIA'da 9 turluk bilinen 72 truncated impossible differential'i yeniden bulur; araç bijectif S-box'lı kelime-yönelimli şifreler içindir. Bu sayılar CLEFIA'nın S-box/doğrusal katmanına özgüdür; SL-128'in ARX F'sine kopyalanamaz. Doğrudan (impossible olmayan) truncated diferansiyel için de taşınabilir bir tam-tur sonucu bulamadım.
- Zhang–Wu [8] GFS'lerde integral ayırt edicileri aramak için Tip-2'de `2m+1` (m=4'te 9) mertebesinde bir uzunluk sınırı verir; sonuçların dal boyu ve F'nin cebirsel derecesine bağlı olduğunu vurgular. Sung [9], GFN-II-4 için 5 turluk bir ayırt edici ve 6 turluk jenerik MITM saldırısı kurar. Bunlar tam turu tehdit etmez ve SL-128'in F'sinin cebirsel derecesi, DDT'si ile anahtar kurtarma maliyeti ayrıca ölçülmelidir.

### 2.4 F bijektif olmadığında ne olur?

- Feistel turu, F ne olursa olsun `x0⊕F(x3)` sayesinde tersinirdir; şifre çözme F'nin bijektifliğine bağlı değildir. [4, 5]'in random-fonksiyon, [3]'ün EGFN modeli de F'yi permütasyon olmaya zorlamaz. Tek başına non-bijectivity kırılma değildir.
- F enjektiyf değilse, sıfırdan farklı bir `Δx` için `F(x)⊕F(x⊕Δx)=0` olasılığı vardır; “aktif F'nin çıktı farkı sıfır olamaz” bijectiflik argümanı çöker. Permütasyonların tam uzay üzerindeki XOR toplamı sıfır olduğundan yararlanan saturation/integral ile bijectif S-box'lara dayanan [6, 11] gibi araçlar; SP aktif S-box alt sınırları [7] da geçersizleşir.
- Tasarım belgesi F'nin tersinir olmasını gerektirmez, gerçekten non-bijectif olduğunu da kanıtlamaz. [2] zaten non-invertible F'leri hedeflediğinden non-bijectif çıkması güvenli taraf değildir; uygulanabilirlik ölçülmelidir.

## 3. SL-128 için uygulanabilir çıkarımlar ve önerilen somut analizler

1. **F'nin bijectivlik ve diferansiyel yapısını ölçün.** Temsili tur anahtarları için `x→F(x,k0,k1)`'nin görüntü büyüklüğünü, çakışmalarını ve fark dağılımını; özellikle MSB, LSB ve taşıma sınırındaki `Δx`'leri inceleyin. Bu, [2]'nin varsayımını sınar ve [6, 7, 11]'in neden taşınamayacağını somutlaştırır.
2. **ARX'e özgü iz araması kurun.** F'nin kelime DDT'si ve doğrusal korelasyonundan yararlanıp diferansiyel, linear hull, truncated ve boomerang izlerini SAT/SMT/MILP ile arayın. Rotational-XOR ve sabit-nokta simetrilerini de test edin; SP tabanlı modelleri doğrudan uygulamayın.
3. **[2]'yi indirgenmiş SL-128'e uygulayın.** 2–16 turda gerçek anahtar programıyla çok boyutlu doğrusal ayırt ediciyi ve 16 tur civarı anahtar kurtarmayı deneyin; bağımsız random F varsayımının SL-128'deki sapmasını ölçün. Bu, literatürün en güçlü nicel hedefidir.
4. **[1]'in düşük tur iddialarını doğrulayın.** 2 ve 3 turlu SL-128'de sırasıyla 3 şifreleme ve 1 şifreleme + 2 deşifreleme sorguluk prosedürü uygulayıp kaç tura uzandığını, iki F çağrısı ve bağımlı alt anahtarların etkisini raporlayın.
5. **Boomerang ve integrali bu sırayla ekleyin.** [10]'un GFS yaklaşımını S-box DDT/BCT yerine ARX F için kurun; [8]'in cebirsel derece sınırını F'nin gerçek derecesiyle yeniden hesaplayın. Non-bijectif F'de klasik saturation yerine alt uzay toplamları ve deneysel integral testleri kullanın.
6. **Anahtar programını yapısal saldırı yüzeyi sayın.** Yukarıdaki kanıtlar bağımsız tur anahtarları varsayar; SL-128 ise sıralı, yerinde güncellenen ARX geçişleri ve beyazlatmayı aynı 256-bit durumdan üretir. Weak-key, key equivalence, sliding, related-key ve rotational çiftleri ile `blocks[i]` çıkarımındaki olası sızıntı, 32 turluk yapısal saldırılardan daha erken sonuç verebilir. MITM düşük öncelikli.

## 4. Kaynakça

[1] Y. Zhu, J. Shi, Y. Yang, Y. Yang, “Classic Full Plaintext Recovery Attacks on Low Round Generalized Feistel Networks,” IACR ePrint 2026/1519, preprint, 24–27 Temmuz 2026. https://eprint.iacr.org/2026/1519 ; IACR News item 29102: https://iacr.org/news/item/29102

[2] B. Aşkın Özdemir, V. Rijmen, “Analysis of Diffusion Properties in Generalized Feistel Ciphers under Multidimensional Linear Cryptanalysis,” IACR Transactions on Symmetric Cryptology 2026(1):376–409; ePrint 2025/2333. https://eprint.iacr.org/2025/2333

[3] Y. Chen, C. Guo, M. Li, S. Peng, H. Lei, G. Zeng, M. Wang, “Computer-Aided Proof for Extended Generalized Feistel Networks,” IACR Transactions on Symmetric Cryptology 2026(1):345–375; ePrint 2026/1057. https://eprint.iacr.org/2026/1057

[4] Y. Shen, C. Guo, L. Wang, “Improved Security Bounds for Generalized Feistel Networks,” IACR Transactions on Symmetric Cryptology 2020(1):425–457. https://eprint.iacr.org/2020/285

[5] V. T. Hoang, P. Rogaway, “On Generalized Feistel Networks,” CRYPTO 2010, LNCS 6223, s. 613–630; ePrint 2010/301. https://eprint.iacr.org/2010/301

[6] T. Suzaki, K. Minematsu, “Improving the Generalized Feistel,” FSE 2010, LNCS 6147, s. 19–39. https://link.springer.com/chapter/10.1007/978-3-642-13858-4_2

[7a] A. Bogdanov, K. Shibutani, “Double SP-Functions: Enhanced Generalized Feistel Networks,” ACISP 2011, LNCS 6812, s. 106–119. https://link.springer.com/chapter/10.1007/978-3-642-22497-3_8

[7b] A. Bogdanov, K. Shibutani, “Generalized Feistel networks revisited,” Designs, Codes and Cryptography 66(1–3):75–97, 2013. https://doi.org/10.1007/s10623-012-9660-z

[8] H. Zhang, W. Wu, “Structural Evaluation for Generalized Feistel Structures and Applications to LBlock and TWINE,” INDOCRYPT 2015, LNCS 9462. https://link.springer.com/chapter/10.1007/978-3-319-26617-6_12

[9] J. Sung, “Meet-in-the-Middle Attacks on Generalized Feistel Networks,” Journal of The Korea Institute of Information Security & Cryptology 27(6):1261–1269, 2017. https://koreascience.or.kr/article/JAKO201706749670610.pdf

[10] H. Hadipour, M. Nageler, M. Eichlseder, “Throwing Boomerangs into Feistel Structures: Application to CLEFIA, WARP, LBlock, LBlock-s and TWINE,” IACR Transactions on Symmetric Cryptology 2022(3):271–302. https://eprint.iacr.org/2022/745

[11] S. Wu, M. Wang, “Automatic Search of Truncated Impossible Differentials for Word-Oriented Block Ciphers (Full Version),” ePrint 2012/214; INDOCRYPT 2012. https://eprint.iacr.org/2012/214
