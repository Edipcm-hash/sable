# SL-128 v0.1 için ileri kriptanaliz literatür notu

> **Türkçe** | [English](advanced-attacks.en.md)

**Kapsam.** Bu not, `lab/docs/DESIGN.md`'deki SL-128 v0.1 tanımına ve erişilebilen literatüre dayanır; bazı ePrint PDF'leri açılamadı. Güvenlik kanıtı değildir.

## 1. Özet

SL-128'in 32 turu için hazır bir saldırı beklenmemeli; bu, güvenli olduğu anlamına gelmez. En olgun ve düşük maliyetli ilk girişler rotational-XOR (RX) iz araması ve division property tabanlı integral aramasıdır. Genel 4-dallı Tip-2 GFN için literatürdeki integral alt sınırı yalnızca 9 turdur; 32 tura taşınan garanti yoktur. Boomerang/rectangle, differential-linear (DL), cebirsel/cube ve imkânsız diferansiyel araçları indirgenmiş turlarda anlamlıdır; 32 turda maliyetleri hızla codebook sınırını aşar. Aşağıdaki sayısal tahminler açıkça belirtildiği yerde mühendislik tahminidir; ölçüm veya kanıt değildir.

## 2. Kaynaklı bulgular

### 2.1 Rotational ve rotational-XOR

Khovratovich–Nikolić dönmeli çifti \(R_k(x)=rol32(x,k)\) için \((x,R_k(x))\) olarak tanımlar; XOR ve dönme bu çifti kesin korur [1]. 32-bit toplamada korunma olasılığı, sabit \(k\) ve kelime uzunluğu \(n\) için
\[
p_k=\tfrac14(1+2^{k-n}+2^{-k}+2^{-n})
\]
olup \(n=32\)'de \(k=1\) için 0,375, \(k=16\) için yaklaşık 0,2500'tür [1]. Ashur–Liu sabit kaymasını RX-difference ile genelleştirip toplama geçiş olasılığını verdi; Speck32/64'te 7-tur ayırt edici gösterdi [2]. Liu ve arkadaşları ARX için ilk SAT/SMT RX aramasını kurdu; Speck32'de 10–12, Speck48'de 15 tura kadar zayıf-anahtar sınıfı ayırt edicileri buldu [3].

F'deki (16,12,8,7) ve `KEY_ROT` dönmeleri global \(R_k\) ile değişir; tek başlarına simetriyi kırmazlar. Kırılma sabit ekleme ve sabit anahtar kelimelerinden gelir. Aynı anahtar altında sabit \(c\), \(R_k(c)\)'ye göre \(c\oplus R_k(c)\) RX-maskesi taşır. Hesap şöyledir: (i) \(x^*=R_k(x)\oplus\alpha_x\) seç; \(u=x\boxplus k_0\) için girdi maskeleri \(\alpha_x,\beta_0=k_0\oplus R_k(k_0)\), çıktı maskesi \(\alpha_u\); (ii) \(v\) için başlangıç maskesi \(\alpha_v=k_1\oplus R_k(k_1)\); (iii) her \(u\boxplus=v,\ v\oplus=u,\ v\leftarrow rol(v,c_i)\) adımında sırasıyla RXDP\((\alpha_u,\alpha_v\to\alpha_u')\), \(\alpha_v\leftarrow\alpha_v\oplus\alpha_u'\), \(\alpha_v\leftarrow rol(\alpha_v,c_i)\); (iv) F çıkış maskesi \(\alpha_u\oplus\alpha_v\)'dir. Beş toplamanın ağırlıkları toplanır; maskeler DP/SAT/MILP ile optimize edilir ve anahtar programının ürettiği tüm `rk`, `RC` maskeleri eklenir. Aksi hâlde bulunan iz, bağımsız yuvarlak anahtarlı bir modelin izidir; şifrenin ayırt edicisi değildir.

Biryukov–Lambin–Udovenko her dönme için tam RXDP formülünü verdi; önceki \(k=1\) formülü bazı geçişlerde 2 kat düşük veya 1,5 kat yüksekti [4]. Formül doğrudan kullanılmalı; "her toplama \(3/8\)" diye çarpılmamalıdır. Ağırlık toplamı bağımsızlık varsayımlı bir skordur, deneysel doğrulama ister.

### 2.2 Integral, square ve division property

Todo'nun division property'si ALL/BALANCE integral özelliklerini genelleştirir; biyektif olmayan F, bit yönelimli yapı ve düşük dereceyi kapsar [5]. Boura–Canteaut bunu parity kümeleriyle yeniden kurdu [6]. Sun–Wang–Wang, ARX için bit-tabanlı bölme özelliğini SAT, kelime-tabanlı (word-based) özelliği SMT ile modeller; SHACAL-2'de 17, LEA'da 8, CLEFIA'da 10 tur ayırt edici bildirir [7]. Kelime-tabanlı model 32-bit etkinliği izler; taşımaları doğru yansıtmak için F bit düzeyinde modellenmelidir.

Zhang–Wu, genel \(m\)-dallı GFS'de integral uzunluğu için Tip-1'de \(m^2+m-1\), Tip-2'de **\(2m+1\)** alt sınırını ispatlar [8]. \(m=4\) için bu 9 turdur; belirli F ve girdi deseni daha uzun özellik verebilir; bu bir üst sınır değildir. Blondeau–Minier, Tip-II GFN'lerde imkânsız diferansiyel, integral ve sıfır-korelasyon ayırt edicilerini matris yöntemiyle ilişkilendirir [10]. Alzette'in bit-tabanlı bölme özelliği analizi 6 turda 63 etkin girdi bitiyle 16 dengeli çıkış biti bulmuş, 7 turda ve iki Alzette zincirinde ayırt edici bulamamıştır [9]. Bu, 32-bit kelimeli ARX F için hızlı doygunluğa örnektir; SL-128'in F'si farklıdır, sayı doğrudan taşınamaz.

### 2.3 Boomerang, rectangle ve sandwich

Hadipour–Nageler–Eichlseder GFS'ler için boomerang arayan otomatik araç geliştirdi; WARP'ta 23, CLEFIA'da 9-tur ayırt edici ve 11-tur anahtar kurtarması bildirdiler [11]. Araç GFS switch olasılığını MILP ile modeller; ARX F için geçişler ayrıca modellenmelidir. Cid ve arkadaşları naif \(p^2q^2\) çarpımına güvenilemeyeceğini, orta katmandaki bağımlılığın sandwich ve Boomerang Connectivity Table (BCT) ile ölçülmesi gerektiğini gösterdi [12]. Rectangle/amplified boomerang bir dörtlü birleştirme çerçevesidir [13]. Eriştiğim kaynaklarda "amortized boomerang" için standart tanım bulamadım; garanti sayılmamalıdır.

### 2.4 Differential-linear

Gong ve arkadaşları ARX'te "hourglass" yapısıyla DL ayırt edicileri geliştirdi; Alzette için 11–14, Speck32 için 11, Speck48 için 12, Speck96 için 16 tura kadar teorik ve deneysel doğrulanmış ayırt ediciler verdiler [14]. Bunlar indirgenmiş turları kapsar. Olasılık farkı \(c\) olan bir DL ayırt edicisi kabaca \(c^{-2}\) veri ister; 32 turda \(c<2^{-64}\) olursa codebook yoluyla kullanılamaz. SL-128 için \(c\) ölçülmemiştir.

### 2.5 Cebirsel saldırılar, derece, interpolation ve cube

Alzette'te tek doğrusal olmayan işlem olan 32-bit toplamanın cebirsel derecesi 31'dir; 4-tur Alzette'in her çıkış bitinde en az 32 dereceli bir monomial bulunur [9]. Boura–Canteaut, yinelenen permütasyonun bileşke derecesinin ters fonksiyonun derecesine de bağlı olduğunu gösterdi [15]. Dolayısıyla ARX'te "düşük derece" varsayımı kısa sürede geçersizleşebilir. Interpolation düşük dereceli/az terimli polinom temsillerine dayanır [16]; cube saldırısı seçilen açık-metin değişkenlerine göre derecesi düşük bir çıktı biti arar ve karmaşıklık dereceyle üstel büyür [17]. SL-128'in 128-bit bileşke derecesi ve küb boyutları ölçülmelidir; 32 turda düşük derece beklenmemelidir.

### 2.6 Impossible differential ve zero-correlation

Chakraborty–Hadipour–Nguyen–Eichlseder'in FSE 2025 çalışması, modüler toplamayı tam-addıcı kısıtlarıyla kodlayan, olasılık-1 kesik diferansiyel izlerini ve dolaylı çelişkileri arayan bir CP modeli verir [18]. Sonuçlar arasında 5-tur ChaCha, 4-tur SipHash/Chaskey ve 10-tur LEA imkânsız diferansiyelleri vardır. Daha önce Cui ve arkadaşları MILP aramasını modüler toplamaya genelleştirip HIGHT, SHACAL-2, LEA ve LBlock'a uygulamıştı [19]. Bunlar 32 turluk sonuç değildir.

Kavramlar farklıdır: imkânsız diferansiyel, belirli \((\Delta_{in},\Delta_{out})\) için olasılığın sıfır olmasıdır; sıfır-korelasyon, belirli doğrusal mask çifti için korelasyonun tam sıfır olmasıdır; integral, seçili küme üzerinde XOR toplamının sıfır olmasıdır. Sun ve arkadaşları, sıfır-korelasyon doğrusal hull'unun integral ayırt ediciye yol açtığını; imkânsız diferansiyellerin dual yapıların sıfır-korelasyon hull'larıyla eşleştiğini ispatladı [20]. Dolayısıyla dönüşümler denenebilir; kavramlar eşanlamlı değildir.

## 3. SL-128 için öncelikli ve uygulanabilir deneyler

1. **RX iz araması — yüksek öncelik, düşük maliyet.** [4]'teki kesin RXDP ile F'nin 5 toplamasını ve anahtar programı maskelerini modelle; \(k\in\{1,2,3,7,8,12,16,17,24,31\}\), 1–8 tur için en iyi izi ara. Aynı anahtar altında \(2^{20}\)–\(2^{24}\) çift, yaklaşık \(2^{-24}\) üstü sinyalleri görür. Kaba iyimser senaryo: toplam başına 3/4 ile 32 turda \((3/4)^{320}\approx2^{-133}\); bu tam codebook'tan bile kötüdür. Önce 4–8 turda deneysel doğrulama yap.

2. **İntegral / division property — yüksek öncelik, orta veri.** Kelime seviyesinde 9-tur deseni doğrula; F için [7]'deki taşıma-kısıtlı SAT/SMT modelini kur. Bir 32-bit kelimenin tüm \(2^{32}\) değeri 64 GiB ham veridir; akış hâlinde XOR alınabilir. 4/8-bit oyuncaklarla doğrula, sonra bit-tabanlı ara. Alzette'in 6 turda durması [9], 32 turda umudu düşürür; SL'ye özgü uzun iz bilinmiyor.

3. **Boomerang / rectangle — orta öncelik.** F'nin yüksek olasılıklı XOR diferansiyellerini ara; [11]'in GFS switch modelini uyarla. 4–7 turda \(2^{24}\) dörtlü makul başlangıç. 32 turda naif veri \(1/(p^2q^2)\) olur; bu kısa sürede \(2^{64}\)'ü aşar. BCT/sandwich kazancı ölçülmeli.

4. **Differential-linear — orta öncelik.** 4–6 turda F'nin diferansiyel ve doğrusal yaklaşımlarını birleştir, \(2^{20}\)–\(2^{24}\) örnekle korelasyonu ölç. 32 turda \(c^{-2}\) kuralı ve hızlı derece büyümesi umudu düşürür; [14]'ün hourglass yöntemi denenebilir.

5. **Cebirsel/cube/interpolation — düşük öncelik.** 4/8-bit oyuncaklarda ANF derecesi ve Möbius katsayılarını çıkar; küçük küplerle doygunluk testi yap. 32 turda tam derece beklenir; interpolation için düşük dereceli temsil yoktur. Yalnız indirgenmiş turda beklenmedik düşüş görülürse öne al.

6. **İmkânsız diferansiyel / ZC — düşük-orta öncelik.** [18]'in CP modelini 4–10 turda kur, [19] tarzı MILP ile çapraz doğrula. Anahtar kurtarma ayırt ediciden sonra gelir; bilinen ARX sonuçları 32 turun gerisindedir. [20]'nin dönüşümleri ucuz tutarlılık testidir.

## 4. Kaynakça

[1] D. Khovratovich, I. Nikolić. “Rotational Cryptanalysis of ARX.” FSE 2010. https://iacr.org/workshops/fse2010/content/slide/Rotational%20Cryptanalysis%20of%20ARX.pdf ; doi:10.1007/978-3-642-13858-4_19.

[2] T. Ashur, Y. Liu. “Rotational Cryptanalysis in the Presence of Constants.” IACR ToSC 2016(1):57–70. https://tosc.iacr.org/index.php/ToSC/article/view/535 ; doi:10.13154/tosc.v2016.i1.57-70.

[3] Y. Liu et al. “Rotational-XOR Cryptanalysis of Reduced-round SPECK.” IACR ToSC 2017(3):24–36. https://eprint.iacr.org/2017/1036 ; doi:10.13154/tosc.v2017.i3.24-36.

[4] A. Biryukov, B. Lambin, A. Udovenko. “Exact Formula for RX-Differential Probability Through Modular Addition for All Rotations.” FSE 2025 slides. https://iacr.org/submit/files/slides/2025/fse/fse2025/1_6/1_6_slides.pdf.

[5] Y. Todo. “Structural Evaluation by Generalized Integral Property.” EUROCRYPT 2015. https://eprint.iacr.org/2015/090.

[6] C. Boura, A. Canteaut. “Another view of the division property.” CRYPTO 2016. https://eprint.iacr.org/2016/554.

[7] L. Sun et al. “Automatic Search of Bit-Based Division Property for ARX Ciphers and Word-Based Division Property.” ASIACRYPT 2017. https://eprint.iacr.org/2017/860.

[8] H. Zhang, W. Wu. “Structural Evaluation for Generalized Feistel Structures and Applications to LBlock and TWINE.” INDOCRYPT 2015. https://link.springer.com/chapter/10.1007/978-3-319-26617-6_12.

[9] C. Beierle et al. “Alzette: a 64-bit ARX-box (feat. CRAX and TRAX).” CRYPTO 2020. https://eprint.iacr.org/2019/1378 ; doi:10.1007/978-3-030-56877-1_15.

[10] C. Blondeau, M. Minier. “Analysis of Impossible, Integral and Zero-Correlation Attacks on Type-II Generalized Feistel Networks Using the Matrix Method.” FSE 2015, 92–113. https://hal.science/hal-01199223.

[11] H. Hadipour et al. “Throwing Boomerangs into Feistel Structures: Application to CLEFIA, WARP, LBlock, LBlock-s and TWINE.” IACR ToSC 2022(3):271–302. https://tosc.iacr.org/index.php/ToSC/article/view/9858 ; doi:10.46586/tosc.v2022.i3.271-302.

[12] C. Cid et al. “Boomerang Connectivity Table: A New Cryptanalysis Tool.” EUROCRYPT 2018. https://eprint.iacr.org/2018/161.

[13] E. Biham et al. “The Rectangle Attack – Rectangling the Serpent.” EUROCRYPT 2001. https://eprint.iacr.org/2001/021.

[14] X. Gong et al. “Persistence of Hourglass(-like) Structure: Improved Differential-Linear Distinguishers for Several ARX Ciphers.” ASIACRYPT 2025 (major revision). https://eprint.iacr.org/2025/1667.

[15] C. Boura, A. Canteaut. “On the influence of the algebraic degree of \(F^{-1}\) on the algebraic degree of \(G \circ F\).” IEEE Trans. Information Theory 59(1), 2013. https://eprint.iacr.org/2011/503.

[16] T. Jakobsen, L. R. Knudsen. “The Interpolation Attack on Block Ciphers.” FSE 1997, 28–40. https://reo.nii.ac.jp/oja/ART0008586343/ ; doi:10.1007/BFb0052332.

[17] I. Dinur, A. Shamir. “Cube Attacks on Tweakable Black Box Polynomials.” EUROCRYPT 2009. https://eprint.iacr.org/2008/385.

[18] D. Chakraborty et al. “Finding Complete Impossible Differential Attacks on AndRX Ciphers and Efficient Distinguishers for ARX Designs.” FSE 2025. https://iacr.org/submit/files/slides/2025/fse/fse2025/3_29/3_29_slides.pdf ; doi:10.46586/tosc.v2024.i3.84-176.

[19] T. Cui et al. “New Automatic Search Tool for Impossible Differentials and Zero-Correlation Linear Approximations.” ePrint 2016/689. https://eprint.iacr.org/2016/689.

[20] B. Sun et al. “Links among Impossible Differential, Integral and Zero Correlation Linear Cryptanalysis.” CRYPTO 2015. https://eprint.iacr.org/2015/181.
