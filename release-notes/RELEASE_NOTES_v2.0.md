# Sable v2.0 Beta / Experimental (Terra — Dağıtım ve ASCII Armor Sürümü) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v2.0.en.md)

**Tarih:** 27 Aralık 2026  
**Etiket:** `v2.0.0`  
**Cargo sürümü:** `2.0.0` (paket `sable-cli`, binary `sable`)  
**Durum:** **Beta / Experimental — dışarıdan test edilmedi, bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Terra** (Teen Titans) — **Dağıtım ve ASCII Armor Sürümü**. Hayranlar
tarafından seçilmiş ad; DC Comics veya Warner Bros. Discovery ile bir bağlantı ya da onay
ima edilmez.

## 1. Özet

v2.0 Sable'ı açıyor: kullanıcı odaklı README, ASCII armor, tek satırlık sürüm kurucuları
ve crates.io için hazırlanmış paket. Ayrıca **Format-Frozen, Unaudited** etiketini
**Beta / Experimental** lehine kaldırıyor; böylece konteyner denetim öncesi dış geri
bildirimle gelişebilir. v1.9'un ürettiği v1/v2 konteynerleri burada okunmaya devam eder;
bu sürümde tel veya JSON alan değişikliği yoktur. Binary `Beta / Experimental` der.

## 2. v1.9'dan bu yana değişenler

- **Etiket politikası.** Güncel belgeler ve binary artık Format-Frozen, Unaudited yerine
  **Beta / Experimental** der. v1.0–v1.9 sürüm notları tarihsel etiketini korur.
  Biçimler v2.x'te değişebilir; v1/v2 konteynerleri burada okunur.
- **Kullanıcı odaklı README.** Üst kısım artık "Sable nedir, hangi sorunu çözer, otuz
  saniyede nasıl kurulur/kullanılır?" sorularını yanıtlar ve 15 saniyelik terminal
  demosu gösterir. Test/ACVP/sürüm geçmişi [STATUS](../docs/STATUS.md),
  [TEST_ME](../docs/TEST_ME.md) ve [BENCHMARK](../docs/BENCHMARK.md) altına taşındı.
- **ASCII armor.** `sable encrypt --armor` PEM benzeri
  `-----BEGIN SABLE MESSAGE-----` / `-----END SABLE MESSAGE-----` bloğu yazar (base64,
  64 sütun). `decrypt`, `verify` ve `inspect` armor'u otomatik algılar. Bu bir zarf
  katmanıdır, yeni şifre değil; armorlanan yük aynı doğrulanmış konteynerdir.
- **Dağıtım.**
  - `install.sh` ve `install.ps1` eklendi (en son GitHub sürümünü bulur, `SHA256SUMS`
    doğrular, `sable`'ı kurar).
  - `publish = false` kaldırıldı; paket **`sable-cli`** olarak adlandırıldı çünkü
    crates.io'daki `sable` adı ilgisiz bir oyun motoruna aittir. `[[bin]] name =
    "sable"` değişmedi. crates.io yayını hazırdır ancak **tamamlanmadı**: bu ortamda
    registry token'ı yok. `cargo install --git ... --bin sable` bugün çalışır;
    `cargo install sable-cli` / `cargo binstall sable-cli` bakımcı yayınladıktan sonra
    kullanılabilir.
  - Homebrew ve winget manifestleri `packaging/` altında şablon olarak hazırdır; bir
    tap veya `microsoft/winget-pkgs` gönderimi yapılmadı.
- **Odak.** Sable Lab (SL-128) bu depoda değildir ve Sable'a bağlı değildir. README ve
  test özeti artık Lab testlerini göstermez; yalnız X25519, ML-KEM-768, AES-256-GCM,
  Argon2id, Ed25519 ve ML-DSA-65 standart primitifleri kullanılır.
- **Farklılaşma ve topluluk.** [WHY_SABLE](../docs/WHY_SABLE.md),
  [STORY](../docs/STORY.md), [INSTALL](../docs/INSTALL.md),
  [SSH_KEYS](../docs/SSH_KEYS.md), demo GIF/cast ve README'de görünür katkıda bulunan
  teşekkür listesi eklendi.
- **SSH anahtarları — teslim edilmedi.** `-R ~/.ssh/id_ed25519.pub` bilinçli olarak
  uygulanmadı: SSH Ed25519 açık anahtarı X25519'a dönüştürülebilir (yalnız klasik),
  ancak ML-KEM gizli yarısı yoktur. Dürüst seçenekler belgelendi; böyle bir yolu
  kuantum sonrası diye adlandırmıyoruz.

## 3. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Rust testleri | **69 Windows / 71 Unix** (2 armor birim testi eklenir) |
| Test Me v11 | **86 kontrol**, PASS |
| ACVP vektörleri | 115 |
| SMT çerçeveleme kontrolleri | 7 |
| Fuzz | 180 sn/hedef × 7 hedef × 3 OS run `52090590125` geçti (v1.8 bağımlılıkları) |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.0.0`, 131 bileşen / 132 düğüm |
| Tekrarlanabilir binary (kontrollü yerel) | `55af2ed309585aa5c864cfed02d0a9911115224dd43726c46ae8e1e786127e27` — **1.636.352 B** |

Sürümün **bağımsız güvenlik denetimi, dış testi ve sertifikasyonu yoktur.** Testler,
KAT'ler, armor birim testleri, ACVP vektörleri, SMT kontrolleri ve fuzz koşuları
mühendislik kontrolleridir; güvenlik kanıtı değildir.

## 4. Varlıklar

- `sable-v2.0.0-windows-x86_64-gnu.zip` (birincil Windows GNU paketi)
- `sable-v2.0.0-linux-x86_64-gnu.zip`
- `sable-v2.0.0-macos-native.zip` (Apple Silicon)
- `sable-v2.0.0-windows-x86_64-msvc.zip`
- `SHA256SUMS`, `RELEASE_MANIFEST.json`, platform manifestleri ve `sbom.cdx.json`

Her ZIP binary, SBOM, sürüm manifesti, README, SECURITY, lisanslar ve bu sürüm
notlarını içerir. Linux/macOS derlemeleri CI artefaktlarıdır; Windows GNU paketi
kontrollü yerel ortamda üretilir ve yukarıdaki tekrarlanabilir hash'in kapsadığı binary'dir.

İmza durumu: v1.2 sürüm artefaktları SSH ile imzalanmıştı; v2.0 varlıkları imza paketi
**içermez**. Kod imzalama veya SLSA provenance yoktur.

## 5. Teslim edilmeyenler / sınırlar

- Bağımsız güvenlik denetimi veya dış test yok.
- crates.io yayını henüz yok (`sable-cli` ile ad çakışması çözüldü; bakımcı token'ı
  gerekir). Homebrew tap veya winget PR'ı yok.
- SSH alıcı desteği (`-R`) yok; bkz. [SSH_KEYS](../docs/SSH_KEYS.md).
- OpenPGP/RFC 9980 desteği yok; age 1.4 için yalnızca yardımcı dönüştürme betiği var.
- v3 biçimi, üst veri gizliliği, anahtar bağlılığı, ileri gizlilik veya anti-replay yok.
- KMS/HSM/TPM, donanım anahtarı, akıllı kart, Windows Hello/passkey veya keychain
  entegrasyonu yok. GUI denetlenmemiş Tkinter prototipi olarak kalır.
- Paralel parça akışı yok; Windows soğuk önbellek ve 10 GiB soğuk önbellek koşulmadı.
- Resmi tam ACVP/FIPS doğrulaması, SLSA provenance, kod imzası veya bağımsız yeniden
  derleme yok. jfcrypt ölçülmedi; pqfe yalnızca parola konteyneri olarak ölçüldü.

## 6. Katkıda bulunanlar

Team Lead: Edipcm. Topluluk desteği ve geri bildirim: Xander1, GLoi, OneOneCat, SinaiT, Valar1,
NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard,
DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. Teşekkürler [CREDITS.md](../CREDITS.md) içindedir.

## 7. Bağlantılar

- [README](../README.tr.md)
- [Neden Sable?](../docs/WHY_SABLE.md) · [Hikâye](../docs/STORY.md) · [Kurulum](../docs/INSTALL.md)
- [Test özeti v2.0 (TR)](../docs/assets/test-summary-v2.0.tr.png) /
  [EN](../docs/assets/test-summary-v2.0.en.png)
- [Benchmark](../docs/BENCHMARK.md) · [Durum](../docs/STATUS.md)
- [Güvenlik politikası](../SECURITY.md) · [Uyumluluk](../docs/COMPATIBILITY.md)
- [SSH anahtarları](../docs/SSH_KEYS.md) · [v3 karar kaydı](../docs/V3_DECISION.md)
- [v1.9 sürüm notları](RELEASE_NOTES_v1.9.md)
