# Sable ve Sable Lab — Bağımsız Doğrulama Notu

> **Türkçe** | [English](independent-verification.en.md)

- **Tarih:** 2026-12-20, 00:07–00:20 (+03:00)
- **İncelenen commit:** `d2cac9be7db723b3723ab9c75d0faf70599e42cc` — `feat(lab): literature review, deeper analysis and 2-round SL-128 differential trail` (dal: `main`)
- **Başlangıç durumu:** `git status --short --branch` yalnızca `## main` döndürdü; çalışma ağacı temizdi. Üst üste üç commit: `d2cac9b`, `8992e8c`, `ff9c275`.
- **Yöntem:** Yalnızca okuma, kod incelemesi ve yeniden çalıştırma. Bu nottan başka dosya yazılmadı, commit yapılmadı, geçici dosya silinmedi. Cargo komutlarının kendi derleme çıktıları (`target/`) olağan derleme yan etkileridir.

> **Eşzamanlı değişiklik uyarısı.** Ana ajan inceleme sırasında çalışmaya devam etti. Başlangıçta temiz olan ağaç, 00:20 itibarıyla şu hâldeydi: `Cargo.lock`, `Cargo.toml`, `README.md`, `lab/README.md`, `lab/analysis/README.md`, `lab/docs/ANALYSIS.md`, `lab/docs/DESIGN.md`, `lab/docs/LITERATURE.md`, `lab/sl128/src/lib.rs`, `src/main.rs` değiştirilmiş; `lab/analysis/key_schedule_probe.py`, `lab/analysis/linear_probe.py`, `lab/docs/research/integral-algebraic.md`, `lab/docs/research/linear-cryptanalysis.md`, `lab/docs/research/related-key-followup.md`, `lab/sl128/examples/integral_probe.rs` izlenmeyen yeni dosyalar olarak eklenmişti. `HEAD` hâlâ `d2cac9b` idi. Aşağıdaki sayısal doğrulama ve satır numaraları, aksi belirtilmedikçe `d2cac9b` içeriğine aittir; `lab/sl128/src/lib.rs` değişikliği yalnızca kullanılmayan yeni bir yardımcı fonksiyon eklediğinden mevcut davranışı değiştirmez. Rapor sonundaki "çalışma ağacı" bulguları ana ajanın yarım kalmış düzenlemelerine aittir, commit'in kusuru değildir.

## 1. Sonuç özeti (PASS/FAIL)

| # | Kontrol | Sonuç | Kanıt |
|---:|---|---|---|
| 1 | Başlangıç git durumu | PASS | `main`, `d2cac9b`, temiz ağaç; sonraki kirlilik §5'te |
| 2 | Üretim testleri | PASS | `.\scripts\build.ps1 test --offline --quiet`: 5 birim + 3 CLI + 9 entegrasyon + 1 doküman = **18/18**, exit 0; ana ajan değişikliklerinden sonra tekrar 18/18 |
| 3 | Üretim clippy | PASS (doğrudan cargo) / FAIL (betik sarmalayıcısı) | `cargo clippy --offline --all-targets --quiet -- -D warnings`: exit 0; `build.ps1` üzerinden aynı argümanlar `unexpected argument '-D'` verdi |
| 4 | README/CHANGELOG test sayıları | PASS | Kök README: 18 test (5+9+3+1), gözlenen 18. Lab README: "13 Rust testi", gözlenen 6+7=13 |
| 5 | Güvenlik iddialarının dürüstlüğü | PASS ( küçük hata-türü ifade farkları hariç) | "Üretimde kullanmayın / bağımsız denetim yok / gönderen imzası yok" belgelerde ve kodda tutarlı |
| 6 | Lab testleri | PASS | `lab/sl128`: 6 lib + 7 entegrasyon = **13/13**, exit 0; son hâlde de 13/13 |
| 7 | Lab clippy + fmt | PASS | `cargo clippy --offline --all-targets --quiet -- -D warnings` exit 0; `cargo fmt --check` exit 0 |
| 8 | `sl128 survey` (§7.1) | PASS | 63.893, 64.065 ve etki matrisi 0.5000 / 0.0626 / 0.2500 / 0.7344 birebir |
| 9 | `f_probe.py --samples 6000` (§7.2) | PASS | MSB 0.00850, `0x80c488c0`, çakışmalar birebir |
| 10 | `verify_trail.py` (§7.3) | PASS | 777/100000, p≈0.00777; dört rastgele anahtar da tabloyla aynı |
| 11 | CASCADA 2-tur izi (varlık ve olasılık) | PASS | `found weight=7 time=1.3s`, iz ve çıktı farkı birebir |
| 12 | Dört girdi kelimesinin sabitlenmesi | PASS | Kod: `cascada_targeted.py:55-59` dört indeksin tamamı için `Constant`; CASCADA bunları `BvComp` ile kısıtlıyor |
| 13 | "Sabit girdi için en iyi/optimal ağırlık 7" | **FAIL / kanıtlanmadı** | `ch_model.error() = 7.9407 > 0`; betik ilk üretilen izde duruyor (§3.1) |
| 14 | `--input-diff` ayrıştırması | PASS (çalışıyor) / zayıf doğrulama | 4 kelime, boşluk/virgül kabul; aşırı uzun/negatif değerler sessizce maskeleniyor (§3.2) |
| 15 | Python referansı + Rust KAT | PASS | `sl128_ref.py: 9 vectors verified`; Rust testlerinde KAT 9/9; `sl128 selftest: OK` |
| 16 | Göreli bağlantılar (`d2cac9b`) | PASS | 20 Markdown dosyası, 60 göreli bağlantı, **0 eksik** (`lab/tools` ve `lab/docs/research` dâhil) |
| 17 | Çalışma ağacı bağlantıları (00:20) | FAIL (geçici) | 23 Markdown dosyası, 69 bağlantı, 1 eksik: `README.md` → `RELEASE_NOTES_v0.1.0-alpha.1.md` henüz yok |

**Genel değerlendirme:** Araştırma hattı yeniden üretilebilir ve sayısal iddiaları dürüst tutulmuş; ancak CASCADA aramasının "optimal" yorumu için bir metodolojik çekince var (§3.1) ve birkaç küçük belge/kod tutarsızlığı bulundu. Üretim Sable testleri yeşil olsa da bu bir güvenlik kanıtı değildir; belgelerin kendisi de bunu açıkça söylüyor.

## 2. Yeniden çalıştırma ayrıntıları ve §7 karşılaştırması

Ortam: `rustc 1.100.0`, `cargo 1.100.0`, sistem Python 3.14.10; CASCADA venv'i Python 3.12.16. Komutlar kök dizinden veya belirtilen dizinden çalıştırıldı.

**Üretim Sable.** `.\scripts\build.ps1 test --offline --quiet` beş ayrı test hedefi çalıştırdı: `src/lib.rs` birim testleri 5/5, `tests/cli.rs` 3/3, `tests/roundtrip.rs` 9/9, doküman testi 1/1; toplam 18, hepsi geçti. Bu sayı `README.md:115-118`, `CHANGELOG.md:54` ve `docs/ARCHITECTURE.md` §7'deki "18 test (5 birim, 9 entegrasyon, 3 CLI, 1 doküman)" ile uyumlu. `tests/roundtrip.rs` gerçekten parça sınırlarını (0, 1, tam 64 KiB, 2×64 KiB+5), çok alıcıyı, başlık/gövde bit değişimini, kesmeyi, eklemeyi, parça yer değiştirmeyi, yanlış kimliği ve biçim reddini kapsıyor; `tests/cli.rs` gerçek ikiliyle çalışıyor.

Clippy için `.\scripts\build.ps1 clippy --offline --all-targets --quiet -- -D warnings` PowerShell 7.7.1 altında başarısız oldu: sarmalayıcı `-D warnings` argümanını `--` ayırıcısı olmadan geçirdiği için cargo "unexpected argument '-D' found" dedi. Aynı komut, `.tools\bin` PATH'e eklenmişken doğrudan `cargo clippy --offline --all-targets --quiet -- -D warnings` olarak çalıştırıldığında exit 0 verdi. Yani kod temiz; kusur `scripts/build.ps1:6-9, 47-61` argüman iletiminde. Not: `--quiet` ve `-- -D warnings` içeren clippy komutu README'de belgelenen kullanım biçimi değildir; yine de ana ajanın istediği komut bu sarmalayıcıyla çalışmıyor.

**Lab test/öndenetim.** `lab/sl128` içinde `cargo test --offline --quiet`: 6 kütüphane testi ve 7 entegrasyon testi geçti (13/13). `cargo clippy --offline --all-targets --quiet -- -D warnings` ve `cargo fmt --check` sessizce exit 0. `lab/README.md:76` "13 Rust testi" ve `lab/docs/ANALYSIS.md` §7.4 "13 (6 birim + 7 entegrasyon)" ile uyumlu. Kök README'deki "13 Rust testi" ifadesi yok; oradaki sayı 18'dir; bu iki sayı farklı paketlere aittir ve ikisi de doğru.

**`survey` (release).** `cargo run --release --offline --quiet -- survey` çıktısı §7.1 ile birebir aynı: düz metin çığ ortalaması **63.893** (min 63.094, max 64.508, std 0.361, tüm bitler 45/84); anahtar çığ ortalaması **64.065** (min 63.449, max 64.410, tüm bitler 46/82); tur ortalamaları 1=8.412, 2=23.927, 3=39.878, 4=55.372, 5=63.577, 6=64.037, 8=64.078, 16=64.080, 32=63.893; etki matrisi ort **0.5000**, std **0.0626**, min **0.2500**, max **0.7344**, <0.40: 845, >0.60: 880. Çıktıdaki "güvenlik kanıtı değildir" uyarısı da yerinde.

**`f_probe.py --samples 6000`.** Yaklaşık 1.3 s sürdü, exit 0. İlk tur anahtarları `k0=ba939539 k1=9b63beb7`. Δ=0x80000000 → `0x80c488c0`, p≈**0.00850**, ikinci p≈0.00467. İlk beş satır §7.2 tablosuyla aynı (0x00008000→0x88c080c4 %0.00317; 0x00800000→0xc080c488 %0.00267; 0x00000080→0xc488c080 %0.00200; 0x00040000→0xc6040664 %0.00183). Dokuz anahtarın hepsinde en iyi çıktı farkı `0x80c488c0`, p aralığı **0.00617–0.00933**. Çakışmalar birebir: `F(0x0000d51c)=F(0x0000e876)=0x99e0c2f1` (xor `0x00003d6a`), sabit anahtarla `F(0x0001271c)=F(0x000162bb)`, sıfır anahtarla `F(0x0000cfc7)=F(0x000120c6)`. Aynı anahtarla döndürülmüş girdi r∈{1,7,8,12,16,31} için 0/20000; girdi+iki alt anahtar birlikte döndürülünce r=1: 33/20000, r=31: 34/20000, r=12: 1/20000, diğerleri 0. F non-injektiftir ve belirtilen tüm sayılar doğrudur. (Dosyadaki birinci tablo ile "anahtar bağımlılığı" bölümünün ilk satırı aynı anahtar için farklı rastgele akış kullanır: 0.00850 vs 0.00817; bu bir tutarsızlık değil, iki ayrı örneklemdir.)

**`verify_trail.py`.** Yaklaşık 1.7 s, exit 0. 2 tur, Δin `(80000000,0,0,0)` → Δout `(0,0,80000000,80c488c0)`: örnek anahtar **777/100000 = 0.00777**; rastgele-0..3 sırasıyla 150, 158, 145, 161 / 20000 (0.00750, 0.00790, 0.00725, 0.00805). §7.3 tablosuyla birebir; 2^-7=0.0078125 beklentisiyle istatistiksel olarak uyumlu.

**Python referansı ve KAT.** `python lab\reference\sl128_ref.py` → `sl128_ref.py: 9 vectors verified (independent Python reference)`, exit 0. Rust KAT testi 9/9 geçti; `sl128 kat` dokuz `case=` satırı yazdırdı ve ilk vektör (`58d73382...`) belgedeki ile aynı; `sl128 selftest` → `selftest: OK`. Rust ve Python referansları aynı KAT dosyasında buluşuyor; bu iki uygulamanın birbirinin kopyası olmadığı ayrı dillerde yazılmış olmalarından anlaşılıyor, ancak bağımsız güvenlik incelemesi değildir.

**Bağlantılar.** `d2cac9b` ağacında 20 Markdown dosyasındaki 60 göreli bağlantı tarandı; kod blokları ve satır içi kod dışarıda bırakıldı, HTTP(S)/çapa bağlantıları sayılmadı. Eksik yok. `lab/docs/research/*.md` dosyalarındaki bağlantılar da mevcut (ör. `key-schedule-design.md` ve `related-key-followup.md` ikişer göreli bağlantı içeriyor). `lab/tools` yalnızca kod içinde anılıyor; ona giden kırık bir Markdown bağlantısı yok. Bağlayıcı bir uyarı: bu araç dizini git tarafından izlenmiyor; bağlantıların varlığı diskteki kuruluma bağlı.

## 3. CASCADA incelemesi

Kurulum mevcut: `lab/tools/CASCADA` git deposu `bde2ab2 added setup.py` başlığında; `lab/tools/.venv/Scripts/python.exe` Python 3.12.16, içinde z3 5.5.0, pysmt 0.10.0, sympy 1.14.0, numpy 2.5.5 var. `lab/tools/` git tarafından izlenmiyor (`.gitignore`), bu yüzden temiz bir klonda CASCADA betikleri çalışmaz; analiz README'si bunu doğru şekilde belgeliyor.

**İstenen komut çalıştırıldı** (`PYTHONPATH=lab\tools\CASCADA`, venv Python'u, `--rounds 2 --input-diff "80000000,00000000,00000000,00000000" --max-weight 40`): önce "CASCADA modeli Python referansıyla aynı: OK (0,1,2,4,8 tur)", ardından `found weight=7 time=1.3s` ve

```text
Ch(w=7, id=80000000 00000000 00000000 00000000, od=00000000 00000000 80000000 80c488c0)
```

Exit 0, toplam duvar saati 2.2 s. Uzun SMT aramaları (x1'de MSB için ~246.5 s, 3 tur, tüm-girdi optimal) başlatılmadı.

### 3.1 Dört kelimenin sabitlenmesi doğru; ancak "optimal" iddiası kanıtlanmadı

`cascada_targeted.py:54-59`: `ch_model = ChModel(SL128ReducedFixedKey, XorDiff, ["dp0","dp1","dp2","dp3"])`; döngü `for i, value in enumerate(words)` ile **dört** `ch_model.input_diff[i]` için `v2c[...] = Constant(value, 32)` koyuyor. Sıfır kelimeler dâhil hepsi atanıyor. CASCADA `ChFinder.__init__` bu sözlüğü `collections.OrderedDict`'e alıp her biri için `BvComp(vp.val, cp.val)` bağlantısını `initial_constraints`'e ekliyor ve her değişkenin modelde bulunduğunu `raise_exception_missing_var=True` ile doğruluyor (`lab/tools/CASCADA/cascada/smt/chsearch.py:358-370, 448-460`). `exclude_zero_input_prop=True` burada ek bir güvence; dört kelime sıfır olamayacağından zaten girdi sıfır değil. Yani "dört girdi kelimesinin tamamı sabitleniyor" iddiası kod düzeyinde doğru. `--input-diff` metni `x0,x1,x2,x3` sırasıyla dört 32-bit kelimeye ayrıştırılıyor; `Constant(value, 32)` ile kelime genişliği doğru.

**Bulgu (orta önem, araştırma metodolojisi).** `ChModel.error()` bu model için **7.940755190794647…** (sıfır değil); `num_frac_bits()=3`, `max_weight()=611`. CASCADA'nın `find_next_ch_increasing_weight` belgeleri (`chsearch.py:783-849`): ilk üretilen karakteristiğin *kanıtlanmış optimal* olması yalnızca hata sınırı sıfırken geçerlidir; hata sıfırdan büyükse arama `ŵ` ile `ŵ+e` arasındaki izleri üretmeye devam eder ve **son üretilen** optimal olandır. Betik ise `for ... in generator` döngüsünde ilk öğeyi yazdırır ve `break` eder (`cascada_targeted.py:71-82`); `stop_after_optimal=True` bu erken çıkış yüzünden işlevsiz kalır. Bu nedenle "weight=7" değeri *bulunan ilk geçerli izin* ağırlığıdır ve ampirik olasılık 2^-7'ye yakındır; fakat "sabit girdi farkı için en iyi/optimal ağırlık 7'dir" sonucu bu koşuda ispatlanmamıştır. `ANALYSIS.md` §7.3'ün son cümlesi ("yalnızca verilen sabit girdi farkı için bulunan en iyi ağırlıktır") ve `cascada_targeted.py:3` "en iyi ... araması" ifadesi bu yönüyle fazla güçlüdür. Öneri: ya başlıkta/sonuçta "ilk bulunan iz, ağırlık 7; bu modelde hata sınırı 7.94 olduğundan sabit girdi için optimal olduğu bu çalıştırmayla kanıtlanmadı" de, ya da `break` kaldırılıp üretici tüketilerek son (optimal) iz raporlanmalı — bu daha uzun sürebilir. İzin varlığı ve ampirik olasılık iddiası etkilenmez.

### 3.2 `parse_input_diff` sessiz maskeleme yapıyor

`cascada_targeted.py:31-35`: metin boşlukları virgüle çevriliyor, parçalar `int(p, 16) & 0xFFFFFFFF` ile okunuyor; yardım metni "her biri 8 hex hane" dese de uzunluk doğrulanmıyor. Denendi: `180000000` → `0x80000000`, `-80000000` → `0x80000000`, `8` → `0x00000008`; hepsi sessizce kabul ediliyor. Bu, araştırmacının farkında olmadan düşündüğünden başka bir girdi farkı aramasına yol açabilir. Düşük-orta önemde doğrulama kusuru; öneri: her parça için `len(p)==8` ve `int(p,16) <= 0xFFFFFFFF` koşulu ve `--rounds` için `1..=32` aralık denetimi. `--input-diff` boşlukla ayrılmış biçimi de kabul ediyor; bu zararsız bir genişletme.

## 4. Üretim Sable kod-iddia incelemesi

**İddialarla uyumlu olanlar.** `src/container.rs` 64 KiB (65536 B) parçalarla akış yapıyor; her parça için nonce `önek(8) || sayaç(4, big-endian)` (satır 427-432), AAD `tam başlık || "sable/v1/chunk" || sayaç || son bayrağı` (434-441); şifreleme ve çözmede aynı kurulum kullanılıyor. Çözmede son olmayan parçaların tam 64 KiB olması zorunlu (683-685), son bayraktan sonra fazladan bayt reddediliyor (712-718), sayaç taşması hata veriyor (525-527, 720-722). Başlık sihir/sürüm/suite/parça boyutu/ayrılmış bayt/alıcı sayısı bakımından doğrulanıyor (196-217), alıcı sayısı 1..=1024 (215-217), uzunluklar sabit. Her alıcı için taze `StaticSecret` ve ML-KEM kapsüllemesi yapılıyor (352-425); KEK `HKDF-SHA-256(salt=file_id, ikm=ss_x||ss_ml||eph_pk||mlkem_ct||alıcı_pk||alıcı_ek, info=...)` (320-348) ve CEK AES-256-GCM ile `wrap_aad = sabit başlık || recipient_id || eph_pk || mlkem_ct || wrap_nonce` kullanılarak sarılıyor (302-316, 400-411). Aynı alıcı iki kez reddediliyor (460-465). Boş dosya tek son parça oluyor; tam kat dosyalarda bir bayt ileri okuma ile `is_final` doğru belirleniyor (498-523). `src/lib.rs` ve `src/main.rs` `#![forbid(unsafe_code)]` taşıyor; `Cargo.toml`'da imza/ML-DSA bağımlılığı yok; README §"Bilinen sınırlar" ve SECURITY "gönderen kimlik doğrulaması yok, üretimde kullanmayın, bağımsız denetim yok" diyor ve bu kodla uyumlu. `Identity`/`RecipientPublic` için `identity.rs:417-515` Argon2id varsayılanı 19 MiB, t=2, p=1 ve AES-256-GCM sarması; `.sdrk` 2498 bayt; parametre aralıkları sınırlı (342-364) — belgelerle uyumlu.

**Bulgular (önem sırası).**

1. **(Düşük-orta, gizli malzeme temizliği)** `encrypt_with_rng` içindeki 64 KiB düz metin tamponu yalnızca mutlu son yolunda `zeroize` ediliyor (`container.rs:494, 554`). Ara `return Err` yollarında (526, 539, 543-545) tampon sıfırlanmadan `Vec` düşüyor. README "Gizli malzeme için `zeroize`" ve THREAT_MODEL T9 genel bir ifade kullanıyor; T9'un "kopyalar/derleyici optimizasyonları kapsanmaz" çekincesi var ama bu hata-yolu boşluğu açıkça yazılmamış. Kriptografik kırılma değil; düzeltme: `Zeroizing<Vec<u8>>` veya `Drop` guard kullanmak. `decrypt` tarafında `plaintext.zeroize()` yazma sonrası yapılıyor (709-710), orada da yazma hatası sıfırlamayı atlar.
2. **(Düşük, atomiklik iddiası)** `src/main.rs:314-327` `commit_temp`: hedef varsa ve `--force` verilmişse önce `fs::remove_file(out)` (satır 322), sonra `tmp.persist(out)` (324). Bu, mevcut çıktının atomik olarak değiştirilmesi değildir; süreç remove ile persist arasında kesilirse veya persist başarısız olursa eski çıktı da yeni çıktı da kaybolur. Hatalı çözümde çıktı oluşmaması ve yanlış anahtarda eski dosyanın korunması doğru çalışıyor (remove ancak tüm kimlik doğrulama bittikten sonra çağrılıyor). README satır 36, ARCHITECTURE §2 ve ROADMAP "atomik çıktı" ifadesi `--force` yolu için fazla iyimser; düzeltme: platformun atomik değiştirme API'si veya en azından ifadeyi "yeni dosyada atomik yayın; --force ile önce silme" diye netleştirmek.
3. **(Düşük, belge-kod hata türü uyumsuzluğu)** `docs/THREAT_MODEL.md:58` (T3) "Başlık değişimi açık `Authentication` hatası verir" diyor. Oysa sihir, sürüm, suite, parça boyutu, ayrılmış bayt veya alıcı sayısı gibi yapısal alanların değişimi AEAD'ye gelmeden `Format`/`Unsupported` döndürüyor (`container.rs:196-217`); `identity.rs:459-460` yorumu da "bozulmuş başlık `Authentication` ile sonuçlanır" diyor, fakat `open_identity` sihir/sürüm/KDF/AEAD/parametre aralığı hatalarını `Format`/`Unsupported` ile ayırıyor (`identity.rs:462-488`). `tests/roundtrip.rs:177-180` yorumu doğru biçimde "biçim hatası ya da kimlik doğrulama hatası" diyor; T7 (`THREAT_MODEL.md:62`) da bu ayrımı kabul ediyor. Güvenlik etkisi yok, ama T3 ve `identity.rs` yorumu düzeltilmeli.
4. **(Düşük, belge)** `d2cac9b` içindeki `lab/README.md:62-63` analiz betikleri listesinde `verify_trail` iki kez yazılmış ve mevcut `cascada_rx_probe.py` atlanmış. Ana ajanın sonradan düzenlediği çalışma ağacındaki listede bu düzeltilmiş görünüyor; commit'te hata olarak kayda geçti.
5. **(Araç, düşük)** `scripts/build.ps1` clippy argümanlarını yukarıdaki gibi bozuyor; README'de bu betiğin yalnızca test/build örnekleri var, ama ana ajanın istediği clippy komutu bu sarmalayıcıyla çalışmıyor. Düzeltme: `& cargo @CargoArgs` çağrısından önce `--` ayırıcısını korumak veya PowerShell 7'de `--%` kullanmamak için argümanları açıkça iletmek.

## 5. Çalışma ağacındaki geçici tutarsızlıklar (00:20 itibarıyla)

Bunlar `d2cac9b`'in değil, ana ajanın sürmekte olan düzenlemelerinin durumudur:

- `Cargo.toml` sürümü `0.1.0-alpha.1`'e çekilmiş, `src/main.rs` uyarısı `CARGO_PKG_VERSION` kullanacak şekilde değiştirilmiş ve README başlığı "v0.1.0-alpha.1 ALPHA" olmuş; ancak `CHANGELOG.md` hâlâ "Üretim Sable sürümü **değişmedi**; yalnızca `lab/` ... geliştirildi" diyor (satır 8) ve en üstteki sürüm bölümü hâlâ "Araştırma hattı — Unreleased". Sürüm yükseltmesi için changelog/alpha notu güncellenmeli.
- `README.md` yeni `RELEASE_NOTES_v0.1.0-alpha.1.md` dosyasına bağlantı veriyor; dosya o anda mevcut değildi (`Test-Path` → `False`). Bu, `d2cac9b`'te olmayan, çalışma ağacına eklenen tek kırık göreli bağlantıydı. Ya dosya eklenmeli ya bağlantı kaldırılmalı.
- `Cargo.lock` da değişmiş; sürüm alanı dışında içerik farkı kontrol edilmedi.

## 6. Yapılmayanlar / sınırlar

- Uzun SMT aramaları (x1'de MSB için 2 tur ~246.5 s, 3 tur, tüm-girdi optimal) tekrar çalıştırılmadı; bu değerler yalnızca belgeden alındı, bağımsız doğrulanmadı.
- `rx_empirical.py`, `cascada_rx_probe.py`, yeni `linear_probe.py`, `key_schedule_probe.py` ve `integral_probe` bu incelemede çalıştırılmadı; ana ajanın yeni eklediği dosyalar ayrıntılı incelenmedi.
- Fuzzing, resmi ACVP/KAT, yan kanal ölçümü, bellekte kalıntı incelemesi, kendi kriptografik güvenlik analizi yapılmadı. Bu inceleme "iddia/uygulama tutarlılığı ve yeniden üretilebilirlik" denetimidir.
- Testlerin geçmesi güvenlik kanıtı değildir; SL-128 v0.1 bağımsız kriptanaliz görmeden güvenli sayılamaz. Sable v0.1.0/0.1.0-alpha.1 üretimde gerçek sırlar için kullanılmamalıdır.

---

## Final follow-up — düzeltmelerin yeniden doğrulaması (2026-12-20, 00:24–00:25 +03:00)

**Durum:** `HEAD` hâlâ `d2cac9be7db723b3723ab9c75d0faf70599e42cc`; yeni commit yok. Düzeltmelerin tamamı çalışma ağacında, izlenmeyen/commit edilmemiş hâlde. İnceleme sırasında ana ajan düzenlemeye devam etti: ilk lab clippy koşum `examples/trail_verify.rs:34` için `chunks_exact_to_as_chunks` lint'iyle exit 101 verdi; dosya 00:24:28'de `as_chunks::<2>()` kullanacak şekilde güncellendi ve sonraki clippy koşuları exit 0 verdi. Aşağıdaki "PASS" sonuçları, 00:24:54 civarındaki son hâle göredir. Bu follow-up'ta da yalnızca bu rapor dosyası değiştirildi.

| Düzeltme | Yeniden doğrulama | Sonuç |
|---|---|---|
| "Optimal" iddiasının kaldırılması | `cascada_targeted.py` 2 tur için çalıştırıldı: `model error ... = 7.940755190794647333788340928`, ardından `found characteristic cascada_weight=7 (optimal olduğu gösterilmedi) time=1.3s` ve öncekiyle aynı `Ch(w=7, id=80000000 ... od=...80c488c0)`. `ANALYSIS.md:205-211` ve §8.5 açıkça "optimal olduğu gösterilmedi" diyor; README/lab README de "ağırlık tahmini" kullanıyor. | PASS |
| `parse_input_diff` sıkı doğrulama | `80000000,00000000,00000000,00000000` ve boşluklu/uppercase biçim kabul; `80000000,0,0,0`, `180000000,...`, `-80000000,...`, `8000000g,...`, `0x8000000,...`, 3 veya 5 kelime `ValueError` ile reddedildi. Kod: `cascada_targeted.py:36-47`. | PASS |
| `Zeroizing` düz metin tamponları | `src/container.rs:495` `Zeroizing::new(vec![0u8; chunk_len])`; `:700` çözülen parça `Zeroizing::new(...)`, yazma `:712`; erken hata dönüşlerinde de Drop sıfırlıyor. Kök testler 18/18, clippy temiz. | PASS |
| `--force` atomiklik ifadeleri | `README.md:38-39`, `ARCHITECTURE.md` modül tablosu, `ROADMAP.md`, `CHANGELOG.md:74-77` artık normal yolda yeniden adlandırma, `--force` yolunda önce silme ve "tam atomik değil" diyor. | PASS |
| Başlık hata türleri | `docs/THREAT_MODEL.md` T3 yapısal ihlalleri `Format`/`Unsupported` olarak ayırıyor; `src/identity.rs` doc yorumu aynı yönde düzeltilmiş. | PASS (bir kalıntı için aşağıya bakın) |
| lab README dosya listesi | `lab/README.md` artık `cascada_*` ve `cascada_rx_probe.py` dâhil doğru listeyi içeriyor; `verify_trail` tekrarı yok. | PASS |
| `build.ps1 -DenyWarnings` | `.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings` exit 0. Kök `.\scripts\build.ps1 test --offline --quiet` yine **18/18** (5 birim + 3 CLI + 9 entegrasyon + 1 doküman), exit 0. | PASS |
| Alpha sürüm notları ve dosyalar | `RELEASE_NOTES_v0.1.0-alpha.1.md` mevcut; `CHANGELOG.md` en üstte `[0.1.0-alpha.1] — 2026-12-20`; `Cargo.toml` sürümü `0.1.0-alpha.1`. Yeni dosyaların hepsi diskte. | PASS (eski madde kalıntıları için aşağıya bakın) |

**Testler.** Lab: `cargo test --offline --quiet` → 6 kütüphane + 7 entegrasyon = **13/13**, exit 0; `cargo clippy --offline --all-targets --quiet -- -D warnings` → exit 0; `cargo fmt --check` → exit 0; `cargo build --offline --examples --quiet` → exit 0. Kök: 18/18, `-DenyWarnings` clippy exit 0.

**Bağlantılar.** Güncel çalışma ağacında 25 Markdown dosyasında **89 göreli bağlantı** tarandı; **0 eksik**. `RELEASE_NOTES_v0.1.0-alpha.1.md`, `lab/sl128/examples/{trail_verify,integral_probe}.rs`, `lab/analysis/{linear_probe,key_schedule_probe}.py` ve üç yeni `lab/docs/research/*.md` dosyası mevcut. Önceki follow-up'ta kırık olan `README → RELEASE_NOTES` bağlantısı artık çözülüyor.

### 3-turlu aday ve `trail_verify.rs` kodu

Kod, belgedeki adayı doğru biçimde sınıyor:

- `trail_verify.rs:19-22`: anahtar `5e8dc401...f69e31c` (CLI `avalanche` örnek anahtarı), `ROUNDS=3`, `DELTA_IN=[0x80000000,0,0,0]`, `DELTA_OUT=[0,0x80000000,0x004007c0,0x02040204]`; `ANALYSIS.md` §7.3/§8.5, `lab/README.md` ve `DESIGN.md` ile aynı sıra ve değerler.
- `:58-81`: örnek sayısı argv'den `u64` olarak okunuyor (varsayılan 2^28; `4294967296` kabul edilir); her turda SplitMix64'ten 128-bit blok `p` üretilip `p2 = p XOR DELTA_IN` yapılıyor; iki blok `encrypt_block_reduced_with_schedule(..., 3)` ile şifrelenip dört kelimenin XOR farkı `DELTA_OUT` ile karşılaştırılıyor. Kullanılan fonksiyon ön-beyazlatma + 3 tur içeriyor, son-beyazlatma yok; son-beyazlatma sabiti farkı değiştirmediği için bu, tam şifredeki farkla aynı. `p` üzerindeki fark ön-beyazlatmadan önce uygulanıyor; sabit XOR farkı değiştirmediğinden CASCADA modelinin giriş farkıyla eşdeğer. Kodda bu test açısından hata bulunmadı.
- Beklenti hesabı: 2^32 × 2^-26.3126 ≈ 51.5; 2^28 için ≈3.2. `ANALYSIS.md` §8.5 tablosu 2^28 ve 2^32 için 0 eşleşme veriyor; "model doğruysa 2^32'de hiç eşleşmeme olasılığı ≈e^-51.5 (~10^-23)" yorumu doğru; "tek anahtar, tüm çiftleri kapsamaz, kesin çürütme değil" çekincesi de yerinde. `lab/README.md`, `LITERATURE.md:41-42,70`, `DESIGN.md`, `RESEARCH_PLAN.md`, `RELEASE_NOTES` ve `CHANGELOG` bu sonucu aynı biçimde aktarıyor.
- **Bağımsız yeniden çalıştırma sınırı:** 2^32 örnekli koşuyu ve 839 s'lik 3-tur SMT aramasını süre nedeniyle yeniden çalıştırmadım. `trail_verify` örneğini 1.000.000 örnekle çalıştırdım: 0 eşleşme, p̂=0, log2(p̂)=-inf; bu örneklemde model beklentisi yalnızca ≈0.012 olduğundan bu küçük koşu 2^32 sonucunu ne doğrular ne çürütür. Yani "0/2^32" ve "839 s" değerleri ana ajanın raporundan geliyor; ben kodu ve belge tutarlılığını doğruladım, tam koşuyu birebir yeniden üretmedim.

### Kalan küçük belge tutarsızlıkları (kod değil)

1. `CHANGELOG.md:30,33` aynı `[0.1.0-alpha.1]` bölümünde hâlâ eski ifadeleri taşıyor: "CASCADA ile 2 turda ağırlık 7 karakteristik" ("tahmini" yok) ve "Tüm-girdi optimal 2 tur ve sabit girdili 3 tur aramaları zaman aşımına uğradı". Oysa aynı dosyanın 51-54. satırları 3-tur aramasının tamamlandığını ve adayın doğrulanamadığını söylüyor. Bu iki eski madde güncellenmeli.
2. `lab/docs/LITERATURE.md:113,120-122` içindeki geç bölüm hâlâ "2 turda ağırlık 7 karakteristik" ve "3 tur en iyi arama bu raporun son yazım anında çalışmaya devam ediyordu; sonucu gelirse ayrıca not edilir" diyor. Aynı dosyanın 41-42. satırları ve §8.5 ise adayın bulunduğunu, 0/2^32 eşleşme verdiğini söylüyor. İç çelişki giderilmeli; "ağırlık 7" ifadelerine "tahmini" eklenmeli.
3. `docs/FORMAT.md:79-80` hâlâ "Başlık veya şifreli bloktaki herhangi bir değişiklik ... `Authentication` hatası verir" diyor. Aynı belgenin 73-74. satırları sihir/sürüm/KDF/AEAD için `Unsupported` dediğinden ve `identity.rs` yorumu ile T3 düzeltildiğinden bu satır da "AEAD kapsamındaki değişiklik `Authentication`; yapısal ihlaller `Format`/`Unsupported`" olarak düzeltilmeli. (Küçük: `lab/analysis/README.md:12` yorumundaki "2-tur ağırlık-7 izi" de "ağırlık tahmini 7 adayı" olabilir.)

**Follow-up sonucu:** Önceki raporda maddelenen 7 düzeltmenin tamamı kodda/belgede karşılığını buldu; kök ve lab testleri, son hâlde clippy ve fmt temiz; bağlantıların tamamı çözülüyor. Kalan sorunlar yalnızca yukarıdaki üç eski belge paragrafıdır; kod, test veya güvenlik iddiası bakımından yeni bir yüksek/orta önemli bulgu yoktur. Bu yine bir güvenlik denetimi değildir; "testler geçti" güvenlik kanıtı değildir.
