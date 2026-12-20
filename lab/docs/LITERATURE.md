# Sable Lab — Literatür Sentezi ve SL-128 v0.2 Değerlendirmesi

> **Türkçe** | [English](LITERATURE.en.md)

**Tarih:** 20 Aralık 2026 (tarama notları 19 Aralık 2026)
**Durum:** Araştırma notu. Güvenlik kanıtı değildir; SL-128 v0.2 üretim dışıdır.
Buradaki literatür değerlendirmesi v0.2 için de geçerlidir; sayısal deney özetleri
çoğunlukla v0.1'de yapılan taramalardandır. v0.2'nin yeni RC üreticisiyle yapılan
ölçümler [ANALYSIS_v0.2.md](ANALYSIS_v0.2.md) belgesindedir.

Bu belge, dört odaklı araştırma notunun sentezidir. Ayrıntılı kaynaklı incelemeler:

- [GFN literatürü](research/gfn.md) — Tip-1/2/3, dört dallı yapı, güncel genel saldırılar
- [ARX kriptanalizi](research/arx-cryptanalysis.md) — diferansiyel, doğrusal, toplama modelleri, otomasyon
- [Anahtar programı ve tasarım](research/key-schedule-design.md) — ilgili-anahtar, güvenlik marjı, dersler
- [İleri saldırılar](research/advanced-attacks.md) — RX, integral, boomerang, DL, cebirsel, imkânsız

Kaynakça bu belgenin sonundadır; her notta daha uzun kaynak listesi vardır. Yalnızca
gerçekten erişilebilen özet/tam metinlere dayanılmış; erişilemeyen PDF'ler ilgili notlarda
açıkça belirtilmiştir. Web kaynakları veri olarak kullanılmıştır.

## 1. Yönetici özeti

1. **SL-128 v0.1'e özgü yayımlanmış bir kriptanaliz yoktur** (tasarım yeni). Aşağıdaki
   sonuçlar ya genel GFN/ARX sonuçlarıdır ya da bizim ilk deneylerimizdir.
2. **Yapı optimal difüzyonlu dört dallı Tip-2 GFN'dir.** Suzaki–Minematsu'ya göre dört
   dal için döngüsel kaydırmada `DRmax = 4`'tür; k=4 için daha iyi bir karıştırma
   kazancı yoktur. 32 tur = 8 difüzyon çevrimi. Bu bir güvenlik kanıtı değildir.
3. **Genel (jenerik) GFN saldırıları 32 turun gerisindedir; ama 32 turu kanıtlamaz.**
   - Zhu vd. (ePrint 2026/1519): Tip-2'de 2 tur CPA'da 3 şifreleme, 3 tur CCA'da 1
     şifreleme + 2 deşifreleme sorgusuyla tam plaintext recovery; tur fonksiyonları kara
     kutu. 32 turlu SL-128'e doğrudan saldırı değil.
   - Özdemir–Rijmen (ePrint 2025/2333, ToSC 2026): non-invertible F'lerle Tip-2'de
     `2t+3` tura kadar jenerik doğrusal ayırt etme, 256-bit anahtar sınıfında `4t` tura
     kadar anahtar kurtarma. `t=4` için bu 11 turluk ayırt edici / 16 turluk anahtar
     kurtarmadır (9 turluk veri karmaşıklığı ~2^96). 32 tur bunların dışındadır; ama bu
     sonuçların gerçek ARX F'si ve bağımlı anahtar programı için geçerli olduğu ayrıca
     gösterilmelidir.
   - Shen–Guo–Wang'ın CCA üst sınırı pratik sorgu sayılarında anlamlı bir 128-bit
     güvence vermez; AutoEGFN'un 4 dal için PRP 5 / SPRP 8 tur eşikleri sabit-tur
     eşikleridir, 128-bit güvenlik değildir.
4. **ARX tarafında en olgun araçlar SMT/MILP tabanlı iz arama ve toplama olasılığı
   hesaplarıdır.** CASCADA (ArxPy'nin selefi) ile sabit anahtarlı SL-128 modelimiz
   kuruldu. v0.1'de ilk sonuç: 2 turda, x0'a 0x80000000 farkı veren bir karakteristik
   ağırlık tahmini **7** olan bir aday karakteristik bulundu ve ampirik olasılığı
   ~0.0077 ölçüldü. v0.2'de aynı aday için 705/100000≈0.00705 ölçüldü
   ([ANALYSIS_v0.2.md](ANALYSIS_v0.2.md)). v0.1'de 3 tur için de ağırlık tahmini **26.313** olan bir aday bulundu
   (839 s); ancak bu aday ampirik sınamada **0/2^32** eşleşme verdi (model beklentisi
   ≈51.5). Yani 3-tur adayı doğrulanamadı; CASCADA'nın ağırlık modeli bu devre için
   yaklaşıktır (`ch_model.error()` ≈ 7.94 > 0) ve bağımlılıkları kaçırmış olabilir.
   Bu yüzden "bulunan aday" denmeli, ayırt edici olarak kullanılmamalıdır. 2-tur
   adayı ampirik olarak doğrulanmıştır; hiçbiri 32 turu tehdit etmez.
5. **F non-injektiftir** (v0.1'de çakışma örneği: sabit anahtarda
   `F(0x0000d51c) = F(0x0000e876)`; v0.2'de farklı anahtarlarla yine çakışma bulunur,
   ör. `F(0x0001594b)=F(0x00018a2c)`). Bu, bijectif S-box'a dayanan integral/aktif S-box
   argümanlarının SL-128'e taşınamayacağını gösterir; jenerik saldırı modelleri zaten
   non-invertible F'leri kapsar. Non-bijectivity tek başına kırılma değildir.
6. **Ampirik RX taraması (α=0, 1–3 tur, 9 dönme, 20k örnek/konfigürasyon) sinyal
   vermedi.** Bu yalnızca o örneklem ve başlangıç farkı içindir; anahtar programıyla
   birlikte tam RX/ilgili-anahtar iz araması yapılmadı.
7. **Anahtar programı en az incelenmiş yüzeydir.** Her `key_mix_pass` ve 256-bit iç
   durum geçişi tersinirdir (F güncellenen `s[j]`'yi okumaz); ancak 34×128-bit çıkarımın
   eşdeğer anahtar çakışmaları ve anahtar programına yönelik ilgili-anahtar/zayıf-anahtar
   saldırıları araştırılmadı. HIGHT ve LEA örnekleri, iyi çığın yapısal anahtar
   zayıflıklarını elemediğini gösterir.
8. **Sonuç: 32 tur için bilinen bir kırılma yok diyebiliriz; "32 tur güvenlidir" diyemeyiz.**
   Bu hat araştırma amaçlıdır ve üretim Sable'a alınmaz.

## 2. Saldırı ve savunma tipleri

| Saldırı ailesi | Ne yapar / kaynak | SL-128 v0.1'e uygulanabilirlik | Savunma / araştırma tutumu |
|---|---|---|---|
| Jenerik GFN plaintext recovery | Düşük turlu Tip-1/2 GFN'de kara kutu F ile tam plaintext kurtarma; Zhu vd. ePrint 2026/1519 | Yalnız 2–3 tur; 32 tur dışında | Tur sayısını yeterli tut; düşük tur iddialarını test etmek ders niteliğinde |
| Jenerik çok boyutlu doğrusal | Non-invertible F'lerle 2t+3 tur ayırt etme, 4t tur anahtar kurtarma; Özdemir–Rijmen ePrint 2025/2333 | t=4: 11 tur ayırt edici, 16 tur anahtar kurtarma; 32 tur dışında, F bağımsızlığı varsayar | İndirgenmiş turlarda 11–16 tur aralığını test et; gerçek F'nin sapmasını ölç |
| GFN PRP/SPRP kanıtları | Hoang–Rogaway CRYPTO 2010; Shen–Guo–Wang ToSC 2020; AutoEGFN ePrint 2026/1057 | Rastgele/bağımsız F varsayımı; sınırlar pratikte zayıf, eşikler 128-bit garanti değil | Kanıtları "saldırı bulunamadı" ile karıştırma; yalnızca bağlam olarak kullan |
| Yapısal difüzyon analizi | Suzaki–Minematsu FSE 2010; Tip-2 dört dal `DRmax=4`, optimal shuffle | SL-128'de kelime bağımlılığı 4 turda tam; bit düzeyi karışma değil | Daha fazla tur = daha fazla çevrim; "tam difüzyon"u güvenlik marjı sayma |
| Diferansiyel kriptanaliz (XOR) | Toplama taşıma olasılıkları (Lipmaa–Moriai 2001; Wallén 2003; Azimi vd. 2020; Fu vd. 2016; Window Heuristic ePrint 2024/1743) | 2 turda ağırlık tahmini 7 aday iz (ampirik p≈2^-7); 3 turda ağırlık tahmini 26.31 adayı ampirik sınamada 0/2^32 → doğrulanamadı. 32 turda bilinen iz yok | Aday izleri ampirik ağırlıkla doğrula; model hatası >0; 3-tur adayı geçersiz/çok düşük olasılıklı; daha uzun turlar için araç geliştir |
| Doğrusal kriptanaliz / linear hull | Wallén 2003; Fu vd. 2016; Mouha–Preneel Salsa için Markov uyarısı | Henüz SL-128 üzerinde yapılmadı | CASCADA `LinearMask` modeli ile takip; korelasyonları örneklemeyle doğrula |
| Rotational / rotational-XOR (RX) | Khovratovich–Nikolić FSE 2010; Khovratovich vd. ePrint 2015/095; Ashur–Liu ePrint 2016/826; Liu vd. ePrint 2017/1036; Biryukov vd. FSE 2025 RXDP | Aynı anahtar, α=0 ampirik tarama 1–3 turda sinyal yok. F'de anahtarlar da döndürülürse r=±1'de ~2^-9 eşleşme gözlendi; anahtar programı dönme-simetrik değil | Kesin RXDP ve anahtar programı maskeleriyle SMT araması; "her toplama 3/8" diye çarpma |
| Boomerang / rectangle | Cid vd. BCT ePrint 2018/161; Hadipour vd. ePrint 2022/745 (CLEFIA 9 tur); Wang vd. ePrint 2023/202 | Yapılmadı; CLEFIA sayıları SL-128'e taşınamaz | Önce F'nin yüksek olasılıklı diferansiyelleri; GFS switch modeli; 4–7 tur dörtlü deneyleri |
| Integral / division property | Todo 2015; Boura–Canteaut 2016; Sun vd. ARX 2017; Zhang–Wu: Tip-2 integral alt sınırı 2m+1=9 tur; Alzette 2019/1378 (6 turda durur) | Yapılmadı; bijectif olmayan F nedeniyle klasik saturation argümanları geçersiz; 32-bit kelime tam uzayı 2^32 veri | Kelime/bit tabanlı division property; küçük sürümle doğrula; 32 turda maliyet yüksek |
| Differential-linear / DL | Beierle vd. ePrint 2020/775; Gong vd. ePrint 2025/1667 (houglass) | Yapılmadı; c^-2 veri kuralı 32 turda hızlıca 2^64'ü aşar | 4–6 turda F'nin DL korelasyonunu ölç; yalnız umut verirse ilerlet |
| Cebirsel / cube / interpolation | Alzette 2019/1378; Boura–Canteaut 2013; Dinur–Shamir 2008 | Yapılmadı; ARX'te derece hızla büyür | 4/8-bit oyuncakta ANF/derece çıkar; 32 turda düşük derece bekleme, olsa bile maliyet yüksek |
| İmkânsız diferansiyel / zero-correlation | Chakraborty vd. ToSC 2024; Cui vd. ePrint 2016/689; Blondeau–Minier FSE 2015 | Yapılmadı; modüler toplamayı tam modelleyen CP/SAT gerekir | 4–10 turda araç dene; integral/DL dönüşümleriyle çapraz kontrol |
| Anahtar programına yönelik ilgili-anahtar / zayıf anahtar | Slide (Biryukov–Wagner 1999); HIGHT tam-tur related-key (Koo vd. 2011); LEA related-key (Azimi vd. 2020); Grassi vd. weak-key AES ePrint 2019/852 | Yapılmadı; en öncelikli yapısal yüzey. Tüm 34 blokta tek bit değişimi her tur anahtarını değiştiriyor ve çığ iyi görünüyor; bu yeterli değil | Anahtar durumu için SMT eşdeğerlik/çakışma, RC tekrarı, sabit nokta/çevrim, slayt, XOR/toplamsal/RX fark izleri |
| Uygulama / yan kanal | ARX sabit dönmeli, tablo yok; ancak derleyici/CPU davranışı ölçülmedi | Bu literatür turunda kapsam dışı | `dudect`, sabit zamanlılık, sır sıfırlama, anahtar bellek kilidi ayrı iş paketi |

## 3. Literatürden çıkan savunma ilkeleri

- **Tur marjını kanıtla değil, en iyi saldırı + marjla gerekçelendir.** NISTIR 8319
  güvenlik marjını bilinen en iyi saldırıların ötesindeki ekstra turlar olarak tanımlar;
  tek sayıya indirgenemez. En iyi ulaşılan tur `r*` ölçülmeden 32 tur "güvenli" denmez.
- **Yapısal argümanları doğru model için kullan.** Wide-trail SPN'lere aittir, ARX'e
  doğrudan uygulanmaz. SPARX kendi Long Trail stratejisini kendi yapısı için kurar.
  GFN teoremleri tur fonksiyonunu rastgele/bağımsız varsayar; bizim F'miz ne bağımsız ne
  de rastgele bir fonksiyondur.
- **İyi çığ ve yüksek anahtar duyarlılığı güvenlik değildir.** Anahtar programı için
  zayıf anahtar sınıfları, eşdeğer anahtarlar, slayt ve ilgili-anahtar farkları ayrıca
  aranmalıdır.
- **Bulguyu doğrula.** SMT'nin verdiği teorik ağırlık bağımsızlık varsayımıyla sapabilir;
  ampirik olasılık (binlerce rastgele çift) ve birden fazla anahtarla sınama gerekir.
  CASCADA'nın `empirical_ch_weight` sakınımı vardır; bizim ayrı Python doğrulamamız
  2-tur izi için ~0.00777 buldu (teorik 2^-7 = 0.0078125).
- **Negatif sonuç da sonuçtur ve sınırı yazılır.** "Bu örneklemde/araçta bulunamadı"
  ifadesi "güvenli" değildir.

## 4. Bu turda yapılan yeni deneylerin özeti

Ayrıntılar [ANALYSIS.md](ANALYSIS.md) güncellemesinde. Kısa liste:

- Çok örnekli çığ: 32 anahtar/blokta düz metin tam-tur ortalaması **63.893/128**
  (örnek ortalamaları 63.094–64.508); 8 anahtar/blokta anahtar çığı **64.065/128**;
  tur ortalaması 1→8.412, 4→55.372, 5→63.577, sonrası ~64.0.
- 128×128 bit etki matrisi (1 sabit anahtar, 64 rastgele blok): ortalama **0.5000**,
  min 0.2500, max 0.7344, std 0.0626; <0.40: 845 hücre, >0.60: 880 hücre. Rastgele
  Binom(64, 0.5) beklentisiyle uyumlu; aykırı bir yapı görülmedi.
- F tek-bit fark taraması (6k örnek/fark; 9 ayrı anahtarla MSB farkı): `Δx=0x80000000`
  için en olası çıktı farkı `0x80c488c0`, p≈0.006–0.009 (anahtardan büyük ölçüde
  bağımsız görünüyor). Bu, 2-tur izinin (ağırlık 7) temelidir.
- CASCADA ile sabit anahtar modelinde **2 turda ağırlık tahmini 7** olan aday:
  `(80000000,0,0,0) → (0,0,80000000,80c488c0)`. 100.000 örnekte 777 eşleşme
  (p≈0.00777); dört rastgele anahtarda da ~0.0073–0.0081. 2-tur girişi x1 MSB olan
  hedefli arama ağırlık tahmini ~27.23 olan aday buldu (girdi farkı tüm kelimeler
  için sabitlendi). Model hatası >0 olduğundan bunların optimal olduğu gösterilmedi.
- F çakışması: ilk tur anahtarıyla `F(0x0000d51c)=F(0x0000e876)=0x99e0c2f1`; yani F
  non-injektif. Global dönme simetrisi (aynı anahtar, döndürülmüş girdi) 1–3 tur RX
  α=0 taramasında görülmedi.
- CASCADA optimal arama (tüm girdi farkları üzerinden) 2 tur için 5+ dakikada
  tamamlanmadı; sabit girdi farkı ile 2 tur 1–5 saniyede bulundu. 3 tur için bulunan
  aday (ağırlık tahmini 26.313) `trail_verify` ile 2^32 örnekte **0 eşleşme** verdi
  (model beklentisi ≈51.5) → doğrulanamadı; ayrıntı ANALYSIS.md §8.5. 1 tur RX SMT
  araması tamamlanmadı.

## 5. Öncelikli sonraki adımlar (literatür sentezinden)

1. **3–8 tur diferansiyel izler:** CASCADA ile sabit girdi farkları için ağırlık
   araması; iz ağırlıklarının ampirik doğrulaması; farklı anahtarlarla başarı oranı.
2. **Doğrusal izler / zero-correlation:** CASCADA `LinearMask` modeli; bağımsızlık
   varsayımının ampirik sınaması.
3. **RX/anahtar programı:** F ve anahtar programı için RXDP modelleri; sabit anahtar
   maskeleriyle SMT iz araması; ilgili-anahtar farkları (XOR, toplamsal, RX).
4. **İntegral / division property:** ARX toplamasını modelleyen bit-tabanlı araç;
   önce küçük sözcüklerle doğrula; 32-bit kelime için veri maliyetini raporla.
5. **Jenerik GFN saldırılarının sınırı:** Özdemir–Rijmen tarzı çerçevenin 11–16 tur
   aralığındaki varsayımlarını gerçek SL-128 F'siyle karşılaştır; bağımlılık sapması
   ölçülmeden "32 tur güvenli" denmez.
6. **Tasarım değişikliği ancak kanıtla:** Şu an v0.1 için yapılmış bir kırılma yok;
   bu yüzden tasarımı değiştirmek için kriptanalitik gerekçe de yok. Bulunan 2-tur izi
   ve istatistikler v0.2 tasarımı için değil, analiz araçlarını doğrulamak ve tur
   marjını ölçmek içindir. Bir sonraki sürüm ancak yeni bir zayıflık veya daha iyi bir
   yapı gerekçesiyle çıkarılır.

## 6. Kaynakça (öne çıkanlar)

Tam listeler dört araştırma notundadır. Buradaki URL'ler erişim tarihi 19–20 Aralık 2026.

### GFN

1. Zhu, Shi, Yang, Yang — *Classic Full Plaintext Recovery Attacks on Low Round
   Generalized Feistel Networks*, ePrint 2026/1519.
   https://eprint.iacr.org/2026/1519
2. Özdemir, Rijmen — *Analysis of Diffusion Properties in Generalized Feistel Ciphers
   under Multidimensional Linear Cryptanalysis*, ePrint 2025/2333 (ToSC 2026).
   https://eprint.iacr.org/2025/2333
3. Chen, Guo, Li, Peng, Lei, Zeng, Wang — *Computer-Aided Proof for Extended
   Generalized Feistel Networks*, ePrint 2026/1057 (ToSC 2026).
   https://eprint.iacr.org/2026/1057
4. Shen, Guo, Wang — *Improved Security Bounds for Generalized Feistel Networks*,
   ToSC 2020(1):425–457, ePrint 2020/285. https://eprint.iacr.org/2020/285
5. Hoang, Rogaway — *On Generalized Feistel Networks*, CRYPTO 2010, ePrint 2010/301.
   https://eprint.iacr.org/2010/301
6. Suzaki, Minematsu — *Improving the Generalized Feistel*, FSE 2010.
   https://link.springer.com/chapter/10.1007/978-3-642-13858-4_2
7. Zhang, Wu — *Structural Evaluation for Generalized Feistel Structures and
   Applications to LBlock and TWINE*, INDOCRYPT 2015.
   https://link.springer.com/chapter/10.1007/978-3-319-26617-6_12
8. Hadipour, Nageler, Eichlseder — *Throwing Boomerangs into Feistel Structures*,
   ePrint 2022/745. https://eprint.iacr.org/2022/745
9. Wu, Wang — *Automatic Search of Truncated Impossible Differentials for
   Word-Oriented Block Ciphers*, ePrint 2012/214. https://eprint.iacr.org/2012/214

### ARX, iz arama ve araçlar

10. Lipmaa, Moriai — *Efficient Algorithms for Computing Differential Properties of
    Addition*, FSE 2001, ePrint 2001/001. https://eprint.iacr.org/2001/001
11. Azimi, Ranea, Salmasizadeh, Mohajeri, Aref, Rijmen — *A Bit-Vector Differential
    Model for the Modular Addition by a Constant*, ASIACRYPT 2020, ePrint 2020/1025.
    https://eprint.iacr.org/2020/1025
12. Fu, Wang, Yu, Sun — *MILP-Based Automatic Search Algorithms for Differential and
    Linear Trails for Speck*, FSE 2016, ePrint 2016/407.
    https://eprint.iacr.org/2016/407
13. Bellini, Gérault, Grados, Peyrin — *The Window Heuristic: Automating Differential
    Trail Search in ARX Ciphers*, CT-RSA 2025, ePrint 2024/1743.
    https://eprint.iacr.org/2024/1743
14. Dinu, Perrin, Udovenko, Velichkov, Großschädl, Biryukov — *Design Strategies for
    ARX with Provable Bounds: SPARX and LAX*, ASIACRYPT 2016, ePrint 2016/984.
    https://eprint.iacr.org/2016/984
15. Ranea, Rijmen — *CASCADA*, IET Information Security 2022, ePrint 2022/513.
    https://eprint.iacr.org/2022/513 ; kod: https://github.com/ranea/CASCADA
16. Bellini vd. — *CLAASP: a Cryptographic Library for the Automated Analysis of
    Symmetric Primitives*, SAC 2023, ePrint 2023/622. https://eprint.iacr.org/2023/622
17. Beaulieu vd. — *Notes on the design and analysis of SIMON and SPECK*,
    ePrint 2017/560. https://eprint.iacr.org/2017/560
18. Abed, List, Lucks, Wenzel — *Cryptanalysis of the Speck Family of Block Ciphers*,
    ePrint 2013/568. https://eprint.iacr.org/2013/568
19. Mouha, Preneel — *Towards Finding Optimal Differential Characteristics for ARX:
    Application to Salsa20*, ePrint 2013/328. https://eprint.iacr.org/2013/328
20. CryptoSMT: https://github.com/kste/cryptosmt ; ArxPy: https://github.com/ranea/ArxPy
    (README: ArxPy 0.3'ün CASCADA tarafından geçersiz kılındığı belirtilir)

### Rotational-XOR, DL, integral, boomerang, cebirsel

21. Khovratovich, Nikolić — *Rotational Cryptanalysis of ARX*, FSE 2010.
    https://doi.org/10.1007/978-3-642-13858-4_19
22. Khovratovich, Rechberger, Savelieva, Tischhauser — *Rotational Cryptanalysis of
    ARX Revisited*, FSE 2015, ePrint 2015/095. https://eprint.iacr.org/2015/095
23. Ashur, Liu — *Rotational Cryptanalysis in the Presence of Constants*,
    ePrint 2016/826. https://eprint.iacr.org/2016/826
24. Liu, De Witte, Ranea, Ashur — *Rotational-XOR Cryptanalysis of Reduced-round
    SPECK*, ePrint 2017/1036. https://eprint.iacr.org/2017/1036
25. Biryukov, Lambin, Udovenko — *Exact Formula for RX-Differential Probability
    Through Modular Addition for All Rotations*, FSE 2025 slaytları.
    https://iacr.org/submit/files/slides/2025/fse/fse2025/1_6/1_6_slides.pdf
26. Todo — *Structural Evaluation by Generalized Integral Property*, EUROCRYPT 2015,
    ePrint 2015/090. https://eprint.iacr.org/2015/090
27. Sun vd. — *Automatic Search of Bit-Based Division Property for ARX Ciphers and
    Word-Based Division Property*, ASIACRYPT 2017, ePrint 2017/860.
    https://eprint.iacr.org/2017/860
28. Hu, Yap — *Perfect Monomial Prediction for Modular Addition*, ToSC 2024(3).
    https://doi.org/10.46586/tosc.v2024.i3.177-199
29. Beierle vd. — *Alzette: a 64-bit ARX-box*, CRYPTO 2020, ePrint 2019/1378.
    https://eprint.iacr.org/2019/1378
30. Wang, Wang, Sun — *SAT-aided Automatic Search of Boomerang Distinguishers for ARX
    Ciphers*, ToSC 2023, ePrint 2023/202. https://eprint.iacr.org/2023/202
31. Chakraborty vd. — *Finding Complete Impossible Differential Attacks on AndRX
    Ciphers and Efficient Distinguishers for ARX Designs*, ToSC 2024(3).
    https://doi.org/10.46586/tosc.v2024.i3.84-176
32. Gong vd. — *Persistence of Hourglass(-like) Structure: Improved Differential-Linear
    Distinguishers for Several ARX Ciphers*, ASIACRYPT 2025, ePrint 2025/1667.
    https://eprint.iacr.org/2025/1667

### Anahtar programı, tasarım ilkeleri

33. Mouha — *Review of the Advanced Encryption Standard*, NISTIR 8319, 2021.
    https://doi.org/10.6028/NIST.IR.8319
34. Turan — *Design Trends in Lightweight Ciphers*, 2024 (NIST PDF).
    https://tsapps.nist.gov/publication/get_pdf.cfm?pub_id=932406
35. Huang, Lai — *Revisiting key schedule's diffusion in relation with round
    function's diffusion*, Designs, Codes and Cryptography 73(1), 2014.
    https://doi.org/10.1007/s10623-013-9804-9
36. Biryukov, Wagner — *Slide Attacks*, FSE 1999.
    https://doi.org/10.1007/3-540-48519-8_18
37. Koo, Hong, Kwon — *Related-Key Attack on the Full HIGHT*, ICISC 2010.
    https://doi.org/10.1007/978-3-642-24209-0_4
38. Grassi vd. — *Weak-Key Distinguishers for AES*, SAC 2020, ePrint 2019/852.
    https://eprint.iacr.org/2019/852
39. Klinec vd. — *Large-scale Randomness Study of Security Margins for 100+
    Cryptographic Functions*, SECRYPT 2022.
    https://doi.org/10.5220/0011267600003283

## 7. İkinci tarama ekleri — 20 Aralık 2026, ikinci aşama

Aşağıdaki üç yeni not, birinci sentezdeki boşlukları kapatmak için yazıldı. Önceki
notlarla birlikte okunmalıdır.

- [linear-cryptanalysis.md](research/linear-cryptanalysis.md) — Wallén/Dehnavi/Kaplan
  modüler toplama doğrusal olasılıkları; CASCADA `LinearMask`, linear hull, zero-
  correlation, Özdemir–Rijmen. **Kritik uygulama bulgusu:** CASCADA'nın doğrusal
  modülü sabit eklemeli `BvAdd_{·,c}` için kısmi model sağlamaz; F'deki `x+k0` ve ilk
  `u+k1` sabit toplamaları bu yüzden sayısal sabit gömülü olarak modellenemez
  (`ValueError: Linear PartialOpModel ... not implemented`). Özel bir
  `LinearModelBvAddCt` yazılmadan CASCADA doğrusal SMT araması yapılamaz. Ayrıca
  CASCADA tek izi optimize eder, linear hull toplamını vermez. Bizim ampirik tek-bit
  taramamız bu boşluğun yalnız kaba bir ilk taramasıdır; N=100k'da random düzeyi
  ~0.014'tür, dolayısıyla yalnız bunun üstündeki güçlü sinyalleri eler.
  Yeni kaynaklar: Wallén 2003, Dehnavi vd. ePrint 2015/026, Kaplan vd. ePrint
  2026/775, Ashur–Rijmen ePrint 2016/088, Bogdanov–Rijmen ePrint 2011/123, Lv vd.
  DCC 2024, CLAASP ePrint 2023/622.
- [integral-algebraic.md](research/integral-algebraic.md) — Todo division property,
  Boura–Canteaut, Sun vd. ARX bit-tabanlı arama, Hu–Yap "perfect monomial
  prediction" (ToSC 2024). Zhang–Wu'nun Tip-2 için `2m+1=9` değeri (m=4) bir
  **yapısal ayırt edici uzunluğu alt sınırıdır; 32 turun güvenlik marjı değildir.**
  Alzette 6 turda 16 dengeli bit (CRYPTO 2020), HIGHT 19 turluk integral
  karakteristiği; sabit anahtar altında SL-128'de 32 turda 320 toplama vardır
  (192'si değişken–değişken); 2^32 blok = 64 GiB ham veri. 2^16/2^24 kübler
  yalnız sınırlı ampirik kanıttır. CASCADA integral/MP/ANF motoru değildir.
  Güncel: CLAASP-MP ePrint 2026/735, Split-and-Cancel ePrint 2026/1402 (ön baskı),
  Zhang vd. EUROCRYPT 2026, Beierle vd. integral anahtar kurtarma uyarısı
  (EUROCRYPT 2026). Bizim `integral_probe` deneyimiz 16-bit/20-bit alt uzaylarla
  4 tura kadar sabit olmayan dengeli kelimeler gösterdi, 5–10 turda göstermedi;
  tam 32-bit kelime taranmadı, division-property ispatı yapılmadı.
- [related-key-followup.md](research/related-key-followup.md) — HIGHT üzerine
  Aralık 2026 ön baskısı (Chai–Fan ePrint 2026/3341) toplamsal anahtar programı
  periyodikliğinden tam-tur related-key boomerang saldırısı iddia eder (2^103
  zayıf anahtar sınıfı, 2^65 şifreleme; tam tur modellemeye dayanır, 25 turda
  indirgenmiş doğrulama vardır). Azimi vd. 2022 TEA'nın eşdeğer anahtarlarını
  otomatik bulur; LEA/XTEA/HIGHT'ta zayıf-anahtar izleri sınırlı sınıflardadır.
  Roh 2023 ve Xu vd. 2022, ARX'te Markov bağımsızlık varsayımının ve yayımlanmış
  bazı izlerin geçerliliğini sorgular. Bizim bulgumuz: `key_mix_pass` tersinirdir
  (2000/2000 test), fakat `RC(4)=RC(39)=0x0747f649` tur sabiti tekrarı vardır;
  293 yapılandırılmış anahtarda 34 blokta tekrar/sıfır blok görülmedi (dar
  örneklem). CASCADA related-key cipher modeli (`round_based_cipher_ch_search`)
  mevcut; tam 34 blokluk anahtar programıyla optimize ağırlık araması ağırdır
  (544 F, ~3808 anahtar programı toplaması). Yeni kaynaklar: ePrint 2026/3341,
  DCC 2022 bit-vector makalesi, IEEE Access 2023, ePrint 2022/135, ePrint
  2026/1633, ePrint 2024/315.
