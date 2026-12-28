# Sable v1.9 Format-Frozen, Unaudited (Speedy — Doğrulama ve Prototip Sürümü) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v1.9.en.md)

**Tarih:** 27 Aralık 2026  
**Etiket:** `v1.9.0`  
**Cargo sürümü:** `1.9.0`  
**Durum:** **Format-Frozen, Unaudited — dışarıdan test edilmedi, bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Speedy** (Teen Titans) — **Doğrulama ve Prototip Sürümü**. Hayranlar
tarafından seçilmiş ad; DC Comics veya Warner Bros. Discovery ile bir bağlantı ya da onay
ima edilmez.

## 1. Özet

v1.9, v1.8 sonrası doğrulama ve prototip sürümüdür. Bağımlılık geçişinden kalan doğrulama
boşluklarını kapatır ve hosted Windows reproducibility işini düzeltir. Tel v1/v2, kimlik
v1/v2, CLI davranışı ve JSON sözleşmesi değişmez; biçimler dondurulmuş kalır, v3
ertelenmiştir.

## 2. v1.8'den bu yana değişenler

- **Windows reproducibility — kök neden düzeltildi.** Tanılama binary'leri yalnızca
  24 bayt farklıydı: PE `TimeDateStamp`, üç tekrarlanan zaman damgası ve `RSDS` PDB
  GUID'i. Runner'ın varsayılan MSVC-host toolchain'i `windows-gnu` hedefinde bunları
  üretiyordu. GNU-host Rust `1.100.0-x86_64-pc-windows-gnu` sabitlemek iki hosted
  derlemeyi bayt-özdeş yapar (`6d62866a…`, run `52094140380`). İş artık **bloklayıcı**;
  CI run `52096025710` bu işle birlikte yeşildir. Hosted ve yerel hash'lerin eşitliği
  iddia edilmez.
- **Sınırlı bellek ve soğuk önbellek.** Yeni `scripts/bench_memory.py`:
  - Windows: 32 MiB Job Object sınırı, 256 MiB dosya; şifreleme 0,263 sn / 972,1 MiB/s,
    tepe 6,8 MiB; çözme 0,279 sn / 919,0 MiB/s, tepe 24,7 MiB; geri dönüş eşleşti.
    8 MiB sınırında çözme 19.922.944 baytlık Argon2id tahsisinde başarısız olur; bu
    sınırın uygulandığını doğrular.
  - Linux CI (`52090367120`): 96 MiB `RLIMIT_AS`, 512 MiB dosya; sıcak 342,0/352,0
    MiB/s, soğuk önbellek isteği 256,4/197,2 MiB/s; tepeler 3,6/22,2 MiB.
- **pqfe 1.7.1 benchmark'ı.** Yeni `scripts/bench_pqfe.py`: 64/128/1024 MiB'ta
  318,2/446,5/772,0 MiB/s şifreleme, 305,5/443,6/745,2 MiB/s çözme; tek koşu 10 GiB
  1.085,7/1.108,7 MiB/s. Bu, pqfe'nin **parola konteyneri** (Argon2id) yoludur; genel
  anahtarlı alıcı zarfı değildir.
- **GUI prototipi.** Yeni `scripts/sable_gui.py` ve `docs/GUI_PROTOTYPE(.en).md`:
  keygen/encrypt/decrypt/verify için Tkinter prototipi. Parola özel geçici dosya
  kullanır (POSIX 0600, Windows kullanıcı ACL'si) ve günlüğe yazılmaz. Ekran dışı
  anahtar→şifrele→çöz duman testi geçti. **Denetlenmedi ve paketlenmiyor.**
- **Fuzz yeniden koşusu.** Geçiş yapılmış bağımlılıklarla 180 sn/hedef × 7 hedef ×
  3 OS: run `52090590125` Ubuntu, Windows ve macOS'ta geçti.
- **CI:** yeni `memory-check.yml` Linux sınırlı bellek ve soğuk önbellek kontrollerini
  çalıştırır; Windows reproducibility işi artık tanılama yüklemesi taşımaz ve
  bloklayıcıdır.
- **Belgeler:** benchmark, yol haritası kapanışı, tehdit modeli, sürüm süreci, betik
  dizini ve uyumluluk notları güncellendi; v1.7/v1.8 tarihsel satırları geri getirildi.

## 3. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Sable Rust testleri | **67 Windows / 69 Unix** (değişmedi) |
| Test Me v10 | **86 kontrol**, PASS |
| ACVP vektörleri | 115 |
| SMT çerçeveleme kontrolleri | 7 |
| Fuzz | 180 sn/hedef × 7 hedef × 3 OS run `52090590125` geçti |
| SBOM | CycloneDX 1.5, kök `sable@1.9.0`, 130 bileşen / 131 düğüm |
| Tekrarlanabilir binary (kontrollü yerel ortam) | `f648236a453adad411a91edd9f702ca32034d3e7739425468b536e604ef6a6f3` — **1.605.632 B** |
| Hosted Windows GNU | iki derleme bayt-özdeş, `6d62866a…`, run `52094140380` |
| Son CI | run `52096025710` success (bloklayıcı reproducibility) |

Sürümün **bağımsız güvenlik denetimi, dış testi ve sertifikasyonu yoktur.** Testler,
ACVP vektörleri, SMT kontrolleri, fuzz koşuları ve bellek kontrolleri güvenlik kanıtı
değildir.

## 4. Varlıklar

- `sable-v1.9.0-windows-x86_64-gnu.zip` (birincil Windows GNU paketi)
- `sable-v1.9.0-linux-x86_64-gnu.zip`
- `sable-v1.9.0-macos-native.zip`
- `sable-v1.9.0-windows-x86_64-msvc.zip`
- `SHA256SUMS`, `RELEASE_MANIFEST.json` (Windows GNU manifesti), platform manifestleri
  ve `sbom.cdx.json`

Her ZIP binary, SBOM, sürüm manifesti, README, SECURITY, lisanslar ve bu sürüm
notlarını içerir. Linux/macOS derlemeleri CI artefaktlarıdır; Windows GNU paketi
kontrollü yerel ortamda üretilir ve yukarıdaki tekrarlanabilir hash'in kapsadığı binary'dir.

İmza durumu: v1.2 sürüm artefaktları SSH ile imzalanmıştı; v1.9 varlıkları imza paketi
**içermez**. Kod imzalama veya SLSA provenance yoktur.

## 5. Teslim edilmeyenler / sınırlar

- Bağımsız güvenlik denetimi veya dış test yok.
- OpenPGP/RFC 9980 desteği yok; age 1.4 için yalnızca yardımcı dönüştürme betiği var.
- v3 biçimi, üst veri gizliliği, anahtar bağlılığı, ileri gizlilik veya anti-replay yok.
- KMS/HSM/TPM, donanım anahtarı, akıllı kart, Windows Hello/passkey veya keychain
  entegrasyonu yok. GUI denetlenmemiş bir Tkinter prototipidir; paketlenmiş ürün
  arayüzü değildir.
- Paralel parça akışı yok. Sınırlı bellek koşuları var (32 MiB Windows Job Object,
  96 MiB Linux RLIMIT_AS); Windows soğuk önbellek ve 10 GiB soğuk önbellek koşulmadı;
  Linux soğuk önbellek isteği en iyi çabadır.
- Anahtar kurtarma, escrow, PKI, otomatik rotasyon veya iptal listesi yok.
- Resmi tam ACVP/FIPS doğrulaması, SLSA provenance, kod imzası veya bağımsız yeniden
  derleme yok.
- jfcrypt ölçülmedi: Windows derlemesi Unix fd API'lerinde başarısız. pqfe 1.7.1 yalnızca
  parola konteyneri olarak ölçüldü; alıcı/hibrit API'si değil.
- Her bildirime belirli bir sürede yanıt verileceği garantisi yok; bkz.
  [SUPPORT.md](../SUPPORT.tr.md).

## 6. Katkıda bulunanlar

Team Lead: Edipcm. Topluluk desteği ve geri bildirim: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. Açık kaynak kripto ve araç teşekkürleri [CREDITS.md](../CREDITS.md)
içindedir.

## 7. Bağlantılar

- [README](../README.tr.md)
- [Test özeti v1.9 (TR)](../docs/assets/test-summary-v1.9.tr.png) /
  [EN](../docs/assets/test-summary-v1.9.en.png)
- [Benchmark](../docs/BENCHMARK.md)
- [Anahtar yönetimi](../docs/KEY_MANAGEMENT.md)
- [GUI prototipi](../docs/GUI_PROTOTYPE.md)
- [Güvenlik politikası](../SECURITY.md)
- [Uyumluluk matrisi](../docs/COMPATIBILITY.md)
- [v3 karar kaydı](../docs/V3_DECISION.md)
- [Yol haritası kapanışı](../docs/ROADMAP_NEXT.md)
- [v1.8 sürüm notları](RELEASE_NOTES_v1.8.md)
