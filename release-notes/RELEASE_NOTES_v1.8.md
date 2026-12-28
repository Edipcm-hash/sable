# Sable v1.8 Format-Frozen, Unaudited (Kid Flash — Bağımlılık Geçişi) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v1.8.en.md)

**Tarih:** 27 Aralık 2026  
**Etiket:** `v1.8.0`  
**Cargo sürümü:** `1.8.0`  
**Durum:** **Format-Frozen, Unaudited — dışarıdan test edilmedi, bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Kid Flash** (Teen Titans) — **Bağımlılık Geçişi**. Hayranlar tarafından
seçilmiş ad; DC Comics veya Warner Bros. Discovery ile bir bağlantı ya da onay ima edilmez.

## 1. Özet

v1.8, v1.7 sonrası bağımlılık geçişi sürümüdür. Kripto ve RNG yığınını güncel major
sürümlere taşır ve Sable kodunu bunların API'lerine uyarlar. Tel v1/v2, kimlik v1/v2,
CLI davranışı ve JSON sözleşmesi değişmez; biçimler dondurulmuş kalır, v3 ertelenmiştir.
Deterministik bilinen-yanıt vektörleri değişmemiştir.

## 2. v1.7'den bu yana değişenler

- **Kripto/RNG bağımlılıkları:** `rand 0.8 → 0.10.5`, `aes 0.8 → 0.9.4`,
  `aes-gcm 0.10 → 0.11.1`, `argon2 0.5 → 0.6.0`, `ghash 0.5 → 0.6.0`,
  `polyval 0.6 → 0.7.3`. Algoritma, parametre, anahtar türetme, nonce, çerçeveleme veya
  imza değişikliği yoktur.
- **Kod geçişi:** `RngCore` → `Rng` / `TryRng` + `TryCryptoRng`; OS entropisi
  `UnwrapErr` üzerinden `SysRng` kullanır; AES-GCM `AeadInOut` + `InOutBuf` kullanır;
  `Nonce`/`Tag` dönüşümleri `From`/`TryFrom` olur. Deterministik test RNG'si ve
  `examples/timing_probe.rs` da güncellendi.
- **Bağımlılık ağacı:** SBOM **140 bileşen / 141 düğüm**'den **130 bileşen / 131
  düğüm**'e küçülür; eski digest, `cpufeatures`, `getrandom` ve `rand_core` çift sürüm
  muafiyetleri `deny.toml` ve `fuzz/deny.toml`'dan çıkarıldı.
- **Doğrulama:** 66 Rust testi, doküman testi ve deterministik KAT'ler geçer; clippy
  `-D warnings` geçer; `cargo deny check` atlama uyarısı olmadan geçer.
- **Benchmark (v1.8, aynı makine):** 64/128/1024 MiB (3 koşu, medyan): Sable şifreleme
  908,1 / 978,0 / 991,3 MiB/s, çözme 752,3 / 867,1 / 1017,0 MiB/s. Bu, age 1.4.0
  şifreleme hızının %77,7 / %77,4 / %74,9'u ve çözme hızının %62,9 / %66,0 / %74,5'idir.
  Tek koşuluk 10 GiB önbellekli/seyrek kontrol 1.390,4 MiB/s şifreleme ve 1.556,3 MiB/s
  çözme ölçtü (age: 1.415,2 / 1.341,2). Bkz. [BENCHMARK](../docs/BENCHMARK.md); tek
  makine rakamlarıdır, garanti değildir ve 1 GiB için age'in %80'i hedefi karşılanmadı.
- **Değişmeyenler:** test sayısı (67 Windows / 69 Unix, 86 Test Me kontrolü), ACVP 115,
  SMT 7, fuzz hedefi 7, CLI/JSON sözleşmesi, biçim sürümü. Fuzz kampanyası bu
  bağımlılık güncellemesi için yeniden koşulmadı; v1.7'deki 180 sn/hedef × 7 hedef ×
  3 OS koşusu bundan öncedir.

## 3. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Sable Rust testleri | **67 Windows / 69 Unix** (değişmedi) |
| Test Me v9 | **86 kontrol**, PASS |
| ACVP vektörleri | 115 |
| SMT çerçeveleme kontrolleri | 7 |
| Fuzz hedefleri | 7; v1.8 için yeni kampanya yok |
| SBOM | CycloneDX 1.5, kök `sable@1.8.0`, 130 bileşen / 131 düğüm |
| Tekrarlanabilir binary (kontrollü yerel ortam) | `d6fe3df82961e35c77a09f84eb1e50487c9111041391948f3dae3027b26268ef` — **1.605.632 B** |

Sürümün **bağımsız güvenlik denetimi, dış testi ve sertifikasyonu yoktur.** Testler,
ACVP vektörleri, SMT kontrolleri ve fuzz koşuları güvenlik kanıtı değildir.

## 4. Varlıklar

- `sable-v1.8.0-windows-x86_64-gnu.zip` (birincil Windows GNU paketi)
- `sable-v1.8.0-linux-x86_64-gnu.zip`
- `sable-v1.8.0-macos-native.zip`
- `sable-v1.8.0-windows-x86_64-msvc.zip`
- `SHA256SUMS` (yayınlanan varlıkların checksum'ları), `RELEASE_MANIFEST.json`
  (Windows GNU manifesti), platform manifest dosyaları ve `sbom.cdx.json`

Her ZIP binary, SBOM, sürüm manifesti, README, SECURITY, lisanslar ve bu sürüm
notlarını içerir. Linux/macOS derlemeleri CI artefaktlarıdır; Windows GNU paketi
kontrollü yerel ortamda üretilir ve yukarıdaki tekrarlanabilir hash'in kapsadığı binary'dir.

İmza durumu: v1.2 sürüm artefaktları SSH ile imzalanmıştı; v1.8 varlıkları imza paketi
**içermez**. Kod imzalama veya SLSA provenance yoktur.

## 5. Teslim edilmeyenler / sınırlar

- Bağımsız güvenlik denetimi veya dış test yok.
- OpenPGP/RFC 9980 desteği yok; age 1.4 için yalnızca yardımcı dönüştürme betiği var.
- v3 biçimi, üst veri gizliliği, anahtar bağlılığı, ileri gizlilik veya anti-replay yok.
- KMS/HSM/TPM, donanım anahtarı, akıllı kart, Windows Hello/passkey veya GUI yok.
- Paralel parça akışı, düşük bellek sınırı testi veya soğuk önbellek benchmark'ı yok.
- Anahtar kurtarma, escrow, PKI, otomatik rotasyon veya iptal listesi yok.
- Resmi tam ACVP/FIPS doğrulaması, SLSA provenance, kod imzası veya bağımsız yeniden
  derleme yok.
- `pqfe` ve `jfcrypt` benchmark kümesinde yok; jfcrypt 1.0.0 bu ortamda Windows için
  derlenmedi.
- Windows hosted-runner reproducibility hâlâ farklı ve işi non-blocking; yalnızca
  kontrollü yerel derleme bayt-özdeş.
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
- [Test özeti v1.8 (TR)](../docs/assets/test-summary-v1.8.tr.png) /
  [EN](../docs/assets/test-summary-v1.8.en.png)
- [Benchmark](../docs/BENCHMARK.md)
- [Anahtar yönetimi](../docs/KEY_MANAGEMENT.md)
- [Güvenlik politikası](../SECURITY.md)
- [Uyumluluk matrisi](../docs/COMPATIBILITY.md)
- [v3 karar kaydı](../docs/V3_DECISION.md)
- [Yol haritası kapanışı](../docs/ROADMAP_NEXT.md)
- [v1.7 sürüm notları](RELEASE_NOTES_v1.7.md)
