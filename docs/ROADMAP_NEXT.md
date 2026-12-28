# Sable yol haritası kapanışı — v1.3–v2.6.0

> **Türkçe** | [English](ROADMAP_NEXT.en.md)

Bu belge, v1.2 sonrasında planlanan çalışmanın kapanış kaydıdır.
Plan 27 Aralık 2026'da v1.6 ile tamamlandı; v1.7 ilk bakım, v1.8 bağımlılık geçişi, v1.9 doğrulama/prototip, v2.0 ise Beta / Experimental dağıtım ve ASCII armor sürümüdür.
Bağımsız güvenlik denetimi, dış test ve sertifikasyon bu planın kapsamında değildi;
sürümlerin etiketi ve güvenlik uyarıları değişmedi.

> **v2.3.0 (Blue Beetle) güncellemesi:** yerel age v1 köprüleri (X25519, scrypt,
> ssh-ed25519, ASCII armor), klasik OpenPGP şifreleme/çözme/doğrulama köprüsü,
> `sable passwd` ve isteğe bağlı TPM 2.0 mühürlü parola artık v2.3.0'da yayınlandı.
> RFC 9980 kuantum sonrası OpenPGP ve güven ağı/politika motoru, KMS/HSM/ssh-agent,
> donanım destekli anahtar işlemleri ve v3 hâlâ uygulanmadı. Bkz.
> [AGE_INTEROP](AGE_INTEROP.md), [OPENPGP_INTEROP](OPENPGP_INTEROP.md) ve
> [TPM](TPM.md).

> **v2.4.0 (Jericho — OpenPGP İmzalama ve Provenance Sürümü) güncellemesi:** OpenPGP
> imzalama (ayrık, clearsigned, yalnız imzalı) ve imzalı+şifreli mesajlar artık v2.4.0'da
> yayınlanıyor; CI'da derlenen platform paketleri build-time SLSA provenance taşıyor.
> RFC 9980 kuantum sonrası OpenPGP ve güven ağı/politika motoru, KMS/HSM/ssh-agent,
> donanım destekli anahtar işlemleri ve v3 hâlâ uygulanmadı. Bkz.
> [OPENPGP_INTEROP](OPENPGP_INTEROP.md) ve [PROVENANCE](PROVENANCE.md).

> **v2.5.0 (Killer Frost — OpenPGP Simetrik Mesaj Sürümü) güncellemesi:** İsteğe bağlı
> OpenPGP imzalı parola tabanlı (simetrik) mesajlar artık v2.5.0'da yayınlanıyor ve
> GnuPG 2.4.9 ile iki yönde birlikte çalışır. RFC 9980 kuantum sonrası OpenPGP ve güven
> ağı/politika motoru, KMS/HSM/ssh-agent, donanım destekli anahtar işlemleri ve v3 hâlâ
> uygulanmadı. Bkz. [OPENPGP_INTEROP](OPENPGP_INTEROP.md).

> **v2.6.0 (Zatanna — Eşikli Kurtarma Sürümü) güncellemesi:** kimlik parolası için
> çevrimdışı N-of-K eşikli kurtarma paylaşımları artık v2.6.0'da yayınlanıyor
> (`recovery-split` / `recovery-combine`, GF(256) üzerinde Shamir). Bunlar çevrimdışı bir
> yardımcıdır; kurtarma servisi veya escrow değildir ve yine de `.sdrk` dosyasını
> gerektirir. KMS/HSM/ssh-agent, donanım destekli anahtar işlemleri ve v3 hâlâ
> uygulanmadı. Bkz. [RECOVERY](RECOVERY.md).

## Ne yayınlandı?

| Sürüm | Ad | Yapılanlar |
|---|---|---|
| v1.3 | Raven | `sable doctor`, `sable quickstart`, Test Me v4 (70 kontrol), delivery testleri |
| v1.4 | Starfire | Yerel güven deposu (`sable trust`), `--trusted` verify/decrypt, Test Me v5 (86), trust testleri |
| v1.5 | Cyborg | [INTEROP](INTEROP.md) karar notu, [BENCHMARK](BENCHMARK.md) temeli, Test Me v6 |
| v1.6 | Beast Boy — Karar Sürümü | [v3 karar kaydı](V3_DECISION.md), v1.6 görselleri, CREDITS, bakım modu |
| v1.7 | Aqualad — Bakım Sürümü | post-v1.6 CI/araç/benchmark/belgeler, platform paketleri, Test Me v8 |
| v1.8 | Kid Flash — Bağımlılık Geçişi | rand 0.10 / aes 0.9 / aes-gcm 0.11 / argon2 0.6 geçişi, SBOM 130/131, Test Me v9 |
| v1.9 | Speedy — Doğrulama ve Prototip Sürümü | sınırlı bellek/soğuk önbellek, pqfe benchmark, GUI prototipi, fuzz yeniden koşusu, bloklayıcı Windows reproducibility, Test Me v10 |
| v2.0 | Terra — Dağıtım ve ASCII Armor Sürümü | Beta etiketi, kullanıcı odaklı README, `--armor`, kurucular, crate paketleme hazırlığı, hikâye/demo/teşekkürler, Test Me v11 |
| v2.1 | Bumblebee — SSH Klasik Alıcı Sürümü | `-R`/`--ssh-key` SSH Ed25519 alıcıları, classical-only suite 2 (ML-KEM yok), açık güvenlik etiketi |
| v2.1.1 | Bumblebee — Windows ARM64 ve bağımlılık tazeleme | `field-offset 0.3.8`, Windows ARM64, `install.ps1` mimarisi, binstall metadata, macOS Homebrew kurulumu |
| v2.2.0 | Nightwing — Paralel Akış ve age Köprüsü Sürümü | paralel parça akışı, `rekey`, yerel age v1 klasik X25519 köprüsü, SLSA sürüm attestation'ı |
| v2.3.0 | Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü | `passwd`, age scrypt/ssh-ed25519/armor, OpenPGP şifrele/çöz/doğrula, TPM mühürlü parola, escrow/kurtarma runbook'u |
| v2.4.0 | Jericho — OpenPGP İmzalama ve Provenance Sürümü | OpenPGP imzalama ve imzalı+şifreli mesajlar, CI-derlenen paketler için build-time SLSA provenance |
| v2.5.0 | Killer Frost — OpenPGP Simetrik Mesaj Sürümü | Parola tabanlı (simetrik) OpenPGP mesajları, isteğe bağlı imzalar, GnuPG 2.4.9 birlikte çalışabilirliği |
| v2.6.0 | Zatanna — Eşikli Kurtarma Sürümü | Kimlik parolası için çevrimdışı N-of-K eşikli kurtarma paylaşımları, bağımsız Python çapraz kontrolü |

Ayrıntılar sürüm notlarında: [v1.3](../release-notes/RELEASE_NOTES_v1.3.md),
[v1.4](../release-notes/RELEASE_NOTES_v1.4.md),
[v1.5](../release-notes/RELEASE_NOTES_v1.5.md),
[v1.6](../release-notes/RELEASE_NOTES_v1.6.md),
[v1.7](../release-notes/RELEASE_NOTES_v1.7.md),
[v1.8](../release-notes/RELEASE_NOTES_v1.8.md),
[v1.9](../release-notes/RELEASE_NOTES_v1.9.md),
[v2.0](../release-notes/RELEASE_NOTES_v2.0.md),
[v2.1](../release-notes/RELEASE_NOTES_v2.1.md),
[v2.2.0](../release-notes/RELEASE_NOTES_v2.2.0.md),
[v2.3.0](../release-notes/RELEASE_NOTES_v2.3.0.md),
[v2.4.0](../release-notes/RELEASE_NOTES_v2.4.0.md),
[v2.5.0](../release-notes/RELEASE_NOTES_v2.5.0.md),
[v2.6.0](../release-notes/RELEASE_NOTES_v2.6.0.md).

## Yol haritasından çıkanlar

- Bağımsız test dışındaki işler için öncelik sırası: önce kullanım kolaylığı (`doctor`,
  `quickstart`), sonra imzalayan güveni (`trust`, `--trusted`), en son araştırma ve
  karar belgeleri.
- v1.3 ve v1.4 gerçek kullanım akışına dokundu. v1.5'te yeni CLI özelliği eklenmedi;
  birlikte çalışabilirlik seçenekleri ve performans ölçümü yazıldı. v1.6'da yeni biçim
  açılmadı.
- Mimari hedef "imzalı ve alıcıya özel dosya teslimi" olarak kaldı. Böylece age 1.4
  veya OpenPGP/RFC 9980 ile dosya uyumluluğu yarışına girilmedi.

## Yapılmayanlar

Bunlar yol haritasında vardı; v2.6.0 itibarıyla açık kalanlar (bazı erken maddeler
kısmen veya tamamen tamamlandı):

- age 1.4 veya RFC 9980/OpenPGP ile doğrudan dosya köprüsü. Yerel age v1 köprüsü
  (X25519, scrypt, ssh-ed25519, ASCII armor) ve klasik OpenPGP şifreleme/çözme/doğrulama
  köprüsü v2.3.0'da yayınlandı; ayrık/clearsigned/yalnız imzalı ve imzalı+şifreli
  OpenPGP imzalama v2.4.0'da, parola tabanlı (simetrik) mesajlar v2.5.0'da yayınlandı.
  RFC 9980 kuantum sonrası OpenPGP ve güven ağı/politika motoru hâlâ yok. Yardımcı age
  1.4 dönüştürücüsü
  ([scripts/interop_age.py](../scripts/interop_age.py)) de var. Bkz. [INTEROP](INTEROP.md).
- KMS/HSM, ssh-agent ve donanım anahtarı. İsteğe bağlı TPM 2.0 mühürlü parola var
  (yalnız donanım varlığı); TPM donanım destekli Sable anahtarı değildir. Parola için
  çevrimdışı N-of-K eşikli kurtarma paylaşımları var (v2.6.0) ama bunlar kurtarma
  servisi veya donanım koruması değildir. Artık bir Tkinter GUI prototipi var
  (`scripts/sable_gui.py`); denetlenmedi ve paketlenmiyor.
- Tam karşılaştırmalı benchmark seti: age 1.4, fcrypt 0.3.8 ve pqcrypt 0.2.0
  (64/128/1024 MiB) ölçüldü; Sable age'in ~%39–41 hızında ve %80 hedefi
  karşılanmadı. Dördü de 10 GiB'ta bir kez çalıştırıldı; jfcrypt (Windows derlemesi
  Unix fd API'lerinde başarısız) ölçülmedi; pqfe 1.7.1 sonradan parola konteyneri
  olarak ölçüldü. Ayrıntı: [BENCHMARK](BENCHMARK.md).
- Paralel parça akışı v2.2.0'da yayınlandı; 10 GiB tek-koşu ölçeği ve 1/10 GiB işletim sistemi
  bildirimli tepe çalışma kümesi var. Sınırlı bellek koşuları (32 MiB Windows Job
  Object, 96 MiB Linux RLIMIT_AS) ve en iyi çaba Linux soğuk önbellek koşusu artık
  var; Windows soğuk önbellek koşulmadı.
- v3 biçimi. Gerekçe ve yeniden açılma koşulları: [V3_DECISION](V3_DECISION.md).

## Sonraki adım

v1.6 sonrası proje bakım modunda; v1.7 ilk bakım, v1.8 ise bağımlılık geçişi sürümüdür. Öncelik; bağımlılık ve güvenlik düzeltmeleri, hata
raporları, belge düzeltmeleri ve mevcut kullanıcı geri bildirimleri. Yeni özellik
talebi gelirse ayrı bir karar kaydı açılır; v1/v2 biçimleri düzenli bakım dışında
değiştirilmez.

Bağımsız test/denetim gerektiren iddialar bu planın dışında. Bir gün yapılırsa ayrı
bir iş kalemi olarak ele alınır; o zamana kadar "denetlenmiş" veya "üretime hazır"
denmez.

## 27 Aralık 2026 tamamlayıcı işler

- CI: `osv-scan` yalnızca geliştirme bağımlılığı zinciri için gerekçeli istisnalarla
  geçiyor. Windows reproducibility kök nedeni izole edildi: varsayılan MSVC-host
  toolchain, windows-gnu hedefinde PE TimeDateStamp ve RSDS PDB GUID üretti (24 farklı
  bayt). GNU-host Rust 1.100.0 sabitlemek iki hosted derlemeyi bayt-özdeş yaptı
  (`6d62866a…`, run `52094140380`); iş artık bloklayıcı. Hosted ve yerel hash'lerin
  eşitliği iddia edilmez.
- `Platform builds` Linux x86_64 GNU, macOS native ve Windows MSVC paketlerini
  üretiyor; v1.8 bu paketleri sürüm varlığı olarak yayınlıyor.
- 180 s/hedef × 7 hedef × 3 OS fuzz koşuları başarılı: v1.7 `52032046784`;
  v1.8 bağımlılık geçişi sonrası `52090590125` (Ubuntu, Windows, macOS).
- age 1.4, fcrypt 0.3.8 ve pqcrypt 0.2.0 ile uçtan uca karşılaştırma yapıldı;
  v1.6 koşusu age'in ~%39–47 hızındaydı. v1.8 bağımlılık geçişi Sable'ı 64/128/1024 MiB
  için age şifrelemenin %77,7/%77,4/%74,9'u, çözmenin %62,9/%66,0/%74,5'i olarak
  yeniden ölçtü; 1 GiB %80 hedefi karşılanmadı. 10 GiB tek koşu önbellekli/seyrek:
  [BENCHMARK](BENCHMARK.md).
- `CONTRIBUTING`, issue/PR şablonları eklendi.
- Anahtar yönetimi ve operasyon rehberi eklendi: [KEY_MANAGEMENT](KEY_MANAGEMENT.md).
- Sürüm süreci belgesi v1.8'ye getirildi: dört platform paketi, birleşik checksum'lar,
  imza paketi yok: [RELEASE_PROCESS](RELEASE_PROCESS.md).
- v1.8 ve v1.9 sürüm notları/görselleri yayınlandı; Test Me v9/v10; Cargo 1.8.0/v1.9.0.
- v1.9 `bench_memory.py`, `bench_pqfe.py`, `sable_gui.py` ve `memory-check.yml` ekler;
  Windows reproducibility kök nedeni (MSVC-host PE zaman damgası/PDB GUID) izole edildi
  ve GNU-host Rust 1.100.0 ile düzeltildi; iş artık bloklayıcı.
- `scripts/check_docs.py` bağlantı, sürüm, Test Me sayısı ve destek tablosu tutarlılığını
  denetliyor; CI'da ve yerelde çalışıyor. `scripts/trust_store.py` güven deposu için
  kontrollü doğrulama/dışa aktarma/içe aktarma sağlıyor; CI self-test'i var.
- Dependabot aylık Cargo ve GitHub Actions güncellemeleri için yapılandırıldı.
  Actions güncellemesi birleştirildi (checkout v7.0.1, upload-artifact v7.0.2,
  osv-scanner v2.8.1); major Cargo güncellemeleri ayrı geçişe bırakıldı. CI aynı ref'te
  eski koşuları iptal ediyor; fuzz koşuları çalışan kampanyayı iptal etmiyor.
- Destek ve güvenlik girişleri: `SUPPORT.md`/`.tr.md`, issue şablonu iletişim
  bağlantıları, GitHub özel güvenlik açığı bildirimi ve `scripts/README` dizini.
- 1 ve 10 GiB çalışma kümesi ölçümleri `GetProcessMemoryInfo` tepe değerlerini kullanır
  (Sable şifreleme 7,1 MiB, çözme 24,8 MiB; age 8,7 MiB). Sınırlı bellek kontrolleri
  artık 32 MiB (Windows Job Object) ve 96 MiB (Linux RLIMIT_AS) uygular; en iyi çaba
  Linux soğuk önbellek koşusu var; Windows ve 10 GiB soğuk önbellek koşuları yok.
