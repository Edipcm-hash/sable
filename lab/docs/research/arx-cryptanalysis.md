# ARX Blok Şifrelerinde Kriptanaliz ve Otomatik İz Arama: SL-128 v0.1 için Araştırma Notu

> **Türkçe** | [English](arx-cryptanalysis.en.md)

## 1. Özet

Bu taramada SL-128 v0.1'e özgü yayımlanmış kriptanaliz bulunmadı. Literatür üç hatta ilerliyor: modüler toplamanın diferansiyel/doğrusal olasılıklarını hesaplama [1,2,16]; SAT, MILP, SMT ve constraint programming (CP) ile iz arama; taşıma yayılımını pencereleyen son yöntemler ChaCha çekirdeğinde 4 tur için $2^{-256}$'dan büyük olasılıklı diferansiyel yol buluyor [3,11,15-17]; rotational/RX, differential-linear (DL), boomerang, integral ve imkânsız diferansiyel saldırıları [4-10,12-15]. Speck'te otomatik arama diferansiyel/doğrusal izleri iyileştirdi. ChaCha/Salsa dönme sonuçları çoğunlukla related-key, permütasyon veya bağımsızlık varsayımı altındadır; tam şifre saldırısı değildir. SL-128'in 32 turu güvenlik gerekçesi değildir; aşağıdakiler indirgenmiş turlarda iz bulma önerileridir.

## 2. Kaynaklı bulgular

### 2.1 Toplama, taşıma ve olasılık

Lipmaa–Moriai modüler toplamanın XOR-diferansiyel olasılığını $\Theta(\log n)$ zamanda hesaplar ve iyi diferansiyelleri bulur [1]; Wallén doğrusal yaklaşımlarını inceler [2]. SL-128'in $F$'sinde bir sabit toplama ($u=x+k_0$) ve dört değişken toplama art arda gelir; anahtar programı da sabit toplamalar içerir. Azimi vd. sabit eklemeli modüler toplama için ilk bit-vector diferansiyel modelini $O(\log_2 n)$ kısıtla ve $\log_2$ olasılığı vererek kurar; TEA, XTEA, HIGHT ve LEA'nın related-key izlerini iyileştirir [16].

XOR farkını kelime düzeyinde izlerken toplama taşımaları, sabit rotasyon ise yalnızca bit yer değiştirmesini yönetir. Yerel ağırlıkları turlar arası bağımsızlıkla çarpmak yaygın bir tahmindir. Mouha–Preneel, Salsa20'de bu varsayımların her zaman geçerli olmadığını, gerçek diferansiyel olasılığının farklı çıkabildiğini gösterip daha doğru tahmin önerir [3]; ArxPy de teorik ağırlığın örneklemeyle sınanmasını öğütler [23]. $F$'de aynı ara değerler yeniden kullanıldığından bağımsız toplama varsayımı SL-128 için özellikle kaynağı belirsiz bir tahmindir.

### 2.2 Speck'in tasarımı ve SPARX dersi

Beaulieu vd.'nin tasarımcı notu SPECK'te doğrusal olmayanlığın modüler toplamadan, XOR ve rotasyonun doğrusal karıştırmadan geldiğini; tur fonksiyonunun anahtar üretiminde yeniden kullanıldığını açıklar. Aynı not en iyi diferansiyel/doğrusal izleri Matsui algoritması ve SAT/SMT ile aradıklarını belirtir [19]. Abed vd. geleneksel diferansiyel ve rectangle saldırılarla Speck32/64'te 22 turun 11'ine ulaşır [20]. Fu vd. bağımsız girdi/tur varsayımıyla MILP tabanlı ARX iz aramasını Speck'e uygular; daha iyi diferansiyel/doğrusal izler ve Speck48/64/96/128 için turlara göre en iyi diferansiyel saldırıları raporlar [11].

SPARX'in Long Trail yaklaşımı, büyük ARX "S-box"ları ve seyrek doğrusal katmanlarla tek-iz diferansiyel/doğrusal olasılıklara her tur sayısı için kanıtlanabilir sınır verir [18]. "Dört turda tam kelime bağımlılığı" böyle bir sınır ya da iyi çığ ölçümü değildir.

### 2.3 Rotational, RX, ChaCha/Salsa ve DL

Khovratovich–Nikolić rotational cryptanalysis'i ARX'e getirir [4]. Khovratovich vd. 2015'te zincirlenmiş toplamaların rotational açıdan Markov zinciri oluşturmadığını, olasılığın toplama sayısıyla basitçe çarpılamayacağını gösterir [5]. Ashur–Liu, sabit içeren ARX için RX-farkını ve toplama çevresindeki geçiş olasılığı formülünü verir; Speck32/64'te 7 turluk RX ayırt edicisini deneysel doğrular [6]. Liu vd. RX izlerini ilk kez SAT/SMT ile arar; Speck32/64'te belirli bir zayıf anahtar sınıfında 10, 11, 12 turluk ayırt ediciler (önceki 9 turluk diferansiyel karakteristikten daha iyi) ve Speck48 sürümlerinde 15 tura kadar izler bulur [7].

Barbero vd., ChaCha20'de related-key senaryosunda ilk quarter-round sonrası sıfırdan farklı RX olasılığını inceler; uygun girdi ve bağımsızlık varsayımlarıyla $2^{-256}$'dan büyük olasılık elde eder, sabitlerin değeri değiştirdiğini gösterir [8]. Ito, ChaCha permütasyonunda yaklaşık 8 tura kadar ($2^{-489.6}$), Salsa permütasyonunda yaklaşık 32 tura kadar ($2^{-506.752}$) rotational ayırt ediciler bildirir [9]. Bunlar tam şifre saldırısı değildir. Beierle vd. ARX odaklı DL çerçevesini iyileştirip Chaskey ve ChaCha'ya uygular [10]. Window Heuristic, ChaCha çekirdeğinin 4 turu için $2^{-256}$'dan büyük olasılıklı diferansiyel yolu, buna karşılık 6 turluk boomerang ayırt edicisini bulur; LEA'da anahtar-kurtarmayı iyileştirir [17]. SL-128'in $[16,12,8,7]$ rotasyonları ChaCha quarter-round'u çağrıştırsa da tur bağlantısı, anahtar katılımı ve anahtar programı farklıdır; sonuçlar doğrudan taşınmaz.

### 2.4 Diğer saldırılar, otomasyon ve araçlar

Boomerang: Wang vd. modüler toplamanın boomerang connectivity tablosunu dinamik programlamayla hızlandırır; SAT aramasıyla Speck32/64'te 10 turluk ($2^{-29.15}$), Speck48/72'de 12 turluk ($2^{-44.15}$) izler bulur ve LEA'daki bir olasılık hatasını düzeltir [14]. Integral/cebirsel: Sun vd.'nin MILP division property modeli HIGHT ve LEA'da ayırt edicileri bir tur uzatır, TEA/XTEA'da 15 turluk ayırt edici verir [12]. Hu–Yap "perfect monomial prediction" ile Speck integrallerini iyileştirir; 7 turluk Speck-32'nin çıkış bitlerinin kesin derecesini (31) verir [13]. İmkânsız diferansiyel/zero-correlation: Chakraborty vd. CP ile dolaylı çelişkileri ARX/AndRX'e katar; ChaCha, Speck, Chaskey, LEA ve SipHash için yeni ayırt ediciler bildirir [15].

Otomasyon: SAT [3] → MILP [11] → sabit-toplamalı SMT [16] → Window Heuristic [17]. Son çalışma taşıma yayılımını $w_s$ ardışık konumla sınırlar ($w_s=0$ tam doğrusallaştırma, $w_s=n$ normal model). SAT/MILP ve paralel sürümleri ChaCha çekirdeği, Speck, LEA, HIGHT'a uygular ve önceki modelleri belirgin geçer [17]. İz bulamama güvenlik kanıtı değildir; bulunan izin olasılığı örneklemeyle doğrulanmalıdır.

CASCADA (MIT) bit-vector SMT ile diferansiyel, related-key, RX, imkânsız diferansiyel/RX, doğrusal ve zero-correlation arar; ArxPy 0.3 README'si onun selefi olduğunu belirtir [21,23]. CryptoSMT (MIT) README'si Speck, Salsa20, ChaCha20 vb. için optimal iz ve olasılık tahmini sunduğunu yazar [23]. CLAASP (GPLv3) SageMath üzerinde DAG bileşenlerinden değerlendirme kodu, SAT/SMT/CP/MILP modelleri, istatistiksel/cebirsel testler üretir [22]. Üçü de açık depolardan indirilebilir; SL-128'i arayüze tanımlamak gerekir. Window Heuristic'in anonim kod bağlantısının yalnızca açılış sayfası görüldü; güncel sürüm doğrulanamadı [17].

**Erişim sınırı:** ePrint PDF'lerinin çoğu bot koruması nedeniyle doğrudan indirilemedi; özet sayfaları, yayımcı sayfaları, depo README/API içerikleri ve arama motorunun indekslediği tam metin parçaları kullanıldı.

## 3. SL-128 için somut deney ve araç önerileri

Aşağıdakiler bu notun önerileridir; SL-128 sonucu değildir. Süreler tek araştırmacı, geliştirme dahil, CPU tabanlı kabadır.

- **P0 — F birimi, 1–3 gün, düşük maliyet.** CASCADA/ArxPy'da $F$'yi modelle: $u=x+k_0$ için sabit-toplamalı model [16], dört $u\mathrel{+}=v$ için sıradan toplama, rotasyonlar bit kablolaması. Model kodunu önce uyarlanmış rotasyonlarla 8/16-bit oyuncak sürümde sına (yalnız hata ayıklama), sonra 32-bit'e geç. Tek-bit farklardan başla; MSB farkı ilk toplamada taşıma doğurmadığı için uygun adaydır (aritmetik gözlem). Seçilen $\alpha\to\beta$ çiftleri için birkaç anahtar ve $2^{16}$–$2^{24}$ örnekle ampirik olasılığı ölç, teorik ağırlıkla farkı kaydet [3,23].
- **P0/P1 — indirgenmiş-tur Monte Carlo, 2–5 gün, düşük–orta maliyet.** 1–12 turda rastgele girdi çiftleriyle çıkış farkı dağılımını ölç; tek kelime/birkaç bit maskeleri ve truncated çıktılar kullan. $p$ olasılıklı sapma için kaba örneklem $O(p^{-2})$'dir; $p<2^{-20}$ civarını CPU'da böyle doğrulayamazsın. Aynı maskenin rastgele permütasyon temeliyle karşılaştır, birkaç sabit anahtar kullan, sonuçları anahtara göre raporla.
- **P1 — tam model, RX ve doğrusal, 1–2 hafta, orta–yüksek maliyet.** Önce şifreleme turlarını sabit/bağımsız tur anahtarlarıyla modelleyip 1–8 turluk optimal diferansiyel izleri ara; gerekirse Window Heuristic ile $w_s=0,2,4,8,16,32$ tara [17]. Anahtar programını ekleyip related-key diferansiyel ve RX modlarını ayrı çalıştır; 256-bit durum ve sıralı güncellemeler maliyeti artırır. Related-key zayıflığı tek-anahtar güvenliğini kanıtlamaz; RX olasılığını toplama sayısıyla çarpma [5].
- **P2 — ileri saldırılar, haftalar–aylar, yüksek maliyet.** Diferansiyel izler olgunlaşınca doğrusal izler [11,16], DL için korelasyonun deneysel tahmini [10], kısa-yüksek olasılıklı izlerden boomerang/rectangle (SAT-ABCT [14]), CP ile imkânsız diferansiyel/zero-correlation [15], integral/cebirsel derece (division property/monomial prediction [12,13]) denenebilir. $F$'nin iç orta noktası tek başına bileşen modeli olarak incelenebilir; bütün şifre için ayırt edici bulmadan sonuç vaat etme.

Her deneyde tur sayısı, anahtar modeli, varsayımlar, örnek sayısı, çözücü sürümü ve teorik/ampirik ağırlık farkı raporlanmalı; negatif sonuç da kaydedilmelidir. 32 turun güvenliği ancak tam-şifre saldırısı veya sağlam bir sınır argumentiyle tartışılabilir.

## 4. Kaynakça

1. H. Lipmaa, S. Moriai. "Efficient Algorithms for Computing Differential Properties of Addition." FSE 2001. https://eprint.iacr.org/2001/001
2. J. Wallén. "Linear Approximations of Addition Modulo $2^n$." FSE 2003. https://doi.org/10.1007/978-3-540-39887-5_20
3. N. Mouha, B. Preneel. "Towards Finding Optimal Differential Characteristics for ARX: Application to Salsa20." IACR ePrint 2013/328. https://eprint.iacr.org/2013/328
4. D. Khovratovich, I. Nikolić. "Rotational Cryptanalysis of ARX." FSE 2010, ss. 333–346. https://doi.org/10.1007/978-3-642-13858-4_19
5. D. Khovratovich vd. "Rotational Cryptanalysis of ARX Revisited." FSE 2015. https://eprint.iacr.org/2015/095
6. T. Ashur, Y. Liu. "Rotational Cryptanalysis in the Presence of Constants." IACR ePrint 2016/826. https://eprint.iacr.org/2016/826
7. Y. Liu vd. "Rotational-XOR Cryptanalysis of Reduced-round SPECK." IACR ToSC 2017(3):24–36. https://eprint.iacr.org/2017/1036
8. S. Barbero, D. Bazzanella, E. Bellini. "Rotational Cryptanalysis on ChaCha Stream Cipher." Symmetry 14(6):1087, 2022. https://doi.org/10.3390/sym14061087
9. R. Ito. "Rotational Cryptanalysis of Salsa Core Function." ISC 2020. https://doi.org/10.1007/978-3-030-62974-8_8
10. C. Beierle, G. Leander, Y. Todo. "Improved Differential-Linear Attacks with Applications to ARX Ciphers." CRYPTO 2020. https://eprint.iacr.org/2020/775
11. K. Fu vd. "MILP-Based Automatic Search Algorithms for Differential and Linear Trails for Speck." FSE 2016. https://eprint.iacr.org/2016/407
12. L. Sun vd. "MILP-Aided Bit-Based Division Property for ARX-Based Block Cipher." IACR ePrint 2016/1101. https://eprint.iacr.org/2016/1101
13. K. Hu, T. Yap. "Perfect Monomial Prediction for Modular Addition." IACR ToSC 2024(3):177–199. https://doi.org/10.46586/tosc.v2024.i3.177-199
14. D. Wang, B. Wang, S. Sun. "SAT-aided Automatic Search of Boomerang Distinguishers for ARX Ciphers (Long Paper)." IACR ToSC 2023. https://eprint.iacr.org/2023/202
15. D. Chakraborty vd. "Finding Complete Impossible Differential Attacks on AndRX Ciphers and Efficient Distinguishers for ARX Designs." IACR ToSC 2024(3):84–176. https://doi.org/10.46586/tosc.v2024.i3.84-176
16. S. A. Azimi vd. "A Bit-Vector Differential Model for the Modular Addition by a Constant." ASIACRYPT 2020. https://eprint.iacr.org/2020/1025
17. E. Bellini, D. Gérault, J. Grados, T. Peyrin. "The Window Heuristic: Automating Differential Trail Search in ARX Ciphers with Partial Linearization Trade-offs." CT-RSA 2025, ss. 3–26. https://eprint.iacr.org/2024/1743
18. D. Dinu vd. "Design Strategies for ARX with Provable Bounds: SPARX and LAX (Full Version)." ASIACRYPT 2016. https://eprint.iacr.org/2016/984
19. R. Beaulieu vd. "Notes on the design and analysis of SIMON and SPECK." IACR ePrint 2017/560. https://eprint.iacr.org/2017/560
20. F. Abed, E. List, S. Lucks, J. Wenzel. "Cryptanalysis of the Speck Family of Block Ciphers." IACR ePrint 2013/568. https://eprint.iacr.org/2013/568
21. A. Ranea, V. Rijmen. "Characteristic Automated Search of Cryptographic Algorithms for Distinguishing Attacks (CASCADA)." IET Information Security 16(6):470–481, 2022. https://eprint.iacr.org/2022/513
22. E. Bellini vd. "CLAASP: a Cryptographic Library for the Automated Analysis of Symmetric Primitives." SAC 2023; IACR ePrint 2023/622. https://eprint.iacr.org/2023/622
23. Yazılım belgeleri: ArxPy 0.3 (MIT), https://github.com/ranea/ArxPy; CASCADA (MIT), https://github.com/ranea/CASCADA; CryptoSMT (MIT), https://github.com/kste/cryptosmt; CLAASP (GPL-3.0), https://github.com/Crypto-TII/claasp. Erişim: 19.12.2026.
