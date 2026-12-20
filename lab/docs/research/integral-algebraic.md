# SL-128 v0.1 için integral, division property ve cebirsel derece notu

> **Türkçe** | [English](integral-algebraic.en.md)

**Tarih:** 20 Aralık 2026 · **Durum:** Kaynaklı araştırma notu; SL-128 v0.1 üretim dışıdır ve bu not güvenlik kanıtı değildir.

**Erişim notu:** HTML özet sayfaları, ToSC/İACR tam metin arama alıntıları ve bir kısmının açık kodu okundu. Çoğu PDF bot korumasından doğrudan açılamadı; görmediğim ayrıntı yok.

## 1. Özet

SL-128 v0.1'e özgü yayımlanmış integral veya cebirsel derece sonucu bulunmadı; bulgular yöntem ve başka şifrelerden gelir. Todo'nun division property'si [1], Hu–Yap'ın modüler toplama için tam monomiyal tahmini [6] ve bit-tabanlı otomatik arama [3,4,13], F'si non-injektif ARX yapılarına biyektif S-box varsayımı olmadan uygulanabilir. Zhang–Wu'nun dört dallı Tip-2 GFN için verdiği \(2m+1=9\) değeri [7], **ayırt edicinin yapısal uzunluğuna ilişkin bir alt sınırdır; dokuz turun saldırmaya kapalı olduğunu göstermez.** 32 tura taşınamaz.

SL-128'de sabit anahtar altında F başına beş toplama vardır: x+k0, ilk u+k1 ve son üç u+v. İlk ikisi sabit ekleme olsa da GF(2)'de genel olarak doğrusal değildir. Böylece tur başına 10, 32 turda 320 toplama (192'si değişken–değişken) vardır; anahtar programı sembolik modele eklenirse yük artar. 32 turluk kesin bir bit-tabanlı arama için yayımlanmış süre yoktur; ölçülmelidir. \(2^{32}\) blok akışla tutulabilir; yine de \(2^{32}\) şifreleme ve 64 GiB ham girdi işlenir. \(2^{16}\) ve \(2^{24}\) küb toplamları düşük maliyetli sınamadır; genel integral veya derece kanıtı değildir.

## 2. Kaynaklı bulgular

### 2.1 Integral, division property ve monomiyal tahmin

Todo, ALL/BALANCE integral özelliklerini genelleştirerek non-bijectif fonksiyonları, bit-yönelimli yapıları ve düşük dereceli şifreleri kapsayan division property'yi önerdi [1]. Boura–Canteaut ise parity-setleriyle cebirsel bir bakış geliştirdi ve PRESENT'te düşük verili ayırt ediciler verdi [2]. Bu araçlar F non-injektif diye dışlanmaz.

Sun vd. ARX'te bit-tabanlı aramayı SAT ile, kelime-tabanlı aramayı SMT ile modelledi; sırasıyla SHACAL-2'de 17 ve LEA'da 8 tur ayırt edici buldu [3]. Daha eski bir MILP çalışması HIGHT ve LEA'da birer tur kazanç bildirmişti [4]. Kelime-tabanlı model daha küçüktür ama 32-bit kelimenin iç korelasyonlarını tek duruma indirger; MP'nin kesinliğini vermez. Bit-tabanlı arama ise taşıma değişkenleri ve iz patlamasıyla büyür.

Hu vd., monomiyal tahmini (MP) ortaya koydu: bir monomiyal, ancak onu taşıyan monomiyal izlerinin sayısı tekse ANF'de bulunur. Yazarlar MP'nin bilinmeyen-kümeli üç-kümeli bit-tabanlı division property ile eşdeğer olduğunu gösterdi [5]. Hu–Yap, modüler toplamada \(\pi_u(x)\pi_v(y)\) monomiyalinin \(\pi_w(x\boxplus y)\) içinde bulunması için \(u+v=w\) koşulunu kullanan tam modeli ARX'e uyguladı [6]. Önceki iki-kümeli modellerin dengeli bitleri kaçırabildiğini gösterdiler. **“Tam” olması aramanın ucuz olduğu anlamına gelmez:** Daha ince izleri hesaba katar; yazarlar Speck'in tüm boyutlarında integral sonuçları iyileştirmiş, Alzette'in ise 2 turda tüm, 3 turda 16, 4 turda 2 çıkış bitinin derecesini kesinleştirmiştir.

Uygulamalar hızlı doygunluk gösterir. 64-bit ARX-box Alzette'te bit-tabanlı division property araması 6 turda 16 dengeli çıkış bitiyle sınırlanır [8]; tasarım 4 turda her çıkış bitinde 32 dereceli monomiyal bulunduğunu deneysel gösterir. HIGHT'ta Funabiki vd., division property ile 19 turluk integral karakteristiği bulup 9 turluk anahtar kurtarmaya ekledi: 28 tur için \(2^{63}\) seçili düz metin, \(2^{127.02}\) zaman ve \(2^{117}\) bellek; tam kod kitabıyla 29 tur [9]. Ayırt edici ile saldırı arasındaki uçurum büyüktür. TinyJAMBU'da Khalesi–Ahmadian, bilinen-anahtar varsayımı olmadan TinyJAMBU-128 ve -192 **permütasyonları** için tam-turu aşan, 1273 tura kadar integral ayırt edicileri bildirdi [10]. Bu bir AEAD anahtar kurtarma saldırısı değil; veri maliyetini doğrulamadım.

### 2.2 Dört dallı GFN'de yapısal sınır ve güncel sonuçlar

Zhang–Wu'nun özeti, integral ayırt edicisi uzunluğu için Tip-1'de \(m^2+m-1\), Tip-2'de \(2m+1\) alt sınırını; ayrıca dal boyu ve F'nin cebirsel derecesi verildiğinde güvenlik değerlendirmesini bildirir [7]. \(m=4\) için değer 9'dur. Bu, en az dokuz turluk yapısal ayırt edici anlamına gelir; 32 turun güvenlik marjı olduğunu göstermez. SL-128'in F'si non-injektif, 32-bit toplamalar içeriyor ve alt anahtarları bağımsız değildir. Sonuç, ayrıntılı MP modeli ve gerçek anahtar programıyla yeniden kurulmalıdır.

2026'da Wang–Hadipour–Gerhalter'in Split-and-Cancel yöntemi, çıktıların doğrusal/doğrusal olmayan birleşimlerini kullanarak SIMON, SIMECK ve SPECK'te en iyi deterministik integral ayırt edicilerini birer tur iyileştirdi [12]. Bellini vd.'nin CLAASP-MP çalışması üç-kümeli MP'yi MILP'e kodlayıp ChaCha/Salsa'da 6.75 tur ve Chaskey-Pi'de daha düşük veri karmaşıklığı bildirir [13]. İkisi de ön baskıdır; ayrıca 2026/1402, Zhang vd.'nin EUROCRYPT 2026 çalışmasında kullanılan olasılık kestirim formülünün geçersiz olduğunu iddia eder [12]. Beierle–Leander–Perehuda ise integral anahtar kurtarmadaki yaygın yanlış-anahtar rastlantısallığı varsayımının hatalı olduğunu gösterdi [15]. Zhang vd.'nin hakemli EUROCRYPT 2026 bildirisi ise nöral önerileri Boolean analiziyle klasik ayırt edicilere dönüştürür [16]; bu bir AI şifre kırma değil, sınırlı SKINNY turlarında integral ayırt edici aramasıdır.

### 2.3 Cebirsel derece ve maliyet

İki değişkenli 32-bit toplamanın cebirsel derecesi 31'dir; Alzette bunu ve 4 tur sonunda her çıkış bitinde en az 32 dereceli monomiyal bulunduğunu belgeler [8]. SL-128'de XOR ve rotasyon dereceyi artırmaz; ancak sabit ekleme de GF(2)'de doğrusal değildir (örneğin x↦x+1 en yüksek bitte 31 dereceli terim üretir) ve değişkenli toplamalar gibi 31'e kadar çarpım üretebilir. Kaba üst sınır 32'ye çıkar. F 32→32 non-injektiftir; derecesi 31'e mahkûm değil, en fazla 32 olabilir ve gerçek değeri ölçülmemiştir. Tam tur 128-bit permütasyondur; her çıktı koordinatı dengeli, derecesi en fazla 127'dir. Boura–Canteaut, yinelenen permütasyon derecesinin ters permütasyonunkine de bağlı olduğunu gösterdi [11]; “her turda 31 katı” gibi saf çarpım güvenilir değildir.

Möbius dönüşümüyle bir çıktı bitinin ANF'si \(2^n\) doğruluk değerinden çıkarılır. 32-bit F'nin tüm çıktıları \(2^{32}\) çağrı ve 16 GiB ham çıktı ister; tek bitlik düzlem 512 MiB'dir. 128-bit şifrenin tam ANF'si \(2^{128}\) değer ister ve imkânsızdır. \(d\)-boyutlu afin alt uzayda XOR toplamı, \(d\). yüksek mertebeden türevdir. **Sıfırdan farklı toplam derecenin en az \(d\) olduğunu kanıtlar; sıfır toplam yalnızca o kübdeki katsayının sıfır olduğunu söyler.** \(2^{24}\) kübü derecenin 32 olduğunu kanıtlayamaz; bunun için 32-boyutlu, yani en az \(2^{32}\) veri gerekir.

## 3. SL-128 için düşük maliyetli somut deney önerileri

1. **Önce aracı doğrula:** 8/16-bit oyuncak sürümde aynı sıralı ARX F'siyle MP/division property sonucunu tam kod kitabı XOR toplamıyla karşılaştır. Sonra SL-128'de tek F ve 1–2 turla başla; üçüncü tura çözücü süresini ölçmeden geçme. CLAASP-MP [13] uygundur; güncel kod Gurobi lisansı ve SageMath ister. CASCADA [14] integral/MP/ANF motoru değil; differential, RX, imkânsız diferansiyel, doğrusal ve zero-correlation arar. Zero-correlation zero-sum değildir.
2. **Sabit anahtarla düşük verili küb taraması:** Birkaç seçili çıktı biti veya tüm 128-bit blok için \(d=16\) afin alt uzay seç. Gray koduyla taban vektörlerinin XOR birleşimlerini gez; her şifrelemenin çıktısını 128-bit XOR akümülatörüne ekle, blokları saklama. \(2^{16}\) blok 1 MiB ham girdi, \(2^{24}\) blok 256 MiB ham girdidir. Girdi uzayını alt uzay kapalı üretmek şarttır; rastgele örneklem XOR toplamı integral değildir.
3. **Yorum ve kontroller:** Çıktı bitlerini MP'den önceden seç; 128 bit içinden sıfır çıkanları seçmek çoklu-test yanılgısıdır—rastgele fonksiyonda her bitin toplamı ~\(1/2\) olasılıkla sıfırdır. 128 bitin tamamının sıfırlanması ise rastgele modelde ~\(2^{-128}\) olayıdır ve dikkate değerdir; yine tek küb, tek anahtar genellik ya da anahtar-bağımsızlık kanıtlamaz. Birkaç anahtar, rastgele taban ve rastgele permütasyon kontrolüyle yinele; indirgenmiş turlarla karşılaştır. 32 turda tüm 128-bit toplam sıfır beklenmez.
4. **Derece deneyi:** İndirgenmiş turlarda \(d=16\) (sonra \(d=24\)) alt uzayda seçilmiş çıktı bitleri için Möbius uygula; sıfırdan farklı en yüksek katsayı yalnız alt sınır verir.

**Bu turda yapılmamalı:** (i) \(2^{32}\) blokla tam kelime integrali: 4,29 milyar şifreleme, 64 GiB akış; akışla teorik mümkün, referans uygulamada pratik değil. (ii) 32 tur için gerçek anahtar programıyla kesin DP/MP: iz patlaması ölçülmeden saatler harcamak; sonuçsuzluk güvenlik kanıtı değildir. (iii) 128-bit bileşkenin tam ANF'si, \(2^{127}\) türevle derece 127 kanıtı veya 32-tur rastgele küb avı: bilgi vermez. (iv) “2^24'te sıfır yok” diye 32 turu güvenli ilan etmek.

## 4. Kaynakça

1. Y. Todo. “Structural Evaluation by Generalized Integral Property.” EUROCRYPT 2015. https://eprint.iacr.org/2015/090
2. C. Boura, A. Canteaut. “Another view of the division property.” CRYPTO 2016. https://eprint.iacr.org/2016/554
3. L. Sun, W. Wang, M. Wang. “Automatic Search of Bit-Based Division Property for ARX Ciphers and Word-Based Division Property.” ASIACRYPT 2017. https://eprint.iacr.org/2017/860
4. L. Sun, W. Wang, R. Liu, M. Wang. “MILP-Aided Bit-Based Division Property for ARX-Based Block Cipher.” ePrint 2016/1101 (ön baskı). https://eprint.iacr.org/2016/1101
5. K. Hu, S. Sun, M. Wang, Q. Wang. “An Algebraic Formulation of the Division Property: Revisiting Degree Evaluations, Cube Attacks, and Key-Independent Sums.” ASIACRYPT 2020. https://doi.org/10.1007/978-3-030-64837-4_15
6. K. Hu, T. Yap. “Perfect Monomial Prediction for Modular Addition.” ToSC 2024(3):177–199. https://doi.org/10.46586/tosc.v2024.i3.177-199
7. H. Zhang, W. Wu. “Structural Evaluation for Generalized Feistel Structures and Applications to LBlock and TWINE.” INDOCRYPT 2015. https://doi.org/10.1007/978-3-319-26617-6_12
8. C. Beierle vd. “Alzette: a 64-bit ARX-box (feat. CRAX and TRAX).” CRYPTO 2020. https://eprint.iacr.org/2019/1378
9. Y. Funabiki, Y. Todo, T. Isobe, M. Morii. “Improved Integral Attack on HIGHT.” IEICE Trans. Fundamentals E102.A(9):1259–1271, 2019. https://doi.org/10.1587/transfun.E102.A.1259
10. A. Khalesi, Z. Ahmadian. “Beyond-Full-Round Integral Distinguisher of NIST Lightweight Cryptography Competition Finalist TinyJAMBU.” ePrint 2023/960 (ön baskı). https://eprint.iacr.org/2023/960
11. C. Boura, A. Canteaut. “On the influence of the algebraic degree of \(F^{-1}\) on the algebraic degree of \(G\circ F\).” IEEE Trans. Information Theory 59(1), 2013. https://eprint.iacr.org/2011/503
12. D. Wang, H. Hadipour, S. Gerhalter. “On Extending Integral Distinguishers.” ePrint 2026/1402 (ön baskı). https://eprint.iacr.org/2026/1402
13. E. Bellini, M. Rachidi, S. K. Tiwari. “CLAASP-MP: An Automated MILP Framework for Monomial Prediction.” ePrint 2026/735 (ön baskı). Kod: https://github.com/Crypto-TII/claasp
14. A. Ranea, V. Rijmen. “Characteristic Automated Search of Cryptographic Algorithms for Distinguishing Attacks (CASCADA).” IET Information Security, 2022. https://eprint.iacr.org/2022/513 ; kod: https://github.com/ranea/CASCADA
15. C. Beierle, G. Leander, Y. Perehuda. “When the Wrong Key Lives On: The Key-Recovery Procedure in Integral Attacks.” EUROCRYPT 2026, LNCS 16546, s. 33–62. https://doi.org/10.1007/978-3-032-25333-0_2
16. L. Zhang, Y. Yao, D. Shi, D. Chai, J. Guo, Z. Wang. “Neural-Inspired Advances in Integral Cryptanalysis.” EUROCRYPT 2026. https://iacr.org/cryptodb/data/paper.php?pubkey=36624
