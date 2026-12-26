# Sable — Bağımsız test dışı büyüme ve rekabet yol haritası (v1.3 → v1.6)

> **Türkçe** | [English](ROADMAP_NEXT.en.md)
>
> **Durum:** Taslak · 27 Aralık 2026
> **Temel:** `v1.2 Format-Frozen, Unaudited` (`2e95df8`)
> **Ufuk:** 24 hafta / v1.3 – v1.5, v1.6 kararı v1.5 sonunda
> **Uygulama:** v1.4 (Starfire) yayınlandı — yerel trust store, `--trusted`, Test Me v5. Sıradaki:
> v1.5 (Cyborg) ile interop/benchmark, KMS/hardware PoC ve v3 araştırması.

Bu, Sable'ı benzer projelerin önüne geçirmek için **kendi ekibimizle**
yürüteceğimiz ürün, mühendislik, dağıtım, birlikte çalışabilirlik ve topluluk
yol haritasıdır. Bağımsız güvenlik denetimi, dış test/pentest, sertifikasyon ve
dış doğrulama raporları bu planın **kapsamı, bağımlılığı veya başarı kapısı
değildir**. Ayrıntılı sınır: [§0](#0-kapsam-sınırı).

---

## 0. Kapsam sınırı

### Kapsam dışı (bu planda iş kalemi değildir)

- Üçüncü taraf bağımsız güvenlik denetimi, dış sızma testi, kırmızı takım çalışması
- Bağımsız doğrulama/denetim raporu, dış laboratuvar testi, dış benchmark onayı
- FIPS 140-3, Common Criteria, ISO 27001 vb. sertifikasyon
- Dış hata ödülü platformu veya dış uzman istihdamı

Bu maddeler yasaklanmış değildir; ileride ayrı bir iş kalemi olarak eklenebilir.
Ancak bu yol haritası onları **varsaymaz, beklemez ve çıktı olarak taahhüt
etmez**. Bağımsız test olmadan:

- Sürüm etiketi `Format-Frozen, Unaudited` / `Stable Untested` kalır.
- "Bağımsız denetlendi", "üretime hazır" veya "FIPS uyumlu" denmez.
- İç doğrulama raporları "iç değerlendirme" olarak etiketlenir; bağımsız denetim
  yerine geçtiği iddia edilmez.

### Kapsam içi

- Ürünleşme, CLI/UX, paketleme, çoklu platform, kimlik ve güven yönetimi
- Birlikte çalışabilirlik (age 1.4, RFC 9980/OpenPGP köprüleri)
- İç mühendislik güvencesi: testler, KAT'lar, fuzz, SMT, Test Me, tekrarlanabilir
  derleme, SBOM, iç tehdit modeli
- Performans, büyük dosya/ölçek, entegrasyonlar
- Belgeler, kullanım senaryoları, topluluk ve tasarım ortakları

> **Not:** Bağımsız testin kapsam dışı olması, güvenlik iddiasını güçlendirmez.
> Bu plan iç doğrulamayı güçlendirir; dış denetim gerektiren iddiaları ayrı
> tutar.

---

## 1. Kuzey yıldızı ve üç bahis

**Kuzey yıldızı:** *Sable, “imzalı ve alıcıya özel dosya teslimi” için Windows'ta
en kolay kurulan, doğrulanabilir ve birlikte çalışabilen araç olacak.*

Üç stratejik bahis:

1. **İmzalı teslim (signed delivery).** age'de gömülü gönderen imzası yok;
   Sable'ın Ed25519 + ML-DSA-65 hibrit imzası, `verify` ile çözmeden doğrulama
   ve `--from` pinleme bu boşluğu doldurur. Bizim işimiz bunu **varsayılan,
   anlaşılır ve yönetilebilir** hâle getirmek.
2. **Sürtünmesiz dağıtım.** Rakiplerin çoğu Linux/macOS veya paket yöneticisi
   ekosistemine yaslanıyor; Sable Windows'ta tek tıkla kurulmalı ve ilk 5 dakikada
   güvenli bir dosya üretmeli.
3. **Standartla köprü, standart icat etmeden.** Sable'ın KEM ve imza seçimleri
   RFC 9980'in zorunlu profiliyle aynı; özel formatı koruyup age 1.4 ve
   RFC 9980/OpenPGP tarafına köprü kurmak, ekosistemden kullanıcı çeker.

---

## 2. Rekabet çerçevesi (Aralık 2026)

| Rakip | Güçlü yanı | Bizim hamlemiz |
|---|---|---|
| **age 1.4 / rage 0.13** | 25k+ yıldız, PQ varsayılanı, C2SP spesifikasyonu, geniş plugin/eklenti ekosistemi | Kriptoda yarışma; **gömülü gönderen imzası + çözmeden doğrulama + JSON + Windows paketleme** ile "imzalı teslim" nişini al. age-plugin/köprü ile görünürlük kazan. |
| **jfcrypt** | Rust; X-Wing, ML-DSA-87, keyring/trust, attached imza, 1 MiB akış, armoring, kapsamlı test | Onun keyring/trust/revocation/armor/paralel verify özelliklerini kapat; **Ed25519 + ML-DSA-65 hibrit imza**, tek tık Windows kurulumu, iç doğrulama derinliği ve Türkçe/İngilizce dokümantasyonla ayrış. |
| **pqfe / PostQuantum.FileEncryption** | .NET; hibrit KEM, AES-256-GCM, Argon2id, Ed25519+ML-DSA-65 ayrık imza, SBOM/provenance, KMS, çapraz implementasyon testleri | Rust tek binary, gömülü imza, tam CLI alıcı akışı ve Windows sadeliğiyle ayrış; SBOM/provenance/KAT/benchmark seviyesini eşitle. |
| **fcrypt** | Rust; ML-KEM-1024 + HQC-256, AES-256-GCM, ML-DSA-87, paralel akış, npm/prebuilt | Klasik + PQ hibrit (X25519 + ML-KEM-768) ve RFC 9980 uyumlu imza kombinasyonu; paketleme/ölçek farkını kapat. |
| **RFC 9980 / OpenPGP** | IETF standardı; GnuPG `--allow-9980`, RNP 0.19, Thunderbird 2027 planı; devasa ekosistem | Rakip olarak değil, **köprü** olarak ele al. OpenPGP zarfı karmaşıklığına girmeden dışa/içe aktarma ve doğrulama PoC'si yap; Sable'ın sade UX'ini koru. |
| **SAFE (IETF draft)** | Büyük dosya, çoklu alıcı, çok faktörlü kilit, rastgele erişim; Sable'a benzer tasarım | Olgun ürün değil; takip et. Gerekirse profil/uyumluluk notu yayınla, peşinden koşma. |

Ayrıntılı kaynaklar ve karşılaştırma, W8 kapsamında ayrı bir Related Work notu
olarak hazırlanacaktır.

---

## 3. İlkeler

1. **Önce güvenilir teslim, sonra özellik.** Yeni özellik yeni kripto demek değildir;
   v1/v2 biçimleri dondurulmuş kalır.
2. **Biçim değişikliği ayrı kapı.** Metadata, key commitment veya yeni primitif
   ancak v3 tasarımı + tehdit modeli + KAT + göç planıyla; v1.3/v1.4'te değil.
3. **Ölçmeden iddia yok.** Her benchmark, fuzz, test ve kullanım iddiası yeniden
   üretilebilir bir komut/belgeye bağlanır.
4. **İç doğrulama ≠ bağımsız doğrulama.** İç raporlar dürüstçe etiketlenir.
5. **Küçük ve sık sürüm.** v1.3, v1.4, v1.5; her sürümde göç ve geri alma planı.
6. **Varsayılan güvenli.** İmzasız/doğrulanmamış akış sessiz kalmaz; açık seçim
   gerekir.
7. **Dış ekosisteme saygı.** age/OpenPGP kullanıcılarını zorlamadan köprü kur.

---

## 4. Sürüm planı

| Sürüm | Zaman | Tema | Ana çıktılar | Biçim etkisi |
|---|---|---|---|---|
| **v1.3 — Delivery** | 0–6 hafta | Kurulum ve güven | W1 dağıtım, W2 UX, W3 kimlik/güven çekirdeği, W8 belge/topluluk, W5 sürekli | Yok (v1/v2 sabit) |
| **v1.4 — Interop & Scale** | 6–14 hafta | Köprü ve ölçek | W4 age 1.4 / RFC 9980 köprüleri, W6 benchmark/paralel akış, keyring/revocation tamamlama | Yok (opsiyonel yeni CLI) |
| **v1.5 — Managed & Integrated** | 14–24 hafta | Kurumsal/kullanım | W7 KMS/HSM/hardware PoC, GUI prototipi, W9 v3 araştırması | v3 yalnızca kapıdan geçerse |
| **v1.6 — Signed Delivery 2.0** | v1.5 sonrası | Karar sürümü | v3 kapısı geçerse; yoksa odaklanmış bakım | Karara bağlı |

Haftalık ritim: hafta başı backlog seçimi → günlük CI/fuzz → hafta sonu kısa durum
notu (yapılan / risk / sonraki). Her sürüm öncesi `Test Me` + release checklist.

---

## 5. İş akışları ve kabul ölçütleri

### W1 — Dağıtım ve platform (P0 · v1.3)

- [ ] **R1.1** Windows MSVC imzalı derleme ve Authenticode; mevcut GNU artefaktı korunur.
- [ ] **R1.2** Linux x86_64/arm64 ve macOS x86_64/arm64 release arşivleri; CI matrisi.
- [ ] **R1.3** Windows için `winget`, `scoop`, `choco`; Homebrew tap; `cargo install --git` (veya `publish` kararı) belgeleri.
- [ ] **R1.4** Kabuk tamamlama + man sayfası; sürüm/yardım çıktılarında platform ve build bilgisi.
- [ ] **R1.5** Temiz makinede tek komut kurulum; `release-verify` betiği; kaynak arşivi; farklı makinede tekrarlanabilirlik doğrulaması.

**Kabul:** Temiz Windows VM'de tek komutla kurulum ve `sable --version`; Linux/macOS
tarball'ları çalışır; tüm varlıklar checksum + imza doğrulamasından geçer; CI
matrisi üç OS'ta yeşil.

### W2 — İlk kullanım ve CLI deneyimi (P0 · v1.3)

- [ ] **U2.1** `sable quickstart` / rehberli `init`: anahtar üret, alıcıyı içe al, imzalı şifrele, doğrula, çöz.
- [ ] **U2.2** Alıcı kısayolları: `.sdrpub` içe aktarma, `--to` / isimle alma; mevcut komutlar bozulmaz.
- [ ] **U2.3** `sable doctor`: passphrase dosyası izinleri, Windows DACL, sürüm, config/ortam kontrolü; düzeltme önerileri.
- [ ] **U2.4** Her hata mesajı için "ne oldu / neden / ne yapmalı" + ilgili doküman bağlantısı; `--json` hata sözleşmesi.
- [ ] **U2.5** Test Me v4: en az **70 kontrol**; kurulum kısayolu, keyring/trust, revocation ve yeni JSON alanlarını kapsar.

**Kabul:** Yeni kullanıcı, yalnızca README'den yararlanarak **5 dakikadan kısa**
sürede doğrulanmış bir dosya üretir; Test Me v4 geçer; mevcut CLI testleri regresyonsuz.

### W3 — Kimlik, güven ve anahtar yaşam döngüsü (P0/P1 · v1.3–v1.4)

- [ ] **K3.1** Yerel keyring/trust store: alıcı ve imzalayan parmak izleri; TOFU; `sable trust list/add/remove`.
- [ ] **K3.2** Pinleme ve kimlik bağı: `--from` yanında kalıcı pin; yanlış/boş kimlik çözmeden **önce** reddedilir.
- [ ] **K3.3** İptal (revocation) ve rotasyon: iptal edilen imzalayan uyarısı/reddi; eski dosyaların doğrulanabilirlik kuralı belgelenir.
- [ ] **K3.4** Şifreli kimlik yedeği ve geri yükleme; parola değiştirme; en az iki cihaz kullanımı için güvenli dışa aktarma.
- [ ] **K3.5** `encrypt --sign` yönlendirmesi ve imzasız uyarısının iyileştirilmesi; imzalı-varsayılan davranışı yalnızca sürüm notu + göç planıyla değerlendirilir.

**Kabul:** Anahtar iptal/rotasyon testleri; yanlış pin çözmeden hata; keyring
yedekleme/geri yükleme testi; tehdit modeli ve belgeler güncel.

### W4 — Birlikte çalışabilirlik ve spesifikasyon (P1 · v1.4)

- [ ] **I4.1** age 1.4 köprüsü: age-plugin ve/veya `sable age-import` / `sable age-export` PoC; gerçek age 1.4 dosyasıyla iki yönlü test. Güvenlik farkı (age imza yok, scrypt) açıkça belgelenir.
- [ ] **I4.2** RFC 9980 köprüsü: resmi test vektörleriyle doğrulama/dışa aktarma PoC'si; tam OpenPGP uyumluluğu iddia edilmez, farklar raporlanır.
- [ ] **I4.3** Bağımsız, sürümlü biçim spesifikasyonu + `conformance/` test vektörleri + depo içi ikinci dil referans okuyucu (ör. Python).
- [ ] **I4.4** Göç rehberi: age/OpenPGP/Picocrypt kullanıcısı için “Sable'a geçiş” ve “yan yana kullanım”.

**Kabul:** age 1.4 ile en az bir gerçek roundtrip; RFC 9980 vektörlerinden en az biri
için geçen köprü testi; KAT/conformance koşucusu; rehberler; ana biçim değişmez.

### W5 — İç mühendislik güvencesi ve tedarik zinciri (P0 · sürekli)

- [ ] **A5.1** 7 fuzz hedefi için gecelik/uzun koşu (180 s/hedefin üstünde); corpus büyütme; haftalık trend raporu. Dış hizmete bağımlı olmadan kendi CI'ımızda.
- [ ] **A5.2** Kapsam/ölçüm: satır + dal kapsamı; mutasyon testi; parser sınırları için Miri; çerçeveleme SMT'sine ek yükümlülük adayları (kimlik KDF alan ayrımı, imza transkripti uzunluk sınırları, JSON yüzeyi); 7 → en az 10 UNSAT.
- [ ] **A5.3** Tedarik zinciri: `cargo-deny`/`cargo-audit` devam; `cargo-vet` benzeri iç inceleme kaydı, SBOM diff, bağımlılık hash'leri, `--locked`, OSV taraması.
- [ ] **A5.4** Farklı temiz runner + yerel makinede tekrarlanabilir binary; kaynak arşivi ve derleme talimatı; imza/provenance.
- [ ] **A5.5** Yayınlanan **iç değerlendirme raporu** (izlenen testler, bilinen sınırlar, açık riskler); başlığı ve metni "bağımsız denetim değildir" der.

**Kabul:** CI kapıları; gecelik fuzz yeşil/izlenir; kapsam raporu; 10+ SMT; SBOM/checksum;
sürüm öncesi iç değerlendirme imzalanır.

### W6 — Performans, büyük dosya ve ölçek (P1 · v1.4)

- [ ] **P6.1** Windows ve Linux'ta tekrarlanabilir benchmark: age 1.4, jfcrypt, fcrypt, pqfe, pqcrypt ile 64 MiB / 1 GiB; CPU, RSS, süre, binary boyutu; donanım/komutlar belgeli.
- [ ] **P6.2** Büyük dosyalarda paralel parça AEAD araştırması; biçim/AAD/nonce aynı kalarak thread havuzu; bellek üst sınırı.
- [ ] **P6.3** 10 GiB+ test, düşük bellek, stdin/stdout akışı, ilerleme ve iptal; geçici dosya davranışı.
- [ ] **P6.4** Hedef: 1 GiB'de age 1.4 hızının en az **%80'i** (ölçümle doğrulanırsa; aksi gerekçeli revizyon); tepe RSS < 32 MiB (tek parça akışı).

**Kabul:** benchmark raporu depoda; regresyon eşiği CI'da; 10 GiB testi geçer; kripto/
biçim testleri değişmez.

### W7 — Entegrasyonlar ve yönetilen anahtarlar (P2 · v1.5)

- [ ] **E7.1** Envelope key provider arayüzü: PKCS#11 ve en az bir bulut KMS PoC; anahtar asla Sable sürecine düz gelmez. v3 biçim değişikliği gerekiyorsa önce tasarım.
- [ ] **E7.2** Donanım destekli anahtar araştırması: Windows Hello/TPM veya FIDO2/passkey; yalnızca PoC + tehdit modeli, varsayılan değil.
- [ ] **E7.3** Opsiyonel Windows GUI/Explorer bağlam menüsü: dosya seç, alıcı seç, imzala/doğrula; çekirdek CLI motorunu kullanır, yeni kripto yok.
- [ ] **E7.4** Dil/süreç entegrasyonu: CLI `--json` üzerinden Python/Node örnekleri; FFI ancak talep ve kaynak varsa.

**Kabul:** tasarım belgesi + çalışan PoC; yeni bağımlılık/performans/risk değerlendirmesi;
varsayılan akışta değişiklik yok.

### W8 — Belgeler, topluluk ve kullanım (P0/P1 · sürekli)

- [ ] **D8.1** `Related work` karşılaştırma tablosu + "Sable vs age / jfcrypt / pqfe / OpenPGP" SSS; abartısız konumlandırma.
- [ ] **D8.2** Kullanım senaryoları: hukuk/haber odası, hava boşluklu aktarım, yedekleme, yazılım sürüm varlığı; her biri çalışan örnek.
- [ ] **D8.3** `CONTRIBUTING`, issue/PR şablonları, destek politikası, güvenlik açığı bildirimi; "good first issue" listesi.
- [ ] **D8.4** En az **3 tasarım ortağı** (hukuk, gazetecilik, yedekleme, yazılım dağıtımı); geri bildirimlerden yol haritası güncelleme.
- [ ] **D8.5** TR/EN parite, bağlantı ve dil denetimi; sürüm notları ve değişiklik günlüğü.

**Kabul:** SSS/tablolar yayında; 3 ortak geri bildirimi; kurulumdan ilk doğrulanmış
dosyaya süre ölçümü; bağlantı taraması 0 eksik.

### W9 — Biçim v3 araştırması (P2 · v1.5 sonu karar kapısı)

Yalnızca araştırma; uygulama kararı kapıdan sonra:

- [ ] Meta veri gizliliği (dosya adı, alıcı kimlikleri) için isteğe bağlı mod
- [ ] Key commitment ve bağlam bağlama
- [ ] Çok faktörlü alıcı (parola + anahtar) / kurumsal onay akışı
- [ ] Geri oynatma/tazelik ve ileri gizlilik gereksinimleri
- [ ] Algoritma çevikliği ve RFC 9980 profiline hizalama
- [ ] v1/v2 dosyalarının ömür boyu okunabilirliği ve göç yolu

**Kapı koşulları:** yazılı tehdit modeli, biçim spesifikasyonu, KAT vektörleri, göç/
geri alma planı, iç biçim incelemesi, performans ve risk analizi. Karar:
v3 uygula / ertele / vazgeç.

---

## 6. Öncelik matrisi

| ID | Akış | Öncelik | Sürüm | Efor | Bağımlılık |
|---|---|---|---|---|---|
| W1 | Dağıtım/platform | P0 | v1.3 | M | — |
| W2 | UX/quickstart | P0 | v1.3 | M | W1 |
| W3 | Keyring/trust/revocation | P0→P1 | v1.3–v1.4 | L | W2 |
| W5 | İç güvence/tedarik zinciri | P0 | sürekli | M | — |
| W8 | Belgeler/topluluk | P0–P1 | sürekli | S–M | — |
| W4 | Interop/standart | P1 | v1.4 | L | W3, W5 |
| W6 | Performans/ölçek | P1 | v1.4 | M | W5 |
| W7 | KMS/HSM/GUI | P2 | v1.5 | L | W1, W3 |
| W9 | v3 araştırması | P2 | v1.5 sonu | L | W3–W6 |

Efor: S ≤ 2 gün · M ≈ 1 hafta · L > 1 hafta (kaba planlama; taahhüt değil).

---

## 7. 24 haftalık zaman çizelgesi

| Hafta | Odak | Çıktı |
|---|---|---|
| 1–2 | W1 paketleme, W2 quickstart tasarımı, W8 Related Work | Kurulum prototipi, taslak tablolar |
| 3–4 | W2 quickstart/doctor, W3 keyring çekirdeği, W5 CI/fuzz | Test Me v4 taslağı |
| 5–6 | **v1.3 Delivery** dondurma | Windows/Linux/macOS artefaktları, Test Me v4, release notları |
| 7–9 | W4 age 1.4 PoC, W6 benchmark, W3 pin/revocation | Interop raporu, benchmark tablosu |
| 10–12 | W4 RFC 9980 PoC, W5 SMT/kapsam, W2 erişilebilirlik | Conformance paketi |
| 13–14 | **v1.4 Interop & Scale** | Köprü demosu, benchmark, keyring/revocation |
| 15–18 | W7 KMS/HSM PoC, GUI prototipi, W8 ortak geri bildirimi | Tasarım + PoC raporları |
| 19–22 | W9 v3 araştırması, W4 dokümantasyon, W6 10 GiB testleri | v3 karar dosyası |
| 23–24 | **v1.5 Managed & Integrated** + v3 kapı kararı | Sürüm, karar kaydı, sonraki ufuk |

---

## 8. Başarı ölçütleri (bağımsız test hariç)

| Alan | v1.2 tabanı | 24 hafta hedefi |
|---|---|---|
| Platform | Windows x86_64 GNU | Windows + Linux + macOS; x86_64/arm64 |
| Kurulum | ZIP | En az 3 Windows paket yöneticisi + Homebrew/tarball + `cargo install` belgesi |
| İlk doğrulanmış dosya | ölçülmedi | **< 5 dakika** (README + quickstart) |
| Rust testleri | 62 Windows / 64 Unix | En az mevcut; yeni W3/W4/W6 testleri |
| Test Me | 55 kontrol | **≥ 70 kontrol** (v4) |
| Fuzz | 7 hedef, 60 s smoke + haftalık 180 s | Gecelik uzun koşu + trend raporu |
| SMT | 7 UNSAT | **≥ 10 UNSAT** (model düzeyi) |
| Interop | yok | age 1.4 roundtrip + RFC 9980 vektör köprüsü |
| Performans | temel ölçüm yok | Tekrarlanabilir benchmark; age'in ≥ %80'i (1 GiB) |
| Belgeler | var | Related Work, 4 kullanım senaryosu, göç rehberi, SSS |
| Topluluk | — | 3 tasarım ortağı, 10 dış geri bildirim, düzenli issue triyajı |
| Tedarik zinciri | SBOM, imza, reproducible (aynı makine) | Farklı runner doğrulaması, provenance, iç inceleme kaydı |

> Bağımsız denetim hedeflenmediği için "bağımsız doğrulama" satırı yoktur ve
> yayın etiketi değişmez. Bu tablo pazarlama değil, mühendislik takip panosudur.

---

## 9. Riskler ve önlemler

| Risk | Etki | Önlem |
|---|---|---|
| Kapsamın büyümesi (her rakip özelliği) | v1.3 gecikir | Sürüm başına en fazla 3 P0; P2'ler v1.5'e |
| Windows MSVC/arm64 geçiş maliyeti | Platform kapsamı sınırlı kalır | GNU artefaktını bozmadan paralel MSVC; CI'da matris |
| age/RFC 9980 köprüsünün karmaşıklığı | Interop yarım kalır | Yalnızca PoC + test vektörü; tam uyumluluk vaadi yok |
| Bağımsız denetim olmadığı için "güvenilir" algısı | Benimsenme yavaş | İç güvenceyi şeffaf yayınla; "denetlenmedi" uyarısını koru; köprü ve kullanım kolaylığı ile değer üret |
| Rakip hızı (age/jfcrypt/pqfe) | Fark kapanır | 6 haftada bir rekabet gözden geçirmesi; ayrıştırıcı imza/UX'e odak |
| Yeni kripto/format özellikleri | Güvenlik ve uyumluluk riski | v3 kapısı; v1/v2 dondurma; her özellik KAT + tehdit modeli |
| Tek geliştirici darboğazı | Sürdürülebilirlik | Küçük sürümler, otomasyon, iyi-first issue, dış katkı |

---

## 10. Bilinçli olarak yapılmayacaklar (bu ufukta)

- Bağımsız denetim/sertifikasyon (kapsam dışı; ayrı karar)
- FIPS/CC sertifikasyonu, resmi ACVP doğrulaması iddiası
- Tam OpenPGP uygulaması veya PKI/CA
- Bulut senkronizasyonu, mobil uygulama, sürücü/volume şifreleme
- Sıkıştırma, dosya deduplikasyonu, rastgele erişimli düzenleme
- Masking/DPA iddiası; tam biçimsel doğrulama; SLH-DSA; çoklu imza protokolü
- v3 formatını v1.3/v1.4 içine sıkıştırmak

---

## 11. İlk 14 gün için yapılacaklar (hemen başlangıç)

1. W1: Windows MSVC + `winget` manifest taslağı; Linux/macOS CI matrisi.
2. W2: `sable quickstart` akışını ve 5 dakikalık kullanıcı testini yaz.
3. W3: keyring/trust tasarım notu (TOFU, pin, revocation).
4. W5: gecelik fuzz + kapsam raporu; 3 ek SMT adayı.
5. W8: Related Work tablosu, "Sable vs age" SSS, 2 kullanım senaryosu.
6. Karar: v1.3 kapsamını dondur (P0: W1, W2, W3, W5, W8).

---

*Bu belge bir taahhüt değil, önceliklendirme ve karar aracıdır. Bağımsız test
gerektiren iddialar bu yol haritasının dışındadır; sürüm etiketleri ve güvenlik
uyarıları geçerliliğini korur.*
