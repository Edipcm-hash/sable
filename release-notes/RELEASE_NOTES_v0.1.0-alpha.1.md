# Sable v0.1.0-alpha.1 (Finn the Human) — ALPHA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v0.1.0-alpha.1.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `v0.1.0-alpha.1`
**Durum:** **ALPHA — deneysel, bağımsız denetim yok, üretimde kullanmayın.**

Bu, Sable projesinin ilk Alpha yayınıdır. İki ayrı parçayı birlikte içerir:
üretim adayı **Sable** (hibrit kuantum sonrası dosya şifreleme MVP'si) ve üretimden
tamamen ayrı **Sable Lab** araştırma hattı (kendi tasarladığımız deneysel SL-128
blok şifresi). Buradaki hiçbir şey bağımsız güvenlik denetiminden geçmemiştir.

> **ÖNEMLİ:** Sable ve SL-128 gerçek sırları korumak için güvenli değildir.
> Sable Lab'deki SL-128 özellikle **araştırma/öğrenme** amaçlıdır ve üretim
> Sable tarafından kullanılmaz. Bu sürümle hiçbir kritik veri şifrelenmemelidir.

## 1. Sürümde neler var?

### 1.1 Sable — hibrit kuantum sonrası dosya şifreleme (MVP, alpha)

Alıcı açık anahtarına yönelik dosya şifreleme aracı ve Rust kütüphanesi:

| Katman | Seçim |
|---|---|
| Anahtar kapsülleme | **X25519 + ML-KEM-768** hibrit KEM (FIPS 203) |
| Anahtar türetme | HKDF-SHA-256 (RFC 5869) |
| İçerik şifreleme | AES-256-GCM, 64 KiB parçalı akış, başlık/sayaç/son-bayrağı AAD'de |
| Kimlik dosyası | Argon2id + AES-256-GCM (`.sdrk`); açık anahtar `.sdrpub` |
| RNG | İşletim sistemi CSPRNG'si (`OsRng`/`getrandom`) |
| Gizli bellek | `zeroize`; `#![forbid(unsafe_code)]` |

Özellikler: çok alıcılı şifreleme, akışlı büyük dosya desteği, parola korumalı
kimlik, geçici dosya üzerinden çıktı (hatalı çözümde çıktı yayımlanmaz), varsayılan
olarak mevcut çıktının üzerine yazmama (`--force` gerekir).

CLI: `keygen`, `identity`, `encrypt`, `decrypt`, `inspect`.

**Üretim Sable'ında bu alpha için yapılan sertleştirme düzeltmeleri:**
şifreleme/çözme hata yollarında düz metin tamponları artık `Zeroizing` ile
sıfırlanıyor (önce yalnız başarı yolundaydı); `--force` çıktı değiştirmenin tam
atomik olmadığı belgelendi; yapısal başlık hatalarının `Format`/`Unsupported`,
AEAD kapsamındaki değişimlerin `Authentication` döndüğü belge/ doküman metinleri
düzeltildi. Kripto tasarımı, format ve KAT değerleri değişmedi.

### 1.2 Sable Lab — SL-128 v0.1 araştırma hattı (üretim dışı)

`lab/` altında kendi tasarladığımız deneysel blok şifresi:

- 128-bit blok (4×32-bit kelime), 256-bit anahtar, 32 tur.
- 4-dallı Tip-2 genelleştirilmiş Feistel ağı; F iki şeritli ARX (toplama, XOR,
  16/12/8/7 döndürmeleri); 128-bit ön/son XOR beyazlatma.
- 8 kelimelik anahtar durumunun 2 geçişli sıralı ARX karıştırmasıyla 34 blokluk
  anahtar programı (pre + 32 tur anahtarı + post).
- Bağımlılıksız Rust referansı, bağımsız Python referansı, 9 KAT vektörü.
- Araçlar: `kat`, `avalanche`, `survey`, `rounds`, `selftest`, `integral_probe`,
  `trail_verify` ve Python analiz betikleri (aşağıda).

**SL-128 v0.1 tasarımı bu sürümde değiştirilmedi.** Yeni literatür ve deneyler
sonucunda 32 turu tehdit eden bir kırılma bulunmadı; ancak aşağıdaki bilinen
kusur v0.2'de düzeltilmelidir.

## 2. Araştırma sonuçları (özet)

Ayrıntılar: [lab/docs/ANALYSIS.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/ANALYSIS.md),
[lab/docs/LITERATURE.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/LITERATURE.md),
[lab/docs/research/](https://github.com/Edipcm-hash/sable-lab/tree/main/docs/research/). Dört ilk not + üç ikinci tur notu +
bağımsız doğrulama raporu vardır (~100 kaynak kaydı, 39 seçili kaynak sentezde).

### 2.1 Literatürden

- Dört dallı Tip-2 GFN'de kelime difüzyonu optimaldir (`DRmax=4`) —
  Suzaki–Minematsu, FSE 2010.
- Jenerik GFN saldırıları: düşük turlu tam plaintext recovery (2–3 tur;
  ePrint 2026/1519); non-invertible F varsayımıyla 11 tura kadar ayırt etme,
  256-bit anahtar sınıfında 16 tura kadar anahtar kurtarma (Özdemir–Rijmen,
  ePrint 2025/2333). 32 tur bunların dışındadır; bu sonuçlar gerçek ARX F'sini
  ve bağımlı anahtar programını kanıtlamaz.
- GFN PRP/SPRP eşikleri sabit-tur teoremleridir; 128-bit güvence değildir.
- ARX'te diferansiyel/doğrusal iz arama (MILP/SAT/SMT), RX, boomerang, integral,
  DL ve cebirsel literatürü incelendi; CASCADA ile kendi modelimizi kurduk.

### 2.2 Deneylerde bulunanlar

- **Çok örnekli çığ:** 32 anahtar/blokta düz metin 63.893/128, anahtar
  64.065/128; 128×128 bit etki matrisi ortalaması 0.5000 (rastgele beklentiyle
  uyumlu).
- **F diferansiyelleri:** `Δx=0x80000000 → 0x80c488c0`, p≈0.006–0.009
  (dokuz farklı anahtarda aynı). F **non-injektiftir** (çakışma örnekleri).
- **2-turlu aday iz doğrulandı:** CASCADA ağırlık tahmini 7;
  `(80000000,0,0,0) → (0,0,80000000,80c488c0)`; ampirik p≈0.00777
  (777/100000; dört rastgele anahtarda ~0.0073–0.0081).
- **3-turlu CASCADA adayı doğrulanamadı:** ağırlık tahmini 26.313 olan aday
  `trail_verify` ile 2^32 rastgele çiftte **0 eşleşme** verdi (model beklentisi
  ≈51.5). CASCADA'nın ağırlık modeli bu devre için yaklaşıktır
  (`ch_model.error()≈7.94>0`); optimal olduğu gösterilmediği gibi aday ayırt edici
  olarak da kullanılamaz.
- **Doğrusal tarama:** 2–8 turda tek-bit korelasyonlar 100k örnekte gürültü
  düzeyinde (hiçbir |corr|>0.02 yok); 1 turda 64 yapısal deterministik korelasyon
  (saldırı değil). F'de 200k örnekte maks |corr| ≈0.0074–0.0083 (rastgele
  referans 0.00833). CASCADA `LinearMask` sabit eklemeli `BvAdd_{·,c}` kısmi
  modelini desteklemediği için doğrusal SMT araması yapılamadı.
- **İntegral/denge:** 16-bit/20-bit alt uzaylarla sabit olmayan dengeli çıktı
  kelimeleri yalnızca 4 tura kadar; 5–10 turda yok. Tam 32-bit kelime (2^32
  blok) ve division-property ispatı yapılmadı.
- **Anahtar programı:** `key_mix_pass` tersinirdir (2000/2000 test).
  **Bilinen kusur:** `RC(4) = RC(39) = 0x0747f649` tur sabiti tekrarı (blok 2/pass 0
  ve blok 19/pass 1). 68 sabitin 67'si tekil; sıfır yok. Kısa vadede saldırıya
  dönüştürülemedi; v0.2'de RC üreticisi tekrarsız hale getirilmeli.
- **İlgili-anahtar:** `K'=rol(K,r)`, `P'=rol(P,r)` için 1–2 tur, 20k örnekte
  sinyal yok. 6 özel anahtarın 34 bloğu benzersiz, sıfır blok yok. CASCADA ile
  tam 34 blokluk anahtar programı üzerinden optimize ağırlık araması yapılmadı.
- Ampirik RX taraması (sabit anahtar, α=0, 1–3 tur, 9 dönme, 20k örnek):
  bu örneklemde sinyal yok.

### 2.3 Yapılmayanlar / açık işler

- Bağımsız kriptografik denetim; biçimsel kanıt; FIPS/ACVP uyumu.
- 32 tur için kanıtlanmış güvenlik yok. "Saldırı bulunamadı" denebilir, "güvenli"
  denemez.
- Doğrusal/zero-correlation için CASCADA sabit-ekleme modeli yazılmadı;
  boomerang, DL, cebirsel derece/division-property, tam ilgili-anahtar SMT
  aramaları yapılmadı.
- Tüm-girdi optimal 2-tur araması, 1-tur RX SMT araması tamamlanmadı.
- RC sabiti tekrarı v0.2'de düzeltilecek; tasarım bu sürümde değiştirilmedi.

## 3. Doğrulama ve testler

| Kontrol | Sonuç |
|---|---|
| Üretim Sable testleri | **18/18** (5 birim, 9 entegrasyon, 3 CLI, 1 doküman) |
| Sable Lab Rust testleri | **13/13** (6 birim, 7 entegrasyon) + örnekler derlenir |
| `cargo clippy --all-targets -- -D warnings` (kök ve lab) | temiz |
| `cargo fmt --check` | temiz |
| Bağımsız Python referansı | **9/9 KAT** |
| CASCADA modeli ↔ Python referansı | 0, 1, 2, 4, 8 turda aynı |
| `sl128 survey` ölçümleri | ANALYSIS.md §7.1 değerleriyle birebir |
| `f_probe.py --samples 6000` | MSB p≈0.00850, 0x80c488c0; çakışmalar birebir |
| `verify_trail.py` | 777/100000 eşleşme, p≈0.00777 |
| `key_schedule_probe.py` | RC(4)=RC(39) tekrarı; tersinirlik 2000/2000 |
| `integral_probe` | 4 tura kadar sabit olmayan denge; 5–10 tur yok |
| `trail_verify` (3-tur adayı) | 0/2^32 eşleşme → aday doğrulanamadı |
| Bağımsız doğrulama ajanı | rapor: [independent-verification.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification.md) |

Bağımsız doğrulama ajanı, 20 Aralık 2026'da depo ve testleri ayrıca inceledi;
sayısal iddiaları birebir doğruladı. Bulduğu metodolojik/doküman sorunlar bu
yayından önce düzeltildi: CASCADA "optimal" yorumu, girdi farkı ayrıştırmasına
tam 8 hex hane doğrulaması, üretim hata yollarında `Zeroizing`, `--force` atomiklik
ifadesi, başlık hata türü belgeleri, `scripts/build.ps1` `-DenyWarnings` switch'i.
Bu rapordaki ilk inceleme, sürüm öncesi commit `d2cac9b` ve devam eden düzeltmeler
üzerindeydi; nihai durum için tüm testler yayın öncesinde yeniden koşuldu.

### Tekrarlama komutları

```powershell
# Üretim Sable
.\scripts\build.ps1 test --offline --quiet
.\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings
.\scripts\build.ps1 build --release --offline
.\target\release\sable.exe --version      # sable 0.1.0-alpha.1

# Sable Lab
cd lab\sl128
cargo test --offline --quiet
cargo clippy --offline --all-targets --quiet -- -D warnings
cargo fmt --check
cargo run --release --offline --quiet -- survey
cargo run --release --offline --quiet --example integral_probe
cargo run --release --offline --quiet --example trail_verify
cd ..\..
python lab\reference\sl128_ref.py
python lab\analysis\f_probe.py --samples 6000
python lab\analysis\verify_trail.py
python lab\analysis\rx_empirical.py
python lab\analysis\key_schedule_probe.py
python lab\analysis\linear_probe.py
```

CASCADA (harici, MIT) klonu/venv `lab/tools/` altında tutulur, depoya dahil
edilmez; kurulum ve çalıştırma: [lab/analysis/README.md](https://github.com/Edipcm-hash/sable-lab/blob/main/analysis/README.md).

## 4. Hızlı başlangıç

```powershell
# Bir kimlik üret (parola sorulur; alice.sdrk + alice.sdrpub)
target\release\sable.exe keygen --out alice.sdrk
target\release\sable.exe identity alice.sdrpub

# Şifrele / çöz / incele
target\release\sable.exe encrypt belge.txt --to alice.sdrpub
target\release\sable.exe decrypt belge.txt.sdr --key alice.sdrk
target\release\sable.exe inspect belge.txt.sdr
```

Kurulum, lisans notu, biçim ayrıntıları: [README.tr.md](../README.tr.md),
[docs/FORMAT.md](../docs/FORMAT.md), [docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md),
[docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md), [docs/ROADMAP.md](../docs/ROADMAP.md).
Kullanım yalnızca değerlendirme ve araştırmadır; üretim dağıtımı için bağımsız
denetim, ML-DSA gönderen imzası, resmi KAT/ACVP, fuzzing/yan kanal ve sertifikasyon
gibi kapıların tamamlanması gerekir.

## 5. Bilinen sınırlar (özet)

- **Gönderen kimlik doğrulaması yok** (ML-DSA imza katmanı yok); alıcının açık
  anahtarını bilen herkes onun çözebileceği bir dosya üretebilir.
- Meta veri gizliliği yok; ileriye dönük gizlilik yok; HSM/TPM, Windows ACL
  sertleştirmesi yok. Parola gücü kritik; parola/anahtar kaybı veri kaybıdır.
- Kullanılan kütüphaneler ve birleştirme kurgusu bağımsız denetim görmedi;
  `ml-kem 0.2.3` README'si bağımsız denetim olmadığını belirtir.
- SL-128 deneysel araştırma şifresidir; 32 tur gerekçelendirilmiş bir güvenlik
  kanıtına dayanmaz. RC sabiti tekrarı bilinen kusurdur.
- Biçim v1/SL-128 v0.1 alpha öncesi deneyseldir; geriye uyumluluk garantisi yok.
- Lisans henüz belirlenmedi (kaynakta `publish = false`).

## 6. Kaynak kod / atıf

Bu depo: `sable` ve `lab/sl128` Rust crate'leri; Python referansı ve analiz
betikleri; belgeler ve testler. Literatür atıfları için
[lab/docs/LITERATURE.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/LITERATURE.md) ve `lab/docs/research/` altındaki
notlara bakın. Ayrıntılı üretim belgeleri README ve `docs/` altındadır.

Bağımsız güvenlik denetimi, akademik hakemlik veya herhangi bir sertifikasyon
yoktur. Bu yazılım "olduğu gibi" sunulur; hiçbir açık ya da zımni garanti
verilmez. Hataları özel kanaldan bildirmek için [SECURITY.md](../SECURITY.md).
