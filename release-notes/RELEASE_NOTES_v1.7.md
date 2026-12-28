# Sable v1.7 Format-Frozen, Unaudited (Aqualad — Bakım Sürümü) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v1.7.en.md)

**Tarih:** 27 Aralık 2026  
**Etiket:** `v1.7.0`  
**Cargo sürümü:** `1.7.0`  
**Durum:** **Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Aqualad** (Teen Titans) — **Bakım Sürümü**. Hayran seçimi ad; DC Comics
veya Warner Bros. Discovery ile ortaklık/onay ima etmez.

## 1. Özet

v1.7, v1.6 karar sürümünden sonraki ilk bakım sürümüdür. Tel v1/v2, kimlik v1/v2, CLI
davranışı ve JSON sözleşmesi değişmez. Biçimler dondurulmuş kalır; v3 ertelenmiştir.
Sürüm, v1.6 sonrası CI, araç, benchmark ve belge çalışmalarını yeni bir ikili olarak
paketler ve Windows GNU paketinin yanına Linux, macOS ve Windows MSVC derlemeleri ekler.

## 2. v1.6’dan beri değişenler

- **CI:** `osv-scan`, geliştirme bağımlılığı `dudect-bencher -> clap 2 -> atty/ansi_term`
  zinciri için gerekçeli ve süreli istisnalarla geçiyor. Windows reproducibility işi
  MSYS2 GNU dlltool yerine runner’ın LLVM `llvm-dlltool` aracını kullanıyor; ikisi de
  farklı hash üretti, iş non-blocking/tanılama olarak kaldı. GitHub Actions pinleri
  yenilendi (checkout v7.0.1, upload-artifact v7.0.2, osv-scanner
  v2.8.1), aylık Dependabot minor/patch güncellemeleri için yapılandırıldı ve CI aynı
  ref’te eski koşuları iptal ediyor.
- **Platform derlemeleri:** `platform-build.yml` Linux x86_64 GNU, macOS native ve
  Windows x86_64 MSVC paketlerini üretiyor; v1.7 bu platform varlıklarını Windows GNU
  paketiyle birlikte yayınlıyor.
- **Araçlar:** `scripts/trust_store.py` (kontrollü güven deposu doğrulama, dışa/içe
  aktarma), `scripts/interop_age.py` (özel geçici düz metin üzerinden yardımcı tek dosya
  Sable ↔ age 1.4 dönüşümü) ve `scripts/bench_age.py` (yeniden çalıştırılabilir Sable vs
  age karşılaştırması). Bunlar yardımcıdır; yeni biçim desteği değildir.
- **Doğrulama:** `scripts/check_docs.py` bağlantı, sürüm, Test Me sayısı, destek
  tablosu ve README hash iddiasını denetler; CI güven deposu self-test’ini ve Python
  sözdizimi/help kontrollerini de çalıştırır.
- **Belge ve topluluk:** anahtar yönetimi rehberi, v1.6/v1.7 varlıkları ve imza durumu
  için güncel sürüm süreci, destek politikası, issue şablonu iletişim bağlantıları,
  betik dizini; birçok eski sürüm/sayı/durum iddiası düzeltildi; v1.2 Buttercup adı geri
  getirildi.
- **Güvenlik süreci:** GitHub özel güvenlik açığı bildirimi etkinleştirildi ve
  SECURITY.md/.en.md içinden bağlantı verildi.
- **Benchmark:** age 1.4.0, fcrypt 0.3.8 ve pqcrypt 0.2.0 ile 64/128 MiB, 1 GiB ve tek
  koşu 10 GiB karşılaştırması; 1 ve 10 GiB’ta işletim sistemi bildirimli tepe çalışma
  kümesi.
- **Fuzz:** 180 sn/hedef × 7 hedef × 3 OS koşusu geçti; fuzz workspace `cargo-deny`
  politikası düzeltildi.

## 3. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Sable Rust testleri | **67 Windows / 69 Unix** (değişmedi) |
| Test Me v8 | **86 kontrol**, PASS |
| ACVP vektörleri | 115 |
| SMT çerçeveleme kontrolleri | 7 |
| Fuzz hedefleri | 7; 180 sn/hedef × 3 OS koşusu 27 Aralık 2026’da geçti |
| SBOM | CycloneDX 1.5, kök `sable@1.7.0`, 140 bileşen / 141 düğüm |
| Tekrarlanabilir binary (kontrollü yerel ortam) | `98aaab70eb5681ff3ae966e533c15caa0bceabb01c164cdd35be0ca48637d90e` — **1.550.336 B** |

Sürümün bağımsız güvenlik denetimi, dış testi veya sertifikasyonu **yoktur**. Testler,
ACVP vektörleri, SMT kontrolleri ve fuzz koşuları güvenlik kanıtı değildir. Kısa fuzz
koşusu sürekli bir kampanya değildir.

## 4. Varlıklar

- `sable-v1.7.0-windows-x86_64-gnu.zip` (birincil Windows GNU paketi)
- `sable-v1.7.0-linux-x86_64-gnu.zip`
- `sable-v1.7.0-macos-native.zip`
- `sable-v1.7.0-windows-x86_64-msvc.zip`
- `SHA256SUMS` (yayınlanan varlıkların checksum’ları), `RELEASE_MANIFEST.json`
  (Windows GNU manifesti), platform manifestleri ve `sbom.cdx.json`

Her ZIP; ikiliyi, SBOM’u, sürüm manifestini, README’yi, SECURITY’yi, lisansları ve bu
sürüm notlarını içerir. Linux/macOS derlemeleri CI artefaktıdır; Windows GNU paketi
kontrollü yerel ortamda üretilir ve yukarıdaki tekrarlanabilir hash’in kapsadığı
binary’dir.

İmza durumu: v1.2 sürüm artefaktları SSH ile imzalıydı; v1.7 varlıkları **imza paketi
içermez**. Kod imzası veya SLSA provenance yoktur.

## 5. Teslim edilmeyenler / sınırlar

- Bağımsız güvenlik denetimi veya dış test yok.
- OpenPGP/RFC 9980 desteği yok; age 1.4 için yalnızca yardımcı dönüşüm var.
- v3 biçimi, metadata gizliliği, key commitment, ileri gizlilik veya anti-replay yok.
- KMS/HSM/TPM, donanım anahtarı, akıllı kart, Windows Hello/passkey veya GUI yok.
- Paralel parça akışı, düşük bellek limiti testi veya soğuk önbellek benchmark’ı yok.
- Anahtar kurtarma, emanet, PKI, otomatik rotasyon veya iptal listesi yok.
- Resmi tam ACVP/FIPS doğrulaması, SLSA provenance, kod imzası veya bağımsız yeniden
  derleme yok.
- `pqfe` ve `jfcrypt` benchmark setinde yok; jfcrypt 1.0.0 bu ortamda Windows için
  derlenmedi.
- Her bildirime belirli bir sürede yanıt garantisi yok; bkz. [SUPPORT.tr.md](../SUPPORT.tr.md).

## 6. Katkılar

Takım Lideri: Edipcm. Topluluk desteği ve geri bildirim: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. Açık kaynak kripto ve araç teşekkürleri [CREDITS.md](../CREDITS.md)
içindedir.

## 7. Bağlantılar

- [README](../README.tr.md)
- [Test özeti v1.7 (TR)](../docs/assets/test-summary-v1.7.tr.png) /
  [EN](../docs/assets/test-summary-v1.7.en.png)
- [Benchmark](../docs/BENCHMARK.md)
- [Anahtar yönetimi](../docs/KEY_MANAGEMENT.md)
- [Güvenlik politikası](../SECURITY.md)
- [Uyumluluk matrisi](../docs/COMPATIBILITY.md)
- [v3 kararı](../docs/V3_DECISION.md)
- [Yol haritası kapanışı](../docs/ROADMAP_NEXT.md)
- [v1.6 sürüm notları](RELEASE_NOTES_v1.6.md)
