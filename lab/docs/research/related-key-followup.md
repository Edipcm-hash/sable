# SL-128 anahtar programı: ilgili-anahtar araştırmalarında ikinci tarama

> **Türkçe** | [English](related-key-followup.en.md)

**Kapsam.** [Önceki not](key-schedule-design.md) ve [tasarım belgesi](../DESIGN.md) tamamlanır; 20 Aralık 2026'da erişilen kaynaklar ve referans Python hesapları raporlanır. Saldırı iddiası yoktur.

## 1. Özet

2022–2026, ARX anahtar programlarının çığla değerlendirilemeyeceğini gösteriyor: TEA'nın eşdeğer anahtarları yeniden bulundu; HIGHT'ın toplamsal programındaki periyodiklik Aralık 2026'da tam turlu bir ön baskı saldırısı doğurdu. Çoğu sonuç indirgenmiş tur, ayırt edici ya da zayıf-anahtar sınıfıdır. SL-128'de her `key_mix_pass`'in tersinir olduğunu kanıtladım; `RC(4)=RC(39)=0x0747F649` çakışmasını buldum. 293 yapılandırılmış anahtarda tekrarlı blok veya sınır durumu görülmedi; bunlar 32 tur için güvenlik kanıtı değildir.

## 2. Kaynaklı bulgular

### 2.1 İlgili-anahtar sonuçlarının güncel durumu

**HIGHT.** Chai ve Fan'ın 13 Aralık 2026 ön baskısı, toplamsal anahtar programındaki periyodiklikten 29 turlu related-key boomerang ayırt edicileri kurar. Yazarlara göre adaptif saldırı, 32 turda 128-bit anahtarı beyazlatmalar dahil `2^103` anahtarlık bir sınıfta, modellenen `2^65` şifreleme ve 5 MiB etkin bellekle kurtarır; 2010'a göre yaklaşık `2^58` iyileşmedir. Tam tur sonuç modellemeye dayanır; 25 turda iki GPU'da yapılan deney indirgenmiş-tur doğrulamasıdır [1].

**TEA, XTEA, HIGHT, LEA.** Azimi vd.'nin 2022 makalesi, sabitle toplamanın bit-vektör diferansiyel modelini bu şifrelere ve SHACAL'a uygular. TEA'nın 64 turunda her anahtarın üç eşdeğer anahtarı olduğu yeniden bulunur; bunlar tüm anahtarlarda geçerli, sıfır ağırlıklı izlerdir. XTEA'da 18 turlu güçlü izin ağırlığı 57, 27 turlu zayıf izin toplamı yaklaşık 46'dır; zayıf iz yalnız anahtarların %7'sinde geçerli ve eşdeğer anahtar yoktur. HIGHT'ta 15 turlu güçlü izin ağırlığı 45, 14 turlu zayıf izin toplamı 27'dir. LEA-128'de güçlü izler ancak 4 tura kadar `128`'den küçük ağırlık verir; tüm anahtar uzayında geçerli zayıf izler 7 tura ulaşır. SHACAL-1'de ise yaklaşık 900 geçersiz izi elemeden geçerli bir 30-tur izi bulunamamıştır [2].

**Speck, SPARX, ChaCha.** Speck veya SPARX için 2022–2026'da yeni, tam turlu, pratik related-key anahtar kurtarma bulamadım; bu yokluk iddiası değildir. Roh, bazı yayımlanmış Speck ve CHAM diferansiyel izlerini SAT ile denetler; bazıları bağımsız tur anahtarlarıyla bile geçersizdir. CHAM-128/128'ün 47 turluk related-key izi yalnız 7 tura kadar geçerlidir [3]. Xu vd. Markov varsayımını kaldırıp ARX'te tur sabitlerinin bazı izleri imkânsız kılabildiğini gösterir [4]. Lee vd.'nin 2026 çerçevesi, anahtar programını durum uzayına katarak bağımsızlık varsayımı olmadan beklenen RX olasılığını hesaplar; Speck'te raporlanan en uzun bazı RX izlerinin uyumsuz olduğunu bulur [5]. ChaCha'da Ghafoori ve Miyaji, dört ilişkili anahtarla 6/7 tur permütasyonu inceler; ChaCha 6 için ayırt edici verirken bazı ChaCha 7 ayarlarında sapma bulamaz [6]. Tam ChaCha akış şifresinin anahtar programına doğrudan saldırı değildir.

### 2.2 Geçerlilik, bağımlılık ve modelleme

ARX geçerlilik sonuçları [3,4], olasılıkları çarpıp ağırlık toplamanın SL-128'de yalnız sezgisel olduğunu gösterir. RC ve anahtar kelimeleri turdan tura bağımlıdır; yerel F RX eşleşmesi tam şifre RX izine dönüşmez [5]. Boura vd. ise AES için alternatif anahtar programlarını iki MILP modeliyle arar; bazı alternatiflerin tam-tur boomerang saldırılarına dayandığını raporlar [7]. SL-128'de alternatif anahtar programları da böyle modellenebilir; kanıt değildir.

### 2.3 CASCADA/ArxPy ile related-key cipher modeli

`round_based_cipher_ch_search` ArxPy'nin değil, onu devralan CASCADA'nın API'sidir; ArxPy 0.3 related-key için `round_based_search_RkCh` kullanır, README artık CASCADA'yı işaret eder [8,9]. CASCADA, bit-vektör SMT ile XOR/RX diferansiyel, imkânsız diferansiyel ve related-key özellikleri arar [8]. `XorDiff` yerine RX'te `RXDiff`; `A`, `ChModelAssertType` takma adıdır. Kullanımı:

```python
it = round_based_cipher_ch_search(SL128_r, 1, 3, XorDiff,
    A.ValidityAndWeight, A.ValidityAndWeight, "btor",
    extra_cipherchfinder_args={"ks_exclude_zero_input_prop": True},
    extra_findnextchweight_args={"initial_weight": 0})
for tur, ch in it: ...
```

`SL128_r`, `Cipher` arayüzünü uygulayan bir sınıf olmalıdır: `key_schedule`, `encryption` ve gerekirse özel `set_num_rounds`. `CipherChModel` anahtar programı ile şifreleme karakteristiklerini birleştirir; anahtar programının çıkış farkları tur anahtarı farklarına bağlanır. CASCADA belgelerine göre anahtar programı tur sayısı şifrelemeden farklı ayarlanabilir [9]; 34 blok ile 32 tur arasındaki fark tek başına engel değildir. Ancak hazır Python referansı bu arayüzde değildir: r turlu deney için `pre + r rk + post` üreten, iki geçişi ve tüm yerinde güncellemeleri bit-vektörle unrulayan bir sarmalayıcı gerekir.

Ölçek ağırdır: tam program `34×2×8=544` F çağrısıdır. Her F beş 32-bit toplama, her anahtar güncellemesi ayrıca iki toplama içerir; anahtar programı başına yaklaşık 3.808, şifrelemede 320 daha toplama vardır. Belgeler karmaşık işlevlerde aramaların günler sürebileceğini, önce az turla başlanmasını belirtir [8]. Tam 34 blokta optimize ağırlık ispatı bu turda beklenmemelidir. CASCADA'nın diferansiyel modeli XOR/RX farkları içindir; toplamsal farkları kapsamaz. Eşdeğerlik için iki anahtar kopyası dolaysız bit-vektör SAT/SMT ile kodlanmalıdır.

## 3. SL-128 için somut testler ve küçük hesaplar

### 3.1 Tersinirlik kanıtı ve tur sabitleri

Her geçişte `j` güncellenirken okunan üç indeks `j+1, j+3, j+5 (mod 8)` daima `j`'den farklıdır. Adım tersine çevrilirken diğer kelimelerin o andaki değerleri bilinir; F yeniden hesaplanır ve

`s[j] = ror(s'[j], KEY_ROT[j]) − F(s[j+1], s[j+3]+rol(rc,r_j), s[j+5]⊕rc) (mod 2^32)`

ile geri alınır. Adımlar `j=7,…,0` ters sırasında, ardından son bir sağ kelime dönmesiyle geri alınır. Bu, her `key_mix_pass`'in 256-bit durum üzerinde permütasyon olduğunu kanıtlar; iki geçişin bileşimi de bijectiftir. 1000 rastgele geçişte ters çevirme 1000/1000 başarılı oldu. Sınır: 8 kelimeden 4 blok üreten `B(s)` sıkıştırdığı için injektif değildir; tersinirlik anahtar durumunun kaybını önler, tek 128-bit blokta çakışmayı dışlamaz. Her blok sınırında `K↦S_i` bijectif olduğundan iki farklı ana anahtar aynı `i` sınır durumuna gelemez.

RC hesabında `n=0..67` için 68 değerden yalnız 67'si tektir: `n=4` ve `n=39` aynı `0x0747F649` değerini verir; sıfır veya `0xffffffff` yoktur. Bu, `i=2` blok üretiminin ilk geçişi ile `i=19`'uncu blok üretiminin ikinci geçişinde aynı `key_mix_pass(·,rc)` işlevinin kullanılması demektir; iki bloğun tüm geçişleri aynı değildir. Tek başına slayt saldırısı vermez; RC üreticisi tekrarsız olacak biçimde düzeltilmelidir.

### 3.2 Yapılandırılmış anahtarlar ve simetriler

Sıfır, tümü-bir, `0x80000000`, `0xAAAAAAAA`, `0x55555555`, `0x00000001` tekrarlı kelimeler; `0..7`, `7..0`, palindrom, iki-değerli periyodik anahtarlar; 256 tek-bit ve tek etkin kelimeli 40 anahtar dahil 293 anahtarı taranmıştır. Hiçbirinde 34 blok içinde tekrar veya sıfır blok yoktu; başlangıç ve 34 blok sonrası dahil 35 sınır durumu da farklıydı. Bu kümelerde sabit nokta/kısa çevrim görülmedi; tüm anahtarlar için yokluk kanıtı değildir.

`0..7` sıralı ve sabit rastgele anahtarda kelimeleri 1–7 adım döndürmek hiç eşleşme vermedi. 1–31 bitlik toplu dönmelerde de döndürülmüş anahtarın blokları, özgün blokların aynı miktar dönmüşleriyle eşleşmedi. Sıfır/tüm-birde kelime döndürmenin anahtarı değiştirmemesi önemsizdir; sabitler ve kelimeye bağlı dönmeler nedeniyle anlamlı bir global dönme simetrisi görülmedi. İlk bloktan sonraki durumu yeni anahtar yapan basit slayt adayı da dört örnek anahtarda kaydırılmış blok eşleşmesi vermedi; genel slayt çiftinin yokluğu kanıtlanmadı.

### 3.3 Düşük maliyetli ve uzun vadeli işler

1. **Önce yerel izleri örnekle.** F'deki `Δx=0x80000000 → 0x80c488c0` gözlemini sabit bir ΔK için anahtar programının iki geçişinden geçir; rastgele anahtar çiftlerinde tur anahtarı farklarının istenen biçime gelme sıklığını ölç. Bağımsızlık varsayımıyla hesaplanan olasılık ile ampirik oranı karşılaştır [3,5]. Bu ucuz tarama çoğu adayı eler; istatistik tek başına ayırt edici değildir.
2. **CASCADA'da küçük turlarla başla.** `r=1..3` için yalnız `r+2` blok üreten sarmalayıcıyla XOR ve RX aramalarını dene; bulunan her izi sabit anahtar çiftlerinde doğrula. Tam 34 blokta optimize ağırlık ve tüm 256-bit anahtar farkları uzun vadelidir; farklar sabitlenerek arama daraltılabilir.
3. **Eşdeğerlik için ayrı SAT modeli kur.** `K≠K'` ve 34 bloğun tamamı eşit koşulunu iki kopya bit-vektör devresiyle ara; önce anahtar farkını düşük Hamming ağırlığıyla veya kelime/bit dönmesi, tümleyen gibi ailelerle sınırla. Model bulunursa eşdeğer anahtar olur; UNSAT yalnız sınırlı aile için kanıttır. Sınırsız 256-bit durumda UNSAT beklenir ama ispat maliyeti yüksektir.
4. **RC çakışmasını ve slaytı ayrıca incele.** `i=2` ve `i=19` arasındaki ortak geçiş çevresinde yerel durum eşleşmelerini ara; RC üreticisini tekrarsız yapmayı öner. Gelişmiş slayt, tam-tur boomerang, integral ve doğrusal/diferansiyel saldırılar uzun vadeli; olasılıklar sabit anahtar ve gerçek anahtar programıyla doğrulanmalıdır [4,5,7].

## 4. Kaynakça

[1] R. Chai, X. Fan (2026). *Related-Key Boomerang Attacks on Full HIGHT*. IACR ePrint 2026/3341 (ön baskı). https://eprint.iacr.org/2026/3341

[2] S. A. Azimi vd. (2022). *A bit-vector differential model for the modular addition by a constant and its applications to differential and impossible-differential cryptanalysis*. Designs, Codes and Cryptography 90(8), 1797–1855. https://doi.org/10.1007/s10623-022-01074-8

[3] D. Roh (2023). *Validity of Differential Characteristics of ARX Block Ciphers*. IEEE Access 11, 100672–100682. https://doi.org/10.1109/ACCESS.2023.3311898

[4] Z. Xu vd. (2022). *Do NOT Misuse the Markov Cipher Assumption—Automatic Search for Differential and Impossible Differential Characteristics in ARX Ciphers*. IACR ePrint 2022/135. https://eprint.iacr.org/2022/135

[5] M. Lee vd. (2026). *Rotational-Quasidifferential Framework—A Geometric Approach to Rotational-XOR Cryptanalysis*. IACR ePrint 2026/1633. https://eprint.iacr.org/2026/1633

[6] N. Ghafoori, A. Miyaji (2026). *The Related Key Boomerang Attack on ChaCha Permutation Function*. Pragmatic Cybersecurity 1(2), 16. https://doi.org/10.53941/pc.2026.100016

[7] C. Boura, P. Derbez, M. Funk (2024). *Alternative Key Schedules for the AES*. ACNS 2024; IACR ePrint 2024/315. https://eprint.iacr.org/2024/315

[8] A. Ranea, V. Rijmen (2022). *Characteristic Automated Search of Cryptographic Algorithms for Distinguishing Attacks (CASCADA)*. IET Information Security 16(6), 470–481. https://doi.org/10.1049/ise2.12077 ; https://ranea.github.io/CASCADA/usage.html

[9] A. Ranea (2023). *ArxPy 0.3 README* (yazılım belgesi; CASCADA tarafından devralınmıştır). https://github.com/ranea/ArxPy

**Erişim notu.** [2] PMCID açık tam metin, [3] IEEE Access kabul edilmiş PDF'i, [8,9] belge/kaynak kod üzerinden okundu. [1,4,5,6,7] için özet/API metaverisi kullanıldı; [1,6]'nın tam PDF'sine doğrudan erişilemedi.
