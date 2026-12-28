# Sable v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v2.6.0.en.md)

**Tarih:** 28 Aralık 2026  
**Etiket:** `v2.6.0`  
**Cargo sürümü:** `2.6.0` (paket `sable-cli`, binary `sable`)  
**Durum:** **Beta / Experimental — dışarıdan test edilmedi ve bağımsız denetlenmedi; üretimde kullanmayın.**

**Takma ad:** **Zatanna** (DC). v2.5.0'a göre yeni özellik: kimlik parolası için çevrimdışı
N-of-K eşikli kurtarma paylaşımları. Sable v1/v2 konteyner ve kimlik tel biçimleri ile
mevcut CLI JSON alan kümeleri değişmedi. Yeni bağımlılık eklenmedi. Bağımsız denetim veya
dış test yoktur.

## 1. Ne değişti

- **Eşikli kurtarma paylaşımları (`sable recovery-split` / `sable recovery-combine`):**
  `recovery-split`, verilen parolayı `.sdrk` dosyasını açarak doğrular, ardından parolayı
  GF(256) (AES polinomu) üzerinde Shamir gizli paylaşımıyla 2–32 paylaşım dosyasına
  böler; eşik 2 veya daha büyüktür. Herhangi eşik sayıda paylaşım parolayı yeniden
  oluşturur; daha azı parola hakkında bilgi vermez. Paylaşım dosyaları atomik olarak ve
  yalnız sahibinin erişebileceği izinlerle yazılır (Unix'te `0600`; Windows'ta
  ACL-sıkılaştırılmış geçici dosya) ve `share-<indeks>-of-<n>.sable-recovery` adını alır.
  `recovery-combine`, en az eşik sayıda paylaşımı okur, parolayı yeniden oluşturur, aynı
  `.sdrk` dosyasını açarak doğrular ve ancak bundan sonra kurtarılan parolayı özel bir
  çıktı dosyasına yazar. Var olan çıktılar `--force` ister; kimlik dosyası veya bir
  paylaşım dosyasıyla aynı çıktı yolu reddedilir.
- **Paylaşım biçimi ve doğrulama:** her paylaşım biçim sürümü, rastgele 16 baytlık set
  kimliği, açık alıcı kimliği, paylaşım indeksi, eşik, toplam paylaşım sayısı, parola
  bayt uzunluğu ve hex paylaşım verisi taşır. Bilinmeyen veya yinelenen alanlar, eksik
  alanlar, kanonik olmayan hex/ondalık kodlamalar, yanlış sürümler, aralık dışı
  parametreler, tutarsız uzunluklar, paylaşım indeksiyle uyuşmayan veri, bitiş
  işaretinden sonra veri ve 16 KiB üzeri dosyalar reddedilir. Farklı bölme koşularından
  veya kimliklerden gelen paylaşımlar, yinelenen paylaşımlar ve bozuk dosyalar çıktı
  üretilmeden önce reddedilir.
- **Güvenlik özellikleri ve sınırlar:** paylaşımlarda **parola hash'i, checksum veya
  doğrulayıcı yoktur**; bu nedenle eşiğin altındaki paylaşımlar çevrimdışı tahmine imkân
  vermez ve parola hakkında bilgi vermez. Buna karşılık herhangi eşik sayıda paylaşım
  parolayla eşdeğerdir. Kurcalanmış veya kötü niyetli bir paylaşım yanlış parola üretir
  ve yalnız yeniden oluşturulan parola `.sdrk` dosyasını açamadığında tespit edilir;
  doğrulanabilir paylaşım, hile tespiti, paylaşım yenileme/yeniden paylaştırma veya
  paylaşım iptali yoktur. `sable passwd` ile parolayı değiştirmek mevcut paylaşımları
  geçersiz kılar; `recovery-split` yeniden çalıştırılmalıdır. Bu **çevrimdışı bir
  kurtarma yardımcısıdır; kurtarma veya escrow servisi değildir**: `.sdrk` dosyası ve en
  az `k` paylaşım birlikte gerekir ve paylaşımlar `.sdrk` yedeği değildir. Paylaşımlar
  için donanım/TPM/HSM koruması yoktur. GF(256) aritmetiği ve Shamir paylaşımı v2.6.0'da
  eklenen depo içi koddur; bağımsız denetim veya yan kanal iddiası yoktur.
- **Doğrulama:** beş birim testi GF(256) çarpma/ters/dağılma, 2–32 eşikleriyle çoklu
  alt kümelerde bölme-birleştirme, Unicode ve 1024 baytlık parolalar, eşik altı reddi,
  karışık setler, yinelenen indeksler, kurcalama ve bozuk paylaşım dosyalarını kapsar.
  İki CLI testi gerçek `keygen` → `encrypt` → `recovery-split` → `recovery-combine` →
  `decrypt` akışını kurtarılan parolayla, kurcalanmış/karışık/yinelenen/yanlış kimlik
  paylaşımlarını, eksik paylaşımları, hatalı parametreleri, güvenli olmayan çıktı
  yollarını ve özel izinleri kapsar. İsteğe bağlı bağımsız Python uygulaması
  (`scripts/check_recovery.py`) GF(256) ve Lagrange interpolasyonunu yeniden uygular,
  paylaşım dosyalarını kendisi ayrıştırır ve **21 PASS, 0 failure** bildirir; CI bu
  betiği Linux sürüm binary'siyle çalıştırır.
- **Testler ve belgeler:** yeni testlerle takım **106 Windows / 108 Unix** all-targets
  testine ve bir doctest'e ulaştı. Yeni iki dilli kurtarma rehberi
  ([RECOVERY](../docs/RECOVERY.md)) ile anahtar yönetimi, README, güvenlik politikası,
  tehdit modeli, mimari, uyumluluk, kurulum, yol haritası, durum, sürüm süreci ve
  teşekkürler güncellendi. README demo GIF'i v2.6.0 için yenilendi. SBOM 255 bileşen /
  256 düğüm olarak kaldı. Sable v1/v2 tel biçimleri ve mevcut JSON alan kümeleri
  değişmedi.

## 2. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Rust testleri | **106 Windows / 108 Unix** (`cargo test --all-targets`) ve bir doctest, tümü geçti |
| Test Me v11 | 86 kontrol, PASS |
| SBOM | CycloneDX 1.5, kök `sable-cli@2.6.0`, 255 bileşen / 256 düğüm |
| Tekrarlanabilir binary (kontrollü yerel) | `52c616edd2f6ed4823994344e9227f90d99e5e40e0bcf7b7dca9d52ee144e295` — **8.869.376 B** |
| Kurtarma paylaşımı bağımsız çapraz kontrolü | Bağımsız Python GF(256) uygulaması ve sürüm binary'siyle **21/21** kontrol geçti (`failures=0`) |
| GnuPG 2.4.9 OpenPGP interop | `failures=0`, 81 PASS kontrol (v2.5.0 ile aynı kapsam; OpenPGP kodu değişmedi) |
| age 1.4.0 interop / C2SP-CCTV testkit | v2.5.0'dan değişmedi (age kodu değişmedi); tag CI'da yeniden koşuldu |
| TPM 2.0 donanım kontrolü (Windows, yerel) | v2.6.0 sürüm binary'siyle **12/12** kontrol geçti; barındırılan CI'da koşulmuyor |
| Sürüm provenance'ı ve CI | tag CI `52277137557` success; derlemeler `52281651035` (platform), `52281655109` (Linux ARM64), `52281659184` (Windows ARM64), `52298522350` (macOS native + Intel); sürüm dosyası attestation'ı `52301144295` (16/16 doğrulandı); crates.io yayını `52284253655`; Homebrew Linux `52301749481` geçti (macOS doğrulama yeniden denemesi `52301749472` beklemede); installer smoke `52301148935` (altı iş, 1. deneme); winget PR `#519774` |

Bağımsız güvenlik denetimi veya dış test yoktur. Yeni bir v2.6.0 fuzz kampanyası
koşulmadı; kurtarma yolları birim/CLI/Python çapraz kontrol testleriyle kapsanır, fuzz
hedefleriyle değil.

## 3. Varlıklar

Sürüm varlıkları yedi platform ZIP'ini hedefler (`linux-x86_64-gnu`,
`linux-aarch64-gnu`, `macos-native`, `macos-x86_64`, `windows-x86_64-msvc`,
`windows-x86_64-gnu`, `windows-aarch64-msvc`), ayrıca altı platform manifesti,
`RELEASE_MANIFEST.json`, `sbom.cdx.json` ve `SHA256SUMS` (16 dosya). CI'da derlenen altı
platform etiketi `refs/tags/v2.6.0` etiketine bağlı build-time provenance taşır;
Windows GNU paketi yerelde derlenir ve kontrollü yerel tekrarlanabilirlik kanıtı ile
sürüm dosyası attestation'ını taşır; birleşik sürüm dosyaları da sürüm dosyası
attestation'ı taşır. crates.io `sable-cli` 2.6.0 ve Homebrew tap bu sürüm için
güncellendi. winget 2.6.0 manifesti
**https://github.com/microsoft/winget-pkgs/pull/519774** olarak açıktır (01–07
kontrolleri ve CLA geçti; 08–10 yazım sırasında beklemede); 2.5.0, 2.4.0, 2.3.0 ve
2.1.1 PR'ları doğrulamayı tamamladı ve dış inceleme ile birleştirmeyi bekliyor. Bkz.
[STATUS](../docs/STATUS.md) ve [paketleme](../packaging/README.tr.md).

## 4. Sınırlar / teslim edilmeyenler

- **Performans hedefi (age 1.4'ün %80'i) güvenilir biçimde karşılanmıyor**, özellikle
  çözmede; bu sürümde yeni benchmark kampanyası veya optimizasyon yok.
- **KMS/HSM entegrasyonu, donanım destekli Sable anahtarları, ssh-agent, TPM
  kullanıcı-varlığı/biyometrik/PCR politikası, yönetilen anahtar escrow/kurtarma servisi
  ve v3** (üst veri gizliliği, ileri gizlilik, anti-replay, key commitment) uygulanmadı.
  TPM desteği yalnız donanım varlığıyla parolayı bekleyişte mühürlemekle sınırlıdır.
  Kurtarma paylaşımları çevrimdışı dosyalardır; servis değildir ve donanımla korunmaz.
- **Kurtarma paylaşımları yedek değildir ve kurtarma garantisi vermez.** `.sdrk` dosyası
  ve en az eşik sayıda paylaşım gerekir; daha az paylaşım, kaybolmuş/bozulmuş `.sdrk` ya
  da paylaşım seti olmadan unutulmuş parola kurtarılamaz. Paylaşım yenileme, iptal,
  doğrulanabilir gizli paylaşım, hile tespiti veya bozuk paylaşımı belirleme yoktur.
  Herhangi eşik sayıda paylaşım parolayla eşdeğerdir. Parolayı değiştirmek mevcut
  paylaşımları geçersiz kılar. Depo içi GF(256) uygulaması denetlenmedi; yan kanal
  iddiası yoktur.
- **Kod imzalama veya macOS notarization yoktur.** Build-time provenance CI'da derlenen
  altı platform etiketini kapsar; yerel Windows GNU paketi ve birleşik sürüm dosyaları
  sürüm dosyası attestation'ı taşır. SLSA seviye iddiası, reproducible-build kanıtı,
  Authenticode veya Developer ID sertifikası yoktur.
- **OpenPGP köprüsü:** güven ağı, anahtar sunucusu/WKD keşfi, iptal/son kullanma
  politikası, çoklu imzalayan, clearsigned düz metin çıkarımı, akıllı kart/gpg-agent,
  Argon2 S2K, OpenPGP AEAD/SEIPD v2, karışık simetrik+alıcı mesajları veya RFC 9980
  kuantum sonrası destek yoktur. OpenPGP imzaları ve şifrelemesi klasik kriptografi
  kullanır ve Sable hibrit imzası değildir. Yalnız GnuPG 2.4.9 birlikte çalışabilirliği
  test edildi.
- **age köprüsü:** `age1pq1`/PQ, `ssh-rsa`, plugin'ler veya etiketli donanım alıcıları
  yoktur; age dosyaları Sable imzası taşımaz; scrypt ve `ssh-ed25519` klasiktir.
- **TPM yolu:** `hardwareseal` 0.1.1 üçüncü taraftır ve denetlenmemiştir; aynı TPM ve
  etiketi kullanabilen her süreç parolayı açabilir; temizlenmiş/değiştirilmiş TPM veya
  taşınmış dosya açılamaz; mühürlü dosya yedek değildir.
- SSH `-R` classical-only kalır (X25519, ML-KEM yok). Üretim GUI'si yok. Kurtarma yolları
  için yeni fuzz kampanyası yok.
- Bağımsız denetim veya dış test yok; **Beta / Experimental**.

## 5. Teşekkürler ve bağlantılar

Team Lead: Edipcm. Topluluk desteği ve geri bildirim: Xander1, GLoi, OneOneCat, SinaiT,
Valar1, NeoCode, Andar, IstariDAT, DevKiller, C0deGhost, SyntaxError, NuLLPo1nt,
ByteWizard, DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid,
B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon,
Vo1dWalker. Bkz. [CREDITS](../CREDITS.md).

- [README](../README.tr.md) · [Kurtarma paylaşımları](../docs/RECOVERY.md) · [Anahtar yönetimi](../docs/KEY_MANAGEMENT.md) · [Durum](../docs/STATUS.md)
- [Provenance](../docs/PROVENANCE.md) · [Sürüm süreci](../docs/RELEASE_PROCESS.md) · [Benchmark](../docs/BENCHMARK.md)
- [v2.5.0 sürüm notları](RELEASE_NOTES_v2.5.0.md) · [Tüm sürüm notları](README.md)
