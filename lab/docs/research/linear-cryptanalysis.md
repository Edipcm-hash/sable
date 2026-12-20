# SL-128 v0.1: Doğrusal ve Zero-Correlation Kriptanaliz — Kaynaklı Araştırma Notu

> **Türkçe** | [English](linear-cryptanalysis.en.md)

**Erişim:** 20 Aralık 2026. **Durum:** Araştırma notu; SL-128 v0.1 üretim dışıdır ve bu not güvenlik kanıtı değildir.

## 1. Özet

SL-128 v0.1 için yayımlanmış doğrusal veya zero-correlation kriptanaliz yoktur. Bu not literatürü, CASCADA kaynağını ve küçük bir deneyi birleştirir. En önemli uygulama bulgusu: **CASCADA'nın doğrusal modülü, sabit bir kelimenin modüler toplamaya eklenmesini doğrudan modellemiyor.** F ise `u=x+k0` ve ilk güncellemede `u=u+k1` olmak üzere iki sabit toplama içeriyor; anahtarları sayısal sabit olarak gömen bir `LinearMask` modeli bu nedenle kurulamaz. Bu eksik giderilmeden alınacak “doğrusal iz yok” sonucu anlamsızdır. F'nin 32×32 tek-bit taraması düşük maliyetli bir doğrulama deneyidir; 128×128 tam-şifre taraması 32 tur için uygun bir ilk saldırı değildir. 32 turda bilinen bir doğrusal kırılma yoktur; bu, güvenlik kanıtı değildir.

## 2. Kaynaklı bulgular

### 2.1 Toplama, doğrusal iz ve hull

Wallén, modüler toplamanın doğrusal yaklaşımlarını taşıma fonksiyonu üzerinden inceler ve korelasyonları verimli hesaplayan bir algoritma verir [1]. Dehnavi vd. daha açık bir kapalı formül sunar [2]. Kaplan vd.'nin 2026 ön baskısı yüksek bitlere doğru taşıma olasılığının 1/2'ye yaklaştığını, bunun doğrusal yaklaşımları etkilediğini ve LAT/DDT kurma algoritmalarını anlatır [3]. Taşımalar bit konumuna bağlıdır; tek bir “toplama biası” yoktur. Fu vd.'nin ARX'e özgü MILP yöntemi, girdi ve turların bağımsızlığı altında toplamanın doğrusal yaklaşımlarını eşitsizliklerle modeller [4]; ağırlık bu varsayıma duyarlıdır.

CASCADA'da `LinearMask` “yayılma olasılığı” olarak **mutlak korelasyonu** kullanır. Ağırlık `w=-log₂|C|`; dolayısıyla bir karakteristiğin `ch_weight=w` değeri yaklaşık `|C|=2⁻ʷ` demektir [5]. Bu, diferansiyel ağırlıkla aynı ölçek değildir. Tek bir izin korelasyonu yerel korelasyonların işaretli çarpımıdır. Sabit anahtarda, aynı giriş/çıkış maskelerini kullanan bütün izler işaretleriyle toplanır: `C_K(α,β)=Στ (±)Cτ`. Ashur–Rijmen linear hull'un tek turda bile oluşabileceğini, tek-iz korelasyonunu hull korelasyonu sanmanın veri karmaşıklığını ve Matsui Algoritma 1 başarısını yanlış tahmin edebileceğini gösterir [6]. Uygun Markov/bağımsız-anahtar modelinde beklenen potansiyel `E_K[C_K(α,β)²]=Στ Cτ²` olur. CASCADA tek izi optimize eder; hull toplamını veya sabit anahtarın işaretli hull'unu vermez. SL-128'in anahtar programı bağımsız tur anahtarları üretmediğinden bu ortalama yalnız heuristic bir yaklaşımdır.

### 2.2 CASCADA `LinearMask`: sabit anahtar kelimeleri ve tuzaklar

F'de ilk `u=x+k0` ve ilk döngüdeki `u=u+k1` sabit toplamadır; kalan üç `u=u+v` değişkenler arasındadır. CASCADA master kaynağında `LinearModelBvAdd` iki değişkenli `BvAdd` içindir; `BvAdd_{·,c}` biçimindeki kısmi işlem için doğrusal model yoktur [5]. Yerel deneyde `x+Constant(k)` içeren bir `LinearMask` modeli oluşturmak `ValueError: Linear PartialOpModel of BvAdd_{·, 0x…} is not implemented` hatası verdi. Sabitleri “sadece modele gömülü” bırakmak yetmez; model kurulmaz. Sabit bir toplamanın korelasyonu sabitin değerine bağlı olabilir. Çözüm, sabit `c`'ye parametreli bir `LinearModelBvAddCt` modelini Wallén tarzı taşıma otomatonuyla kurup CASCADA'ya kaydetmek ve 4–8 bitlik tam LAT ile doğrulamaktır.

Anahtarı sembolik bir değişken yapıp maskesini sıfıra sabitlemek **sabit toplama modeli değildir**: bu, değişken anahtar üzerinden ortalamalı iki-değişkenli toplamadır. Örneğin aynı model, `x+5`'in kesin LSB ilişkisini weight 0 olarak kabul etmez. Serbest anahtarlı model yalnız “anahtar-ortalamalı” aday üretimi içindir; adaylar gerçek sabit anahtarlarla ölçülmelidir. Olağan tek-anahtar veri izinde anahtar değişkenlerinin maskeleri sıfırdır; `EncryptionChModel`'in serbest `mk*` maskeleri anahtar bitlerini de yaklaşıma katar ve sıradan veri izi değildir. `var_prop2ct_prop` ise anahtar değeri değil **maske** sabitler: giriş/çıkışın bütün kelimelerini açıkça vermezseniz diğerleri serbest kalır; sabitlenen maske modelde yoksa eksik-değişken uyarısı/hatası alınır. Aşikâr sıfır çözümünü `exclude_zero_input_prop=True` ile dışlayın. Özel model kaydından sonra API iskeleti:

```python
from cascada.linear.mask import LinearMask
from cascada.linear.chmodel import ChModel
from cascada.smt.chsearch import ChFinder, ChModelAssertType
# SL128Lin: sabit eklemeli BvAdd için özel LinearModelBvAddCt kayıtlı olmalı
cm = ChModel(SL128Lin, LinearMask, ["x0", "x1", "x2", "x3"])
f = ChFinder(cm, ChModelAssertType.ValidityAndWeight, "z3",
    var_prop2ct_prop={cm.input_mask[0]: LinearMask(0x80000000),
                      cm.output_mask[0]: LinearMask(0x80000000)},
    exclude_zero_input_prop=True)
ch = next(f.find_next_ch_increasing_weight(0))
print(ch.ch_weight, ch.input_mask, ch.output_mask)
```

### 2.3 GFN'de çok boyutlu doğrusal, zero-correlation ve araçlar

Özdemir–Rijmen, Tip-1, Tip-2 ve U-Tip-1 GFN'lerde non-invertible tur fonksiyonlarıyla key-independent çok boyutlu doğrusal izleri birleştirir [7]. Tip-2 için jenerik ayırt etme sınırı `2t+3`, anahtar kurtarma sınırı `4t` turdur; sonuç dal permütasyonundan bağımsızdır. `t=4` için bunlar 11 ve 16 turdur. Bu genel sınır bağımsız tur fonksiyonları varsayar; SL-128'in ARX F'sini, sabitlerini veya bağımlı anahtar programını kanıtlamaz. 32 tur dışındadır.

Zero-correlation, korelasyonu bütün anahtarlarda tam sıfır olan doğrusal hull'ları kullanır; Bogdanov–Rijmen bunu biçimselleştirip AES, Feistel ve CLEFIA gibi yapılarda örnekler verir [8]. Chakraborty vd. ARX/AndRX'te dolaylı çelişkileri kapsayan CP yöntemiyle zero-correlation ayırt edicileri arar [9]. Lv vd. FWT'yi son-tur anahtar kurtarmada kullanan, KATAN ve SPARX'e uygulanan bir yöntem sunar [10]. Açık kaynak araçlar: MIT lisanslı CASCADA (Python/pySMT; doğrusal, zero-correlation ve diğer modlar) [5] ile GPLv3, SageMath tabanlı CLAASP (DAG bileşenlerinden SAT/SMT/CP/MILP modelleri ve istatistiksel testler) [11].

## 3. SL-128 için somut ve düşük maliyetli deney önerileri

**P0 — F'nin tek-bit ampirik taraması (mantıklı, önce bu).** F 32 bit giriş/çıkışlıdır: `32×32=1024` çift vardır, 128×128 değil. Her `(k0,k1)` için `N` rastgele `x` alıp `S=Σ(-1)^{α·x⊕β·F(x)}`, `Ĉ=S/N`, `ε̂=Ĉ/2` hesaplayın. Sıfır hipotezinde korelasyon tahmininin standart sapması yaklaşık `1/√N`; 1024 testte ~5σ eşiği için `N=2²⁰` yaklaşık `|C|>2⁻⁸`, `N=2²⁴` yaklaşık `|C|>2⁻¹⁰` gösterir. Rastgele 32-bit fonksiyon referansında tipik `|C|≈2⁻¹⁶`, `ε≈2⁻¹⁷`, `w≈16`; bunu 5σ ile görmek `N≈25/C²≈2³⁶·⁶` örnek ister. Bu nedenle `2²⁰–2²⁴` örnekle yalnız yapısal olarak güçlü istisnalar aranır. En az 8–16 farklı genişletilmiş anahtar çifti kullanın, çünkü sabit toplama işaret ve büyüklüğü anahtara bağlı olabilir. Küçük `|Ĉ|` sıralaması gürültünün mutlak değer yanlılığını da sıralar; karıştırılmış bir temel çizgiyle karşılaştırın.

**P1 — Tam şifrede 128×128 tek-bit taraması: sınırlı teşhis aracı.** Permütasyon referansında tipik `|C|≈2⁻⁶⁴`, `ε≈2⁻⁶⁵`; tek yaklaşım için `N≈2¹²⁸`. `N=2²⁰–2²⁴` ile ancak `|C|≳2⁻⁸…2⁻¹⁰` gibi kabaca sapmalar görülür. 1 turda `y0=x1`, `y2=x3` kopyaları nedeniyle weight-0, önemsiz tek-bit ilişkileri vardır; bunlar uygulama doğrulamasıdır. 2–4 turda tek-bit korelasyonların tipik büyüklüğü için SL-128'e özgü yayımlanmış sayı yoktur; F'nin yapısal korelasyonları aktarılabilir, fakat “4 turda tam kelime difüzyonu” doğrusal korelasyonun sıfır veya ihmal edilebilir olduğunu kanıtlamaz. Bu nedenle 2–4 turda çok-bitli/kelime maskeleri, F taramasından çıkan güçlü çiftler ve düşük ağırlıklı izler üzerine yoğunlaşın. Örneklem artırma kuralı `N≈z²/C²=z²/(4ε²)`; `w` cinsinden `N≈2²ʷ`'dir (sabit `z` için).

**P2 — Hull ve zero-correlation.** Özel sabit-toplam modeliyle 1–8 turda `ValidityAndWeight` aramaları yapıp bulunan ağırlığı aynı sabit anahtarlarda ampirik korelasyonla karşılaştırın. Birkaç düşük ağırlıklı izi toplayıp `ΣCτ²` hull-potansiyeli alt sınırını ve farklı anahtarlardaki dağılımı raporlayın. Zero-correlation için `round_based_invalidprop_search(..., LinearMask, ...)` kullanılabilir; ancak aynı sabit-toplam modeli gereksinimi geçerlidir. Aramaları turlar, çözücü, zaman aşımı ve “bulunamadı” kapsamıyla raporlayın.

**Tam 32 tur beklentisi ve dürüst sınır.** 32 tur için SL-128'e özgü yayımlanmış ya da bu notta hesaplanmış bir ağırlık yoktur. Tek-iz ağırlığı `w` ise kaba veri gereksinimi `~2²ʷ`; rastgele 128-bit permütasyon düzeyi `w=64` için bu `2¹²⁸`'dir. Hull bunu düşürebilir, fakat bunun için çok sayıda korelasyonlu iz veya yapısal zayıflık gerekir; kanıt yoktur. Bilinen jenerik GFN sınırları 11 tur ayırt etme/16 tur anahtar kurtarmadır [7]. Doğru ifade “32 turda bilinen doğrusal saldırı yok; jenerik sınırların dışında”dır; “32 tur doğrusal olarak güvenlidir” değildir. Olumsuz tarama yalnız test edilen maskeler, örneklem ve anahtarlar için geçerlidir.

## 4. Kaynakça

[1] J. Wallén, “Linear Approximations of Addition Modulo 2ⁿ,” FSE 2003, LNCS 2887, 261–273. https://doi.org/10.1007/978-3-540-39887-5_20 (tam PDF erişilemedi; IACR kaydı ve [2] kullanıldı).

[2] S. M. Dehnavi, A. Mahmoodi Rishakani, M. R. Mirzaee Shamsabad, “A More Explicit Formula for Linear Probabilities of Modular Addition Modulo a Power of Two,” IACR ePrint 2015/026, 2015. https://eprint.iacr.org/2015/026

[3] H. İ. Kaplan, A. Doğan, G. Yetişer, “Differential and Linear Cryptanalysis of Modular Addition,” IACR ePrint 2026/775, 2026 (ön baskı). https://eprint.iacr.org/2026/775

[4] K. Fu, M. Wang, Y. Guo, S. Sun, L. Hu, “MILP-Based Automatic Search Algorithms for Differential and Linear Trails for Speck,” FSE 2016; ePrint 2016/407. https://eprint.iacr.org/2016/407

[5] A. Ranea, V. Rijmen, “Characteristic Automated Search of Cryptographic Algorithms for Distinguishing Attacks (CASCADA),” IET Information Security 16(6):470–481, 2022; ePrint 2022/513. https://eprint.iacr.org/2022/513 ; kaynak: https://github.com/ranea/CASCADA (master, 20.12.2026).

[6] T. Ashur, V. Rijmen, “On Linear Hulls and Trails,” INDOCRYPT 2016, LNCS 10095, 269–286; ePrint 2016/088. https://eprint.iacr.org/2016/088

[7] B. Askin Özdemir, V. Rijmen, “Analysis of Diffusion Properties in Generalized Feistel Ciphers under Multidimensional Linear Cryptanalysis,” IACR ToSC 2026; ePrint 2025/2333. https://eprint.iacr.org/2025/2333

[8] A. Bogdanov, V. Rijmen, “Linear Hulls with Correlation Zero and Linear Cryptanalysis of Block Ciphers,” Designs, Codes and Cryptography 70(3):369–383, 2014; ePrint 2011/123. https://eprint.iacr.org/2011/123

[9] D. Chakraborty, H. Hadipour, P. H. Nguyen, M. Eichlseder, “Finding Complete Impossible Differential Attacks on AndRX Ciphers and Efficient Distinguishers for ARX Designs,” IACR ToSC 2024(3):84–176; ePrint 2024/1359. https://eprint.iacr.org/2024/1359

[10] Y. Lv, D. Shi, L. Hu, Y. Guo, “Utilizing FWT in linear cryptanalysis of block ciphers with various structures,” Designs, Codes and Cryptography 92(11):3813–3842, 2024. https://doi.org/10.1007/s10623-024-01458-y (yalnız dizin özeti; tam metin erişilemedi).

[11] E. Bellini vd., “CLAASP: a Cryptographic Library for the Automated Analysis of Symmetric Primitives,” IACR ePrint 2023/622, 2023. https://eprint.iacr.org/2023/622

**Erişim sınırı:** ePrint PDF'lerinin çoğu 403 döndü; resmi özetler, IACR kayıtları, CASCADA kaynak kodu ve küçük bir yerel Python deneyi kullanıldı. [10] için dizin özeti okundu.
