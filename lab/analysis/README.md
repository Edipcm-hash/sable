# SL-128 Analiz Araçları (Araştırma)

> **Türkçe** | [English](README.en.md)

Bu dizin, `lab/sl128` Rust referansına ek olarak yapılan Python deneylerini içerir.
Hepsi **araştırma amaçlıdır**; hiçbiri güvenlik kanıtı değildir. SL-128 üretim dışıdır.
Betikler güncel SL-128 **v0.2** referansını (`lab/reference/sl128_ref.py`) kullanır.
v0.1 sayıları tarihseldir ve v0.2'ye taşınmaz; v0.2 ölçümleri
`lab/docs/ANALYSIS_v0.2.md`'dedir.

## Standart kütüphaneyle çalışanlar

Kök dizinden, Python 3.12+ ile (bu makinede sistem Python 3.14):

```powershell
python lab\analysis\f_probe.py --samples 6000     # F diferansiyel + çakışma + dönme
python lab\analysis\verify_trail.py                # 2-tur, ağırlık tahmini 7 adayının doğrulaması
python lab\analysis\rx_empirical.py                # ampirik RX taraması (α=0, 1–3 tur)
python lab\analysis\key_schedule_probe.py          # RC tekrarı, tersinirlik, ilgili-anahtar
python lab\analysis\linear_probe.py                # numpy gerekir; doğrusal korelasyon
```

`verify_trail.py` çıktısında v0.2 örnek anahtarı için 100.000 örnekte 705 eşleşme
(p≈0.00705) ölçüldü; dört rastgele anahtar 0.00700–0.00765 verdi. `rx_empirical.py`
bu örneklemde sinyal bulmaz; negatif sonuçtur. `key_schedule_probe.py` v0.2'de
68/68 sabitin benzersiz ve sıfırsız olduğunu doğrular; `RC(4)≠RC(39)` (v0.1'de
`RC(4)=RC(39)=0x0747f649` idi). `key_mix_pass` 2000/2000 tersinir çıkar.
`linear_probe.py` F için (N=200k) ve SL-128'in 2–8 turu için (N=100k) tek-bit
korelasyonların gürültü düzeyinde olduğunu gösterir; 1 turda 64 deterministik
yapısal korelasyon vardır (saldırı değil). `numpy` kurulu değilse:
`python -m pip install numpy`.

İntegral deneyi Rust örneğidir (release önerilir):

```powershell
cd lab\sl128
cargo run --release --offline --example integral_probe
```

16-bit alt/üst yarılar ve 20-bit alt kısımlarla 1..=10 tur denenir; sabit olmayan
dengeli çıktı kelimeleri yalnızca 4 tura kadar bulunur, 5+ turda yoktur
(ayrıntı: lab/docs/ANALYSIS.md §8.2).

## CASCADA ile otomatik SMT aramaları

CASCADA (MIT) harici bir araçtır; depo içine kopyalanmaz. `lab/tools/` git tarafından
izlenmez. Bu makinede kurulum:

```powershell
# 1) CASCADA klonu (ArxPy'nin yerine geçen araç)
git clone --depth 1 https://github.com/ranea/CASCADA.git lab\tools\CASCADA

# 2) Python 3.12 venv (CASCADA sınıf-property kullanımı Python 3.14 ile uyumsuz)
python -m pip install uv
python -m uv python install 3.12
python -m uv venv --python 3.12 lab\tools\.venv
python -m uv pip install --python lab\tools\.venv\Scripts\python.exe `
    cython sympy bidict cffi wurlitzer pysmt z3-solver numpy

# 3) Her çağrıdan önce
$env:PYTHONPATH = "C:\Users\Administrator\Desktop\DigEngine\lab\tools\CASCADA"
$env:PYTHONWARNINGS = "ignore"
$env:PYTHONIOENCODING = "utf-8"
```

Notlar:

- CASCADA `btor` (Boolector) örneklerinde docs'ta geçer; bu makinede `pyboolector` pip
  ile derlenemedi (CMake yok). Biz `z3` çözücüsünü kullandık.
- CASCADA'yı Python 3.12'de çalıştırmak gerekir; 3.14'te `classmethod @property`
  kullanımı artık desteklenmediğinden `isinstance() arg 2 must be a type` hatası alınır.

### Model ve aramalar

```powershell
# Modelin Python referansıyla aynı olduğunu doğrula + 1 tur optimal arama (hızlı)
lab\tools\.venv\Scripts\python.exe lab\analysis\cascada_sl128.py --initial-rounds 1 --final-rounds 1

# Sabit girdi farkı için 2 tur ağırlık araması (~1–5 s)
lab\tools\.venv\Scripts\python.exe lab\analysis\cascada_targeted.py `
    --rounds 2 --input-diff "80000000,00000000,00000000,00000000" --max-weight 40

# x1'de MSB farkı (bu makinede ~246 s sürdü)
lab\tools\.venv\Scripts\python.exe lab\analysis\cascada_targeted.py `
    --rounds 2 --input-diff "00000000,80000000,00000000,00000000" --max-weight 40

# RX denemesi (1 tur ağırlık araması 300 s'de tamamlanmadı)
lab\tools\.venv\Scripts\python.exe lab\analysis\cascada_rx_probe.py --initial-rounds 1 --final-rounds 1
```

`cascada_sl128.py` sabit anahtar modeli (tek-anahtar diferansiyeli) kullanır: sabit
`KEY_HEX` anahtarının tur anahtarları, sabit olarak CASCADA fonksiyonuna gömülür.
`cascada_targeted.py` dört girdi kelimesinin **tamamını** `var_prop2ct_prop` ile
sabitler. (İlk denemede yalnız sıfır olmayan kelimeler sabitleniyordu; çözücü "sıfır
sandığımız" kelimelere fark ekleyebiliyordu, bu hata düzeltildi.)

### Bilinen sınırlar / sonuçlar

- **CASCADA ağırlık modeli bu devre için yaklaşıktır** (v0.2'de `ch_model.error()≈8.3985`;
  v0.1'de ≈7.94 idi).
  Betik üretecin ilk öğesini alıp durur; bu nedenle çıktı "bulunan bir karakteristik
  ve ağırlık tahmini"dir; **optimal olduğu gösterilmez**. Bunu doğrulama ajanı buldu;
  başlık/çıktı buna göre düzeltildi. Daha uzun süre, üreteci tüketmek veya daha iyi
  bir çözücü/ayar gerekir.
- v0.1'de 1–2 tur tüm girdi farkları üzerinden optimal ağırlık araması 300 s'de tamamlanmadı;
  v0.2'de bu arama yeniden yapılmadı.
  `validity` modu yalnızca geçerli (optimize olmayan) karakteristikler döndürür.
- `(80000000,0,0,0)` → 2 tur, ağırlık tahmini 7: `(0,0,80000000,80c488c0)`. v0.2'de
  `verify_trail.py` ile p≈0.00705 (705/100000; teorik 2^-7≈0.00781). Bu, ilk bulunan izdir.
- `(0,80000000,0,0)` → v0.1'de 2 tur ağırlık tahmini ~27.23 (246.5 s); v0.2'de
  yeniden aranmadı.
- v0.1'de 3 tur `(80000000,0,0,0)` için bulunan ağırlık tahmini **26.313** adayı
  (çıktı `(00000000,80000000,004007c0,02040204)`) `trail_verify` ile 2^32 rastgele
  çiftte **0 eşleşme** vermişti (model beklentisi ≈51.5): doğrulanamadı. Bu v0.1
  adayıdır; v0.2'de 3-tur araması yeniden yapılmadı.
- v0.1'de 1 tur RX SMT araması 300 s'de tamamlanmadı; v0.2'de yeniden yapılmadı. Doğrusal SMT için `LinearMask`'in
  sabit eklemeli `BvAdd_{·,c}` kısmi modeli CASCADA'da yok; ampirik `linear_probe.py`
  kullanıldı (ayrıntı: `lab/docs/research/linear-cryptanalysis.md`).
- CASCADA/ArxPy/venv `lab/tools/` altındadır ve `.gitignore` ile dışlanır; depo
  çalışması için bu araçlar gerekmez. Yalnızca `sl128` Rust crate'i bağımsız çalışır.
