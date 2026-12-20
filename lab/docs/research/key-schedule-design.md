# SL-128 anahtar programı, ilgili-anahtar saldırıları ve güvenlik marjı

> **Türkçe** | [English](key-schedule-design.en.md)

**Kapsam.** Bu not, SL-128 v0.1'in [tasarım belgesindeki](../DESIGN.md) anahtar programını ve 32 tur tercihini literatürle karşılaştırır; yeni saldırı iddia etmez. [D] yerel belgeye, sayılar kaynakçaya işaret eder.

## 1. Özet

SL-128 v0.1; 128-bit blok, 256-bit anahtar, 32 turlu 4-dallı Tip-2 GFN, iki ARX F çağrısı ve ön/son XOR beyazlatma kullanır. Anahtar programı 8×u32 durumu her blok çıkarımından önce iki ardışık, yerinde `key_mix_pass` ile günceller, kelimeleri bir sola döndürür ve 34 adet 128-bit blok (`pre`, 32 tur anahtarı, `post`) üretir [D]. Taradığım literatür iyi çığın güvenlik kanıtı olmadığını; ARX'te yapısal anahtar zayıflıklarının tam tura taşınabildiğini, ancak çoğunun güçlü model veya büyük veri gerektirdiğini gösteriyor. SL-128'in 32 turu ve “256-bit anahtar güvenliği” şimdilik hedeftir, doğrulanmış sonuç değildir.

## 2. Kaynaklı bulgular

### 2.1 İlkeler, difüzyon, simetri ve beyazlatma

NISTIR 8319 güvenlik marjını, bilinen en iyi saldırıların kırdığı turların ötesindeki “ekstra” turlar olarak tanımlar; tek bir sayıya indirgenemeyeceğini ve genellikle tek-anahtar modelinde ölçüldüğünü vurgular [1]. Turan, güvenliğin uygulamadaki anahtar üretimiyle de ilişkili olduğunu söyler: düzgün bir KDF kullanılan protokollerde ilgili-anahtar direnci birincil sorun olmayabilir; öte yandan aşırı basitleştirilmiş anahtar programları büyük zayıf-anahtar sınıfları doğurmuştur [2]. Huang ve Lai, birçok saldırının anahtar programının anahtar bitlerini tur fonksiyonunun difüzyon yolu boyunca kötü dağıtmasına dayandığını, iki difüzyonun birlikte incelenmesi gerektiğini ve örtüşen yolların anahtar sızıntısına yol açabileceğini belirtir (erişilen özet) [4].

SPARX'in gerekçesi somut bir örnektir: bileşenleri yeniden kullanmak, anahtar bitlerini hızlı karıştırmak, tur anahtarlarını tur indeksine bağlamak ve anahtar güncellemesindeki yüksek olasılıklı diferansiyel örüntüleri sınırlamak [3]. Slayt saldırıları, periyodik tur anahtarları gibi kendine benzeyen yinelemeli yapılarda tur sayısından bağımsız çalışabilir; sabit veya tur sayacı eklemek bariz halini bozar, daha gelişmiş varyantlar ise incelemeyi gerektirir [5]. Beyazlatma da otomatik güvence değildir: Grassi vd., AES'te zayıf beyazlatma anahtarlarının ayırt edicileri daha çok tura taşıyabildiğini ve ilgili anahtar gerektirmeyen chosen-key ayırt edicileri kurulabildiğini gösterir [9]. SL-128'in `pre` ve `post` değerleri bağımsız değil, aynı 256-bit durumdan türetilir [D]; bu üçü birlikte değerlendirilmelidir.

### 2.2 ARX şifrelerinden dersler

**HIGHT.** 32 turlu, 64-bit bloklu, 128-bit anahtarlı, 8-dallı Tip-2 GFN olan HIGHT için Koo vd., toplamsal anahtar farklarının alt anahtarlara 1 olasılıkla yayıldığı “aşırı basitleştirilmiş” anahtar programını istismar eder. Tam tur related-key rectangle saldırısı 2^126 zayıf anahtarda 2^123.169 şifreleme, 2^57.84 veri ve dört ilgili anahtar ister; aynı saldırı tüm anahtar uzayına dört ilgili anahtarla 2^125.833 zaman ile, 2^128 kaba kuvvetin biraz altına genişletilir [7]. Veri maliyeti ve related-key oracle nedeniyle pratik değildir; yine de 32 tur ile ilk analizlerin ideal şifre davranışını garanti etmediğini gösterir.

**LEA.** LEA-128'de (24 tur) tasarımcıların bulduğu 11 tura kadar ilgili-anahtar karakteristikleri yalnız anahtar uzayının küçük bir kısmında geçerliydi. Azimi vd., SMT tabanlı arama ile yedi tura kadar tüm anahtar çiftlerinde geçerli zayıf related-key karakteristikleri buldu; ağırlığı 128'in altındaki güçlü karakteristikler yalnız dört tura kadar çıktı ve eşdeğer anahtar bulunmadı [6]. Tam şifre saldırısı değildir; ancak iyi çığın yapısal ARX izlerini silmediğini gösterir.

**Speck ve SPARX.** Speck üzerine 2013 çalışması, 11/22, 12/23, 15/27, 15/29 ve 18/34 gibi indirgenmiş-tur diferansiyel/rectangle sonuçları ile büyük zayıf-anahtar sınıflarında tam ya da tama yakın turlara giden related-key/rotational saldırıları raporlar (erişilen özetler) [8]. SPARX ise Wide Trail'in S-box tabanlı SPN'ler için olduğunu ve ARX'ye doğrudan uymadığını; Long Trail stratejisiyle tek-iz diferansiyel/doğrusal olasılık bağları kurduğunu gösterir. SPARX-64/128'de beş adım yeterli görülürken sekiz adım kullanılmış, marj yaklaşık %37 olarak raporlanmıştır [3]. ChaCha bir blok şifresi değil, ARX akış şifresidir [3]; F için ilham olması bir anahtar-programı güvenlik argümanı sağlamaz.

### 2.3 Modeller, GFN sınırları ve güvenlik marjı

Related-key saldırısında saldırgan, bilinmeyen anahtarlar altındaki şifrelemelere erişir ve anahtarlar arasındaki farkı bilir veya seçer [1]. Azimi vd. bunu anahtar programı ve şifreleme diferansiyellerinin ortak olasılığı üzerinden modeller; anahtar farkı olasılığı 1 olan güçlü karakteristiklerle daha zayıf olanları ayırır [6]. NISTIR 8319, anahtarların düzgün rastgele üretilmesinin veya ilişkilerin kısıtlanmasının RKA'yı önleyebileceğini söyler; öte yandan AES-256'nın tam 14 turu için bile related-key sonuçları listelenir [1]. Yani standart tasarım da ideal şifre değildir; ancak karmaşıklık, veri ve oracle'a bakılmadan pratik tehdit sayılmamalıdır. Chosen-key ayırt edicileri, anahtar seçme özgürlüğüyle ideal şifreden sapmayı test eder; tek başına gizli anahtar kurtarma değildir [9].

GFN tarafında Shen vd., rastgele tur fonksiyonlarıyla kurulan Tip-1/2/3 ve diğer GFN'ler için bağları iyileştirir; TBC tabanlı bir GFN'in yeterli turda 2n-bit güvenlik verdiğini gösterir [10]. Bu sonuçlar SL-128'in sabit, anahtarlı ARX F'sini veya onun anahtar programıyla bağlantısını kapsamaz. SPARX'in bağları Markov bağımsızlığı ve anahtar ortalaması varsayar; yazarlar tek-iz dışı diferansiyel etki, lineer hull ve zayıf anahtarları kapsamadığını belirtir [3]. Klinec vd.'nin round-reduced fonksiyonlar üzerindeki büyük ölçekli rastgelelik testleri, aykırılıkları otomatik bir ilk adım olarak konumlandırır; çığ ve istatistiksel testler kriptanalitik güvenlik marjı kanıtı değildir [11].

## 3. SL-128 için somut öneriler ve testler

1. **İddiaları ve tehdit modelini ayır.** Tek-anahtar PRP, ilgili-anahtar, zayıf-anahtar ve chosen-key iddiaları ayrı yazılmalı. Her saldırı; zaman, veri, bellek, başarı olasılığı, ilgili anahtar sayısı ve oracle modeliyle raporlanmalı [1,6]. 256-bit anahtar uzunluğu tek başına güvenlik ölçüsü değildir; 128-bit bloktan gelen jenerik ayırt etme sınırı da hesaba katılmalıdır.
2. **Anahtar programını biçimsel olarak test et.** Belge tanımından doğrudan görülen olumlu bir özellik şudur: F, güncellenen `s[j]` kelimesini okumadığı için her adım `j=7..0` ters sırasında geri alınabilir; dolayısıyla her `key_mix_pass` ve 256-bit iç durum geçişi tersinirdir [D]. Bu, 128-bit blok çıkarımının sıkıştırmasını kapsamaz. SMT/SAT ile K≠K′ çiftlerinin bütün 34 bloğu (özellikle `pre`, `rk[0]`, `rk[31]`, `post`) aynı üretip üretmediği; ayrıca daha küçük yapısal eşdeğerlikler aranmalıdır.
3. **Related-key izlerini tara.** XOR, mod 2^32 toplamsal ve rotational-XOR anahtar farklarını ayrı dene; ana anahtardan tur anahtarlarına olasılığı 1 olan fark yayılımını, en uzun yüksek olasılıklı karakteristikleri ve zayıf anahtar oranını ara. HIGHT dersindeki gibi toplamsal farkları yalnız XOR modelleriyle değerlendirme. Bit-vektör SMT modelleri sabit toplamalı ARX için kullanılabilir [6]; durum 256-bit olduğundan önce azaltılmış blok/pass sayılarıyla başlanmalı, sonra tam 34 bloğa genişletilmelidir.
4. **Slayt, sabit nokta, çevrim ve sabitleri denetle.** Anahtar durumunun sabit noktaları/çevrimleri, `rk[r]=rk[r′]` veya `pre`/`post` ile tur anahtarı çakışmaları ve `n=0..67` için RC değerlerinin tekrarı ya da kısa dönmeli ilişkileri aranmalı. Ayrıca bir anahtar farkının durumu t blok ileri kaydırıp `E_K` ile `E_K′` arasında slayt çifti oluşturup oluşturmadığı test edilmeli. Tur sabitleri ve beyazlatma bariz slaytı zorlaştırır; gelişmiş varyantları dışladığı kanıtlanmamıştır [5]. Sıfır, tüm-bir, tekrarlı kelimeli ve simetrik anahtarlar da taranmalıdır.
5. **32 turu gerçek tur sınırıyla gerekçelendir.** F ve anahtar programı için bit düzeyinde diferansiyel/doğrusal izler, boomerang/rectangle, integral/division property, rotational-XOR ve cebirsel derece analizleri hem tek-anahtar hem related-key modelinde yapılmalı. En iyi saldırının ulaştığı tur `r*` belirlenmeden “32 tur güvenli” denmemeli; 4 turda kelime bağımlılığı yalnız kelime düzeyinde bir gözlemdir. Wide Trail bu yapıya doğrudan uygulanmaz; SPARX'in Long Trail bağı da onun tasarımına özgüdür [3]. GFN teoremleri ise rastgele tur fonksiyonları varsayar [10].
6. **Marjı ve sınırlamaları raporla.** `r*` bulunduktan sonra NISTIR'deki gibi kaç ekstra tur kaldığı açıkça yazılmalı [1]; veri/zaman hedefleri, başarı olasılığı ve kapsanmayan anahtar sınıfları eklenmeli. Saldırı bulunamazsa “32 tur güvenli” değil, “bu modeller ve kaynaklarla saldırı bulunamadı” denmeli; çığ/rastgelelik testleri yalnız sağlık kontrolü olarak sunulmalıdır [11]. F, RC, KEY_ROT veya tur sayısı değişirse testler yinelenmelidir.

## 4. Kaynakça

[1] N. Mouha (2021). *Review of the Advanced Encryption Standard*. NISTIR 8319. [doi:10.6028/NIST.IR.8319](https://doi.org/10.6028/NIST.IR.8319).

[2] M. Sönmez Turan (2024). *Design Trends in Lightweight Ciphers*. Symmetric Cryptography, ISTE Science Publishing. [NIST PDF](https://tsapps.nist.gov/publication/get_pdf.cfm?pub_id=932406).

[3] D. Dinu, L. Perrin, A. Udovenko, V. Velichkov, J. Großschädl, A. Biryukov (2016). *Design Strategies for ARX with Provable Bounds: Sparx and LAX*. ASIACRYPT 2016, LNCS 10031, 484–513. [doi:10.1007/978-3-662-53887-6_18](https://doi.org/10.1007/978-3-662-53887-6_18).

[4] J. Huang, X. Lai (2014). *Revisiting key schedule's diffusion in relation with round function's diffusion*. Designs, Codes and Cryptography 73(1), 85–103. [doi:10.1007/s10623-013-9804-9](https://doi.org/10.1007/s10623-013-9804-9).

[5] A. Biryukov, D. Wagner (1999). *Slide Attacks*. FSE 1999, LNCS 1636, 245–259. [doi:10.1007/3-540-48519-8_18](https://doi.org/10.1007/3-540-48519-8_18).

[6] S. A. Azimi, A. Ranea, M. Salmasizadeh, J. Mohajeri, M. R. Aref, V. Rijmen (2020). *A Bit-Vector Differential Model for the Modular Addition by a Constant*. ASIACRYPT 2020, LNCS 12491, 385–414. [doi:10.1007/978-3-030-64837-4_13](https://doi.org/10.1007/978-3-030-64837-4_13).

[7] B. Koo, D. Hong, D. Kwon (2011). *Related-Key Attack on the Full HIGHT*. ICISC 2010, LNCS 6829, 49–67. [doi:10.1007/978-3-642-24209-0_4](https://doi.org/10.1007/978-3-642-24209-0_4).

[8] F. Abed, E. List, S. Lucks, J. Wenzel (2013). *Cryptanalysis of the Speck Family of Block Ciphers*. IACR ePrint 2013/568. [ePrint](https://eprint.iacr.org/2013/568).

[9] L. Grassi, G. Leander, C. Rechberger, C. Tezcan, F. Wiemer (2020). *Weak-Key Distinguishers for AES*. SAC 2020; ePrint 2019/852. [ePrint](https://eprint.iacr.org/2019/852).

[10] Y. Shen, C. Guo, L. Wang (2020). *Improved Security Bounds for Generalized Feistel Networks*. IACR Transactions on Symmetric Cryptology 2020(1), 425–457. [doi:10.13154/tosc.v2020.i1.425-457](https://doi.org/10.13154/tosc.v2020.i1.425-457).

[11] D. Klinec, M. Sýs, K. Kubíček, P. Švenda, V. Matyáš (2022). *Large-scale Randomness Study of Security Margins for 100+ Cryptographic Functions*. SECRYPT 2022, 134–146. [doi:10.5220/0011267600003283](https://doi.org/10.5220/0011267600003283).

[D] Sable Lab. *SL-128 v0.1 — Tasarım Belgesi*, §§3–6, 19 Aralık 2026. [Yerel belge](../DESIGN.md).

**Erişim notu.** [1,2,3,5,6,11] tam/erişilebilir kopya, [7] yayın önizlemesi üzerinden okundu. [4,8,9,10] için ücret duvarı veya PDF engeli nedeniyle yalnız özet ve dizin alıntıları kullanıldı.
