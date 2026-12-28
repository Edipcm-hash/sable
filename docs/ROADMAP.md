# Sable Yol Haritası

> **Türkçe** | [English](ROADMAP.en.md)

> Sable'ın mevcut durumu, tamamlanan çalışmalar ve üretim öncesi gereksinimleri.
> Dayanak: FIPS 203 (ML-KEM), FIPS 204 (ML-DSA), FIPS 205 (SLH-DSA) ve NIST IR 8547.
>
> **Yeni:** v1.3–v2.6.0 yol haritası kapanışı:
> [ROADMAP_NEXT.md](ROADMAP_NEXT.md).

## Durum özeti

| Aşama | Durum |
|---|---|
| v0.1.0 MVP (Finn the Human) | ✅ Hibrit KEM + AES-256-GCM dosya şifreleme, kimlik dosyası, CLI, testler, belgeler |
| v0.2.0-alpha.1 (Samurai Jack) | ✅ Hibrit gönderen imzası (Ed25519 + ML-DSA-65), v2 konteyner/kimlik, SL-128 v0.2 |
| **v0.3.0-alpha.1 (Dexter)** | ✅ **ACVP vektör testleri, sağlamlık testleri, fuzz hedefleri, CI — 31 test** |
| **v0.4.0-alpha.1 (Gumball Watterson)** | ✅ **İki dilli belgeler, CycloneDX SBOM, Unix izin regresyon testi** |
| **v0.5.0-alpha.1 (Garnet)** | ✅ **Kısa ömürlü kilitli tamponlar, cargo-deny politikası, keşifsel zamanlama probu** |
| **v0.6.0-alpha.1 (Ben Tennyson)** | ✅ **Tekrarlanabilir release kontrolü, kimlik başlığı fuzz hedefi** |
| **v0.7.0-alpha.1 (Steven Universe)** | ✅ **`inspect --json`, tüm sürümlere karakter adları** |
| **v0.8.0-alpha.1 (Jake the Dog)** | ✅ **`sable verify`: şifre çözmeden v2 imza doğrulama** |
| **v0.9.0-alpha.1 (Bubbles)** | ✅ **`verify --json`, `identity --json`, `verify` fuzz hedefi** |
| **vB-0.1 Beta (Mordecai)** | ✅ **Beta hattı; in-place AEAD + tampon yeniden kullanımı; Sable Lab ayrı deposu** |
| **vB-0.2 Beta (Rigby)** | ✅ **Deterministik konteyner KAT'leri; Sable Lab throughput örneği** |
| **vB-0.3 Beta (Darwin Watterson)** | ✅ **LockedKey ile CEK/KEK bellek kilitleme; Lab planlı çözme API'si** |
| **vB-0.4 Beta (Benson)** | ✅ **Test Me smoke (43 kontrol), v1.0 Stable Untested yol haritası, release-notes klasörü** |
| **vB-0.5 Beta (Courage)** | ✅ **`valid_mutations` fuzz hedefi; deterministik ağda imza yolu; Lab indirgenmiş planlı çözme API'si** |
| **vB-0.6 Beta (Bloo)** | ✅ **SBOM doğrulama, sürüm paketleme/checksum, GitHub artefaktları; Lab tur sınırı regresyonu** |
| **vB-0.7 Beta (Ed)** | ✅ **Dört DudeCT probu + yan kanal notu; bellek kapsamı incelemesi; Lab bayt kodek regresyonu** |
| **vB-0.8 Beta (Edd)** | ✅ **JSON sözleşmesi + uyumluluk matrisi dondurma adayı; Test Me v2; Lab anahtar programı testi** |
| **vB-0.9 Beta (Johnny Bravo)** | ✅ **Son beta/sürüm adayı: yeni özellik yok; CI action SHA pinleme + cargo-fuzz 0.13.2; sürüm adayı kontrol listesi; tüm regresyonlar** |
| **v1.0 Stable Untested (Robin)** | ✅ **Dondurulmuş biçim/API/JSON; kilitli tampon verimlilik optimizasyonu; `--force`/anahtar-yazıcı/bellek/paket/SBOM sağlamlaştırması; final kapı kanıtları** |
| **v1.1 Stable Untested (Blossom)** | ✅ **MIT/Apache-2.0 lisansı; genişletilmiş kilitli bellek/zeroize kapsamı; SMT çerçeveleme kontrolleri; çoklu-OS fuzz workflow'u; Test Me v3; yeni yan kanal probları; maskeleme iddiası yok** |
| **v1.2 Format-Frozen, Unaudited (Buttercup — Security Update)** | ✅ **Güvenlik sağlamlaştırması: passphrase-file izin denetimi + UTF-8 BOM, imzasız-encrypt uyarısı, `decrypt --json`/`--require-signature`, sabit zamanlı karşılaştırmalar, rastgele yedek adları, ml-kem 0.3.8, bağımsız ilkel vektörleri, deny.toml sertleştirmesi, SBOM hash'leri; Windows DACL denetimleri; decrypt_checked; hedged ML-DSA** |
| **v1.3 Format-Frozen, Unaudited (Raven)** | ✅ **Teslim UX: `sable doctor` (JSON/parola dosyası), `sable quickstart` geçici imzalı tur, Test Me v4 (70 kontrol), teslim testleri (65 Windows / 67 Unix), sonraki yol haritası yayını** |
| **v1.4 Format-Frozen, Unaudited (Starfire)** | ✅ **Güven ve birlikte çalışabilirlik hazırlığı: yerel imzalayan güven deposu (`trust add/list/check/remove`), `verify/decrypt --trusted`, fail-closed depo ayrıştırma, Test Me v5 (86 kontrol), trust testleri (67 Windows / 69 Unix)** |
| **v1.5 Format-Frozen, Unaudited (Cyborg)** | ✅ **Birlikte çalışabilirlik/karar hazırlığı: INTEROP notu (age 1.4/RFC 9980/SAFE eşlemesi, doğrudan uyumluluk yok), gösterge BENCHMARK temeli, Test Me v6 (86 kontrol); KMS/GUI/paralel/köprü ertelendi** |
| **v1.6 Format-Frozen, Unaudited (Beast Boy — Karar Sürümü)** | ✅ **Karar sürümü: v3 ertelendi; v1/v2 donduruldu; görsel yenileme (test özeti, fuzz haritası, konteyner); CREDITS; bakım modu; Test Me v7 (86)** |
| **v1.7 Format-Frozen, Unaudited (Aqualad — Bakım Sürümü)** | ✅ **Bakım sürümü: post-v1.6 CI/araç/benchmark/belge çalışmaları; dört platform paketi; Test Me v8 (86); tel/CLI/JSON değişikliği yok** |
| **v1.8 Format-Frozen, Unaudited (Kid Flash — Bağımlılık Geçişi)** | ✅ **Bağımlılık geçişi: rand 0.10, aes 0.9, aes-gcm 0.11, argon2 0.6, ghash 0.6, polyval 0.7; SBOM 130/131; Test Me v9 (86); tel/CLI/JSON değişikliği yok** |
| **v1.9 Format-Frozen, Unaudited (Speedy — Doğrulama ve Prototip Sürümü)** | ✅ **Doğrulama/prototip: sınırlı bellek ve soğuk önbellek kontrolleri, pqfe benchmark'ı, GUI prototipi, fuzz yeniden koşusu, bloklayıcı Windows reproducibility düzeltmesi; Test Me v10 (86); tel/CLI/JSON değişikliği yok** |
| **v2.0 Beta / Experimental (Terra — Dağıtım ve ASCII Armor Sürümü)** | ✅ **Beta etiketi, kullanıcı odaklı README, ASCII armor (`--armor`), kurucular/crate paketleme hazırlığı, hikâye/demo/teşekkürler; Test Me v11 (86); biçimler değişebilir** |
| **v2.1 Beta / Experimental (Bumblebee — SSH Klasik Alıcı Sürümü)** | ✅ **SSH Ed25519 alıcıları (`-R`/`--ssh-key`), classical-only suite 2 (X25519; ML-KEM yok), açık güvenlik etiketi; Test Me v11 (86); 71 Win / 73 Unix testi** |
| **v2.1.1 Beta / Experimental (Bumblebee — Windows ARM64 ve bağımlılık tazeleme)** | ✅ **`field-offset 0.3.8`, Windows ARM64, ARM64 `install.ps1`, binstall metadata, macOS Homebrew kurulumu doğrulandı** |
| **v2.2.0 Beta / Experimental (Nightwing — Paralel Akış ve age Köprüsü Sürümü)** | ✅ **paralel parça akışı, `rekey`, yerel age v1 klasik X25519 köprüsü, SLSA sürüm attestation'ı; 78 Win / 80 Unix testi** |
| **v2.3.0 Beta / Experimental (Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü)** | ✅ **`passwd`, age scrypt/ssh-ed25519/armor, OpenPGP şifrele/çöz/doğrula, TPM mühürlü parola, escrow/kurtarma runbook'u; 93 Win / 96 Unix testi** |
| **v2.4.0 Beta / Experimental (Jericho — OpenPGP İmzalama ve Provenance Sürümü)** | ✅ **OpenPGP imzalama ve imzalı+şifreli mesajlar, CI'da derlenen altı platform etiketi (7 ZIP) için build-time SLSA provenance, yenilenmiş demo; 97 Win / 99 Unix testi** |
| **v2.5.0 Beta / Experimental (Killer Frost — OpenPGP Simetrik Mesaj Sürümü)** | ✅ **İsteğe bağlı imzalı parola tabanlı (simetrik) OpenPGP mesajları, GnuPG 2.4.9 ile iki yönlü birlikte çalışabilirlik, yenilenmiş demo; 99 Win / 101 Unix testi** |
| **v2.6.0 Beta / Experimental (Zatanna — Eşikli Kurtarma Sürümü)** | ✅ **Kimlik parolası için çevrimdışı N-of-K eşikli kurtarma paylaşımları (GF(256) üzerinde Shamir), bağımsız Python çapraz kontrolü, yeni bağımlılık yok; 106 Win / 108 Unix testi** |
| Gönderen imzası (ML-DSA) | ✅ Hibrit Ed25519 + ML-DSA-65, v2 imza footer'ı ve `--sign`/`--from` akışı |
| Resmi KAT/ACVP, fuzzing, yan kanal | 🚧 NIST ACVP kısmi vektör testleri + fuzz hedefleri var; yan kanal ölçümü ve kapsamlı fuzzing yok |
| Bağımsız güvenlik incelemesi / denetim | ⬜ Üretim öncesi zorunlu |
| Üretim kullanımı | ⛔ Henüz değil |

## Tamamlananlar — v0.1.0 (Finn the Human)

- [x] Kapsam: alıcı açık anahtarına dosya şifreleme; MVP sınırları belgeli
- [x] Hibrit KEM: X25519 + ML-KEM-768 (FIPS 203), HKDF-SHA-256 ile birleştirme
- [x] AEAD: AES-256-GCM, 64 KiB parçalı akış, başlık + sayaç + son bayrağı AAD'de
- [x] Çok alıcılı sarma; alıcı başına taze geçici X25519 ve ML-KEM kapsüllemesi
- [x] Parola korumalı kimlik: Argon2id + AES-256-GCM (`.sdrk`), açık anahtar metni (`.sdrpub`)
- [x] CLI: `keygen`, `identity`, `encrypt`, `decrypt`, `inspect`
- [x] Geçici dosya ile çıktı (normal yolda yeniden adlandırma; `--force` yolunda önce silme); hatalı çözümde çıktı yayımlamama; üzerine yazma koruması
- [x] Gizli malzeme için `zeroize`, `#![forbid(unsafe_code)]`
- [x] 18 test: birim, entegrasyon (tur, sınır, bozulma, yanlış anahtar), CLI süreç testleri
- [x] Tehdit modeli, mimari, tel biçimi, güvenlik politikası

## Tamamlananlar — v0.2.0-alpha.1 (Samurai Jack)

- [x] **Hibrit gönderen imzası:** Ed25519 (RFC 8032) + ML-DSA-65 (FIPS 204). İki imza
      bağımsız doğrulanır; biri geçersizse dosya reddedilir (`Error::Signature`).
- [x] **v2 imzalı konteyner:** v2 header + son parçadan sonra 5365 baytlık imza
      footer'ı (`SBSL`). İmza transcript'i SHA-512 ile başlık + tüm parçalar +
      imza açık anahtarlarını kapsar. v1 imzasız konteynerler okunmaya devam eder.
- [x] **v2 kimlik + `.sigpub`:** Kimlik dosyası v2'de Ed25519 ve ML-DSA-65 tohumlarını
      taşır (2496 B blob; 2562 B `.sdrk`); yeni `.sigpub` (1984 B) imza açık anahtarı.
      `keygen` v2 üretir; v1 kimlikler okunabilir (imza anahtarı yok).
- [x] **CLI:** `encrypt --sign <sdrk>` (imzalı v2), `decrypt --from <sigpub>` (beklenen
      göndereni zorunlu kılar), `identity <sigpub>`, `inspect` v2 bilgisi.
- [x] **Testler:** 7 birim + 9 entegrasyon + 3 imzalı konteyner + 4 CLI + 1 doküman =
      **24 test**; clippy `-D warnings` ve fmt temiz. İmza/footer bozulma ve kesme testleri.
- [x] **Belgeler:** FORMAT v1/v2, ARCHITECTURE, THREAT_MODEL, README, CHANGELOG ve
      `RELEASE_NOTES_v0.2.0-alpha.1.md` güncellendi.
- [x] **Sable Lab SL-128 v0.2:** RC(4)=RC(39) tekrarı düzeltildi; 68/68 sabit benzersiz;
      yeni KAT + v0.2 ölçüm notu. Laboratuvar hattı üretimden bağımsız ve üretim dışıdır.

## Tamamlananlar — v0.3.0-alpha.1 (Dexter)

- [x] **NIST ACVP vektör testleri:** `tests/acvp.rs`; resmi ACVP-Server commit
      `c719d09b` internal projection verilerinden filtrelenmiş ML-KEM-768 keyGen,
      encapsulation, decapsulation (60 vaka) ve ML-DSA-65 keyGen, deterministic sigGen,
      sigVer (55 vaka). Toplam **115 vaka**; kaynak/özet: `tests/vectors/README.md`.
- [x] **Deterministik sağlamlık testleri:** `tests/robustness.rs`; rastgele ve mutasyona
      uğramış başlık/konteyner baytları ile malformed açık anahtar metinlerinde panik
      olmaması (1500 mutasyon + 600 rastgele girdi + 2000 metin).
- [x] **Fuzz hedefleri:** `fuzz/` altında `inspect`, `decrypt`, `public_keys`
      (libFuzzer/cargo-fuzz); `fuzz.yml` ile manuel smoke workflow.
      Bu Windows-GNU ortamında libfuzzer-sys/MinGW bağlama sınırı nedeniyle yerel
      campaign çalıştırılamadı; kapsamlı fuzzing hâlâ açık iş.
- [x] **CI ve kaynak denetimi:** `.github/workflows/ci.yml` (fmt, clippy, üretim + lab
      testleri, release build, RustSec audit-check) ve `.github/workflows/fuzz.yml`.
      SBOM, imzalı sürüm ve tekrarlanabilir derleme henüz yok.
- [x] **Bağımlılık test araçları:** `ml-kem` `deterministic` özelliği (yalnız KAT
      API'si; çalışma zamanı RNG yolunu değiştirmez), `serde_json` dev bağımlılığı.
- [x] **Test sayısı:** 7 birim + 5 ACVP + 4 CLI + 2 robustluk + 9 uçtan uca +
      3 imzalı konteyner + 1 doküman = **31 test**; clippy `-D warnings`, fmt temiz.

## Tamamlananlar — v0.4.0-alpha.1 (Gumball Watterson)

- [x] **İki dilli belgeler:** Türkçe/İngilizce tüm belge çiftleri ve her sayfada dil
      bağlantısı. Çeviri kapsamı README, güvenlik/tehdit/mimari/biçim/yol haritası,
      sürüm notları, Lab ve araştırma/doğrulama notlarını içerir.
- [x] **SBOM:** `scripts/generate_sbom.py` Cargo metadata'sından CycloneDX 1.5 SBOM
      üretir; `sbom.cdx.json` depoda, CI artifact'ı olarak yüklenir.
- [x] **Dosya izni regresyonu:** Unix'te `.sdrk` dosyasının `0600` kalmasını doğrulayan
      teste (`tests/roundtrip.rs`) eklendi; Windows'ta ACL sertleştirmesi hâlâ yok.
- [x] **Test sayısı:** Windows'ta **31**, Unix'te **32** (bir Unix'e özel izin testi);
      kriptografik biçim, CLI ve anahtar biçimi v0.3 ile aynı.

## Tamamlananlar — v0.5.0-alpha.1 (Garnet)

- [x] **Kısa ömürlü kilitli tamponlar:** `src/mem.rs` sayfa hizalı 64 KiB `LockedBuffer`
      (`mlock`/`VirtualLock`, `region` crate); kimlik sırrı serileştirmesi ve parça düz
      metni tamponlarında kullanılır. Kilit reddedilirse `zeroize` yine uygulanır.
      Uzun ömürlü anahtar nesneleri, Argon2id belleği, çekirdek dump'ları ve hibernation
      kapsam dışıdır.
- [x] **Tedarik zinciri politikası:** `deny.toml`; `cargo deny check` (RustSec
      advisory'leri, lisans izin listesi, banlar, kaynaklar); CI ayrı `deny` işi
(`EmbarkStudios/cargo-deny-action` commit SHA pinli, v2.1.5; vB-0.9'da tüm action'lar SHA'ya sabitlendi).
- [x] **Yan kanal başlangıcı:** `examples/timing_probe.rs` keşifsel DudeCT probu;
      X25519 skaler biti ve ML-KEM-768 geçerli/geçersiz şifreli metin sınıfları.
      Tek yerel çalıştırma ve sınırlı örneklem; sabit zamanlılık kanıtı değildir.
- [x] **Test sayısı:** Windows'ta **34**, Unix'te **35** (10 birim; 3'ü kilitli tampon
      birim testi; Unix'e özel dosya izni testi dahil). Zamanlama probu assert'li test
      değildir ve bu sayıya dahil değildir.

## Tamamlananlar — v0.6.0-alpha.1 (Ben Tennyson)

- [x] **Tekrarlanabilir release kontrolü:** `scripts/check_reproducible.py`, release
      ikilisini ayrı hedef dizinlerinde `--remap-path-prefix` ve `SOURCE_DATE_EPOCH=0`
      ile iki kez derleyip SHA-256 karşılaştırır; CI'da ayrı `reproducible` işi.
      Kontrollü aynı ortam kontrolüdür, ortamlar arası garanti değildir.
- [x] **Kimlik başlığı fuzz hedefi:** `inspect_identity_header(&[u8])` public API'si
      (dosya okuyucu bunu kullanır) ve `fuzz/fuzz_targets/identity.rs`; fuzz smoke
      işi artık `inspect`, `decrypt`, `public_keys`, `identity` hedeflerini çalıştırır.
- [x] **Test sayısı:** Windows'ta **35**, Unix'te **36** (11 birim; yeni doğrudan başlık
      parser testi dahil). Yeni fuzz hedefi assert'li birim testi değildir, ancak fuzz
      smoke'ta derlenip çalışır.

## Tamamlananlar — v0.7.0-alpha.1 (Steven Universe)

- [x] **`inspect --json`:** parola gerektirmeyen başlık özetini kararlı JSON olarak
      yazdırır (`version`, `suite`, `chunk_size`, `file_id_hex`, `recipients`,
      `signature_present`, `signature_verified: null`). İnsan çıktısı korunur; yeni
      çalışma zamanı bağımlılığı yoktur. `signature_verified` `null`'dır çünkü
      `inspect` imzayı doğrulamaz.
- [x] **Sürüm adları:** v0.1'den v0.7'ye her sürüme parantez içinde popüler bir
      Cartoon Network karakteri verildi (gerçek karakterler; resmi ortaklık değil).
      GitHub sürüm başlıkları/gövdeleri, sürüm notları, değişiklik günlüğü başlıkları
      ve yol haritası tabloları güncellendi; eski etiketler değiştirilmedi.
- [x] **Test sayısı:** Windows'ta **35**, Unix'te **36** (11 birim); CLI JSON
      doğrulamaları mevcut testlere eklendi.

## Tamamlananlar — v0.8.0-alpha.1 (Jake the Dog)

- [x] **`sable verify`:** v2 konteynerin Ed25519 + ML-DSA-65 imzasını şifre çözmeden
      ve parola/anahtar olmadan doğrular. Başlık + tüm parça çerçeveleri + footer'ı
      doğrular, imzalayan parmak izini yazdırır; `--from <sigpub>` beklenen imzalayanı
      sabitler. v1 imzasız, bozuk, kesik veya fazladan veri içeren konteynerler reddedilir.
- [x] **Kütüphane API'si:** `sable::container::verify_signature<R: Read>(&mut R) ->
      Result<SignerPublic>`; imza geçerliyse gömülü açık anahtarı döndürür.
- [x] **Test sayısı:** Windows'ta **35**, Unix'te **36** (11 birim); verify kontrolleri
      mevcut CLI ve imza testlerine eklendi.

## Tamamlananlar — v0.9.0-alpha.1 (Bubbles)

- [x] **Otomasyon JSON'ları:** `sable verify <dosya> --json` başarıda `format_version`,
      `signature_verified: true`, `signer_fingerprint_hex`, `signer_pinned` alanlarını;
      `sable identity <anahtar> --json` ise `kind`, `fingerprint_hex`, `size_bytes` ve
      alıcı için `recipient_id_hex` alanlarını yazar. Hatalar stderr'e gider, başarı
      JSON'u basılmaz; insan okunur çıktı korunur.
- [x] **Verify fuzz hedefi:** `fuzz/fuzz_targets/verify.rs`; fuzz smoke artık beş hedefi
      (`inspect`, `decrypt`, `public_keys`, `identity`, `verify`) çalıştırır.
- [x] **Sürüm takma adı:** v0.9.0-alpha.1 → **Bubbles** (The Powerpuff Girls).
- [x] **Test sayısı:** Windows'ta **35**, Unix'te **36** (11 birim); JSON alan
      doğrulamaları mevcut CLI testlerine eklendi.

## Tamamlananlar — vB-0.1 Beta (Mordecai)

- [x] **Beta sürüm hattı:** Görünen ad `vB-0.1 Beta`; git etiketi `vB-0.1-beta`;
  Cargo sürümü `0.1.0-beta.1`. Eski alpha etiketleri tarihsel olarak korunur.
- [x] **AEAD yol optimizasyonu:** parça şifreleme `encrypt_in_place_detached`,
  çözme `decrypt_in_place_detached` ile yerinde; ciphertext tamponu parça başına
  yeniden kullanılıyor; `verify_signature` da ciphertext tamponunu yeniden kullanıyor.
  `examples/transform_bench.rs` bellek içi throughput ölçümü ekler.
- [x] **Sable Lab ayrılığı:** `lab/` ana depodan kaldırıldı; bağımsız
  [Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab) deposunda
  kendi CI'ı, README'si ve `vB-0.1-beta` sürüm notlarıyla bulunur; ana CI Lab
  testlerini çalıştırmaz; Lab'ın `sl128` kodu Sable üretimine bağlı değildir.
- [x] **Test sayısı:** Windows'ta **35**, Unix'te **36** (11 birim); davranış
  değişmedi, optimize yollar mevcut testlerle doğrulandı.

## Tamamlananlar — vB-0.2 Beta (Rigby)

- [x] **Deterministik konteyner KAT'leri:** `tests/known_answer.rs`; sabit SplitMix64
      akışıyla sabit kimlik/anahtar/nonce üretir ve unsigned küçük, 64 KiB+1 sınır
      konteyneri ile imzalı küçük konteynerin SHA-256 altın özetlerini doğrular.
- [x] **Lab vB-0.2:** `sable-lab` deposunda `sl128/examples/throughput.rs` blok
      throughput smoke örneği, yeni sürüm notları ve README güncellemesi; eşzamanlı
      `vB-0.2-beta` etiketiyle yayınlanır.
- [x] **Sürüm adı:** vB-0.2 Beta → **Rigby** (Regular Show). Eski adlar/etiketler korunur.
- [x] **Test sayısı:** Windows'ta **36**, Unix'te **37** (11 birim + 1 deterministik
      konteyner KAT testi).

## Tamamlananlar — vB-0.3 Beta (Darwin Watterson)

- [x] **Bellek sertleştirmesi:** `LockedBytes<N>` generic kilitli bellek türü;
  `LockedKey` (4 KiB kullanılabilir alan, 16 KiB hizalı ayırma) geçici CEK ve KEK
  için kullanılır; 64 KiB `LockedBuffer` parça düz metni/kimlik serileştirmesinde
  kalır. Drop önce kullanılabilir payload'ı `zeroize` eder, sonra kilidi bırakır;
  hizalama dolgusu kullanılmaz ve sır taşımaz; kilit başarısız olsa da sıfırlama
  geçerlidir.
- [x] **Lab vB-0.3:** `sl128::decrypt_block_with_schedule` API'si eklendi;
  `decrypt_block` bunu kullanır. Throughput örneği one-shot ve önceden hesaplanan
  planı karşılaştırır; `sl128` crate sürümü 0.2.1 (SL-128 v0.2 tasarımı değişmez).
- [x] **Sürüm adı:** vB-0.3 Beta → **Darwin Watterson** (The Amazing World of Gumball).
  Eski adlar/etiketler korunur.
- [x] **Test sayısı:** Windows'ta **37**, Unix'te **38** (12 birim + 1 deterministik
  konteyner KAT testi).

## Tamamlananlar — vB-0.4 Beta (Benson)

- [x] **Test Me:** `docs/TEST_ME.md` / `.en.md` L0–L7 değerlendirme yol haritası;
  `scripts/test_me.py` geçici klasörde sentetik veriyle 43 kontrollük black-box smoke
  (imzalı v2, 64 KiB sınırı, JSON, negatif yollar, v1, çıktı koruması, kimlik).
- [x] **v1.0 Stable Untested yol haritası:** `docs/ROADMAP_v1.0_STABLE_UNTESTED.md` /
  `.en.md`; vB-0.9 Beta sonrası kapsam, giriş kapısı, sürüm günü kontrol listesi,
  riskler ve durma koşulları. "Stable" biçim/API disiplini hedefidir; "Untested"
  bağımsız dış test/denetim yapılmadığını belirtir; güvenlik iddiası değildir.
- [x] **Sürüm notları tek klasörde:** tüm iki dilli notlar `release-notes/` altında,
  indeks `release-notes/README(.en).md`; kök ve belge bağlantıları güncellendi.
  Lab deposunda da aynı düzen (`release-notes/`) uygulandı.
- [x] **Lab vB-0.4:** planlı çözme regresyon testi 256 rastgele blokta eşdeğerlik;
  Lab test sayısı **15** (7 kütüphane + 8 entegrasyon); crate sürümü 0.2.1 ve SL-128
  v0.2 tasarımı değişmez.
- [x] **Sürüm adı:** vB-0.4 Beta → **Benson** (Regular Show). Eski adlar/etiketler korunur.
- [x] **Test sayısı:** Sable Rust testleri Windows'ta **37**, Unix'te **38** (değişmedi;
  12 birim + 1 KAT); Test Me smoke **43 kontrol**; Lab **15/15**.

## Tamamlananlar — vB-0.5 Beta (Courage)

- [x] **Fuzz derinliği:** yeni `fuzz/fuzz_targets/valid_mutations.rs` sabit geçerli
  imzalı v2 konteyner üzerine fuzz girdisini XOR mutasyonu uygular ve `inspect`,
  `verify_signature`, `decrypt_with_info` çalıştırır. Fuzz smoke workflow'u altı
  hedefe çıkarıldı: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`,
  `valid_mutations`. Tüm hedefler Windows GNU'da `cargo check --bins` ile doğrulandı.
- [x] **Deterministik dayanıklılık:** `tests/robustness.rs` mutasyon/rastgele girdi
  döngüleri artık `verify_signature` yolunu da çağırıyor.
- [x] **Lab vB-0.5:** `decrypt_block_reduced_with_schedule` API'si; 64 rastgele blok ×
  10 tur değeri için planlı/tek-atışlık eşdeğerlik regresyon testi. Lab test sayısı
  **16** (7 kütüphane + 9 entegrasyon); `sl128` sürümü 0.2.2; SL-128 v0.2 tasarımı
  değişmez.
- [x] **Sürüm adı:** vB-0.5 Beta → **Courage** (Courage the Cowardly Dog). Eski
  adlar/etiketler korunur.
- [x] **Test sayısı:** Sable Rust testleri Windows'ta **37**, Unix'te **38** (değişmedi;
  12 birim + 1 KAT); Test Me **43 kontrol**; Lab **16/16**.

## Tamamlananlar — vB-0.6 Beta (Bloo)

- [x] **SBOM doğrulama:** yeni `scripts/validate_sbom.py` yapısal tutarlılığı (kök
  Cargo sürümü, benzersiz `bom-ref`'ler, her bileşen için dependency düğümü, bilinmeyen
  hedef yok) doğrular; isteğe bağlı `--schema` resmi JSON Schema uygular. CI'ya eklendi.
- [x] **Paketleme/checksum:** yeni `scripts/package_release.py` sabit zaman damgalı
  ZIP, `RELEASE_MANIFEST.json` ve `sha256sum -c` uyumlu `SHA256SUMS` üretir. CI
  paketleme smoke'u ve `sha256sum -c` adımı vardır. Yeni
  `docs/RELEASE_PROCESS.md`/`.en.md` süreci ve sınırları belgeler.
- [x] **GitHub varlıkları:** vB-0.6 sürümüyle birlikte Windows x86_64 GNU arşivi,
  `SHA256SUMS`, `RELEASE_MANIFEST.json` ve `sbom.cdx.json` yüklenecek. Kod imzası/signed
  checksum/SLSA provenance **yoktur**.
- [x] **Proje denetimi:** vB-0.6 öncesi tüm proje sağlık denetimi
  `docs/research/project-audit-pre-vB-0.6.md`/`.en.md` ve doğrulama raporunda
  belgelendi.
- [x] **Lab vB-0.6:** `reduced_decrypt_rejects_more_than_rounds` regresyonu (tur sınırı
  `#[should_panic]`); Lab test sayısı **17** (7 kütüphane + 10 entegrasyon); `sl128`
  sürümü 0.2.2, SL-128 v0.2 tasarımı değişmez.
- [x] **Sürüm adı:** vB-0.6 Beta → **Bloo** (Foster's Home for Imaginary Friends).
  Eski adlar/etiketler korunur.
- [x] **Test sayısı:** Sable Rust testleri Windows'ta **37**, Unix'te **38** (değişmedi;
  12 birim + 1 KAT); Test Me **43 kontrol**; Lab **17/17**.

## Tamamlananlar — vB-0.7 Beta (Ed)

- [x] **Yan kanal kapsamı:** `examples/timing_probe.rs` iki yeni keşifsel DudeCT probu
  (`aes256gcm_tag_valid_vs_invalid`, `ed25519_verify_valid_vs_invalid`); toplam dört
  prob. Yeni `docs/SIDE_CHANNEL.md`/`.en.md` probları, komutları, üçer yerel
  çalıştırmanın t değerlerini ve belirsizlik/kanıt olmama sınırlarını belgeler.
- [x] **Bellek kapsamı incelemesi:** yeni kilit iddiası yok; `LockedKey` CEK/KEK,
  `LockedBuffer` parça düz metni/kimlik serileştirmesi kapsamı ve kilitli olmayan
  alanlar (uzun ömürlü anahtarlar, Argon2id, shared/IKM) açıkça belgelendi.
- [x] **Lab vB-0.7:** `byte_codecs_roundtrip_and_use_little_endian_words` testi; Lab
  test sayısı **18** (7 kütüphane + 11 entegrasyon); `sl128` sürümü 0.2.2 ve SL-128
  v0.2 tasarımı değişmez.
- [x] **Sürüm adı:** vB-0.7 Beta → **Ed** (Ed, Edd n Eddy). Eski adlar/etiketler korunur.
- [x] **Test sayısı:** Sable Rust testleri Windows'ta **37**, Unix'te **38** (değişmedi;
  12 birim + 1 KAT); Test Me **43 kontrol**; Lab **18/18**.
- [x] **Sürüm artefaktları:** vB-0.7 GitHub yayınına Windows x86_64 GNU arşivi,
  SBOM, manifest ve `SHA256SUMS` eklenecek; kod imzası/SLSA yok.

## Tamamlananlar — vB-0.8 Beta (Edd)

- [x] **JSON sözleşmesi:** `docs/JSON_CONTRACT.md`/`.en.md`; `inspect --json`,
  `verify --json`, `identity --json` için tam alan kümeleri, tipler, hex uzunlukları
  ve hata davranışı.
- [x] **Uyumluluk matrisi:** `docs/COMPATIBILITY.md`/`.en.md`; konteyner v1/v2,
  kimlik v1/v2, açık anahtar metinleri, CLI JSON sözleşmesi ve sürümleme için
  dondurma adayı.
- [x] **Sözleşme testi:** `tests/json_contract.rs` (tam anahtar kümesi, tipler, hex
  uzunlukları, hata çıktısında stdout boşluğu). Test sayısı Windows'ta **38**,
  Unix'te **39**.
- [x] **Test Me v2:** `scripts/test_me.py`; 43 kontrol aynı, JSON tam alan kümesi/tip/
  hex ve başarısız komutlarda stdout boş/stderr dolu sözleşmesi eklendi.
- [x] **Lab vB-0.8:** `key_schedule_is_deterministic_and_has_round_keys` testi;
  test sayısı **19** (7 kütüphane + 12 entegrasyon); `sl128` sürümü 0.2.2 ve SL-128
  v0.2 tasarımı değişmez.
- [x] **Sürüm adı:** vB-0.8 Beta → **Edd** ("Double D", Ed, Edd n Eddy). Eski
  adlar/etiketler korunur.
- [x] **Test sayısı:** Sable Rust testleri Windows'ta **38**, Unix'te **39** (yeni
  JSON sözleşme testi); Test Me v2 **43 kontrol**; Lab **19/19**.
- [x] **Sürüm artefaktları:** vB-0.8 GitHub yayınına Windows x86_64 GNU arşivi,
  SBOM, manifest ve `SHA256SUMS` eklenecek; kod imzası/SLSA yok.

## Tamamlananlar — vB-0.9 Beta (Johnny Bravo) — son beta / sürüm adayı

- [x] **Yeni özellik yok:** tel biçimi, kimlik biçimi, kriptografik yapı, CLI JSON
  sözleşmesi ve Test Me v2 (43 kontrol) vB-0.8 ile aynı.
- [x] **Tedarik zinciri sağlamlaştırması:** tüm GitHub Actions `uses:` satırları 40
  karakterli commit SHA'sına sabitlendi; `cargo-fuzz` 0.13.2'ye tam sürüm pinlendi
  (`--locked`). Bu, açık action-pinleme/cargo-fuzz sürümü riskini kapatır.
- [x] **Sürüm adayı kontrol listesi:** yeni `docs/RELEASE_CHECKLIST.md`/`.en.md`;
  dondurma kapsamı, yerel doğrulamalar, yayın günü adımları, bilinen sınırlar ve
  v1.0'a kalan açık kapılar.
- [x] **Regresyonlar:** Sable Rust testleri Windows'ta **38**, Unix'te **39**
  (değişmedi); Test Me v2 **43 kontrol**; ACVP **115 vaka**; Lab **19/19** (7
  kütüphane + 12 entegrasyon), Python 9/9.
- [x] **Lab vB-0.9:** yeni özellik yok; `sl128` 0.2.2 ve SL-128 v0.2 tasarımı
  değişmez; README/sürüm notları Johnny Bravo ile güncel.
- [x] **Sürüm adı:** vB-0.9 Beta → **Johnny Bravo**. Eski adlar/etiketler korunur.
- [x] **Bilinen sınırlar donduruldu:** BETA/bağımsız denetim yok; lisans seçilmedi;
  kod imzası/SLSA yok; yalnız Windows x86_64 GNU artefaktı; uzun fuzz, SMT, tam yan
  kanal/maskeleme, dış değerlendirme yok.
- [x] **Sürüm artefaktları:** vB-0.9 GitHub yayınına Windows x86_64 GNU arşivi,
  SBOM, manifest ve `SHA256SUMS` eklenecek; kod imzası/SLSA yok.
- [ ] **v1.0 Stable Untested:** ayrı sürüm; bu beta yayınıyla otomatik gelmez.
  Giriş kapısı ve açık maddeler `ROADMAP_v1.0_STABLE_UNTESTED.md`/`.en.md` belgesinde.

## Devam eden vB-0.9 Beta — performans, yan kanal, bellek ve tedarik zinciri

Öncelik sırası:

1. [x] **Gönderen imzası (P0) — v0.2.0-alpha.1'de tamamlandı.** FIPS 204 ML-DSA-65 +
   Ed25519 hibrit imza; v2 başlık ve footer, `--sign`/`--from`. Kütüphane: RustCrypto
   `ml-dsa 0.1.3` (bağımsız denetlenmedi) + `ed25519-dalek 3.0.0`. Kalan: bağımsız
   inceleme ve kapsam/yan kanal testleri.
2. [x] **Resmi test vektörleri (P0) — kısmi.** ML-KEM-768 ve ML-DSA-65 için NIST ACVP
   vektörleri (115 vaka) eklendi. Tam ACVP sertifikasyonu, kendi biçimimiz için
   deterministic vektörler ve tüm FIPS 203/204 profilleri kapsam dışıdır.
3. [x] **Fuzzing (P0) — hedefler eklendi.** `inspect`, `decrypt`, `public_keys`,
   `identity`, `verify`, `valid_mutations`;
   deterministik sağlamlık testleri CI'da koşar. Kapsamlı libFuzzer campaign'i ve
   yerel Windows-GNU çalıştırması hâlâ açık iş.
4. [ ] **Yan kanal ölçümü (P1) — başlangıç.** `examples/timing_probe.rs` dört keşifsel
   DudeCT probu içerir; kapsamlı ölçüm, maskeleme ve sabit zamanlı kod incelemesi açık.
   Sabit zamanlılık iddiaları ölçüme dayandırılmalıdır.
5. [ ] **Bellek ve dosya sistemi sertleştirmesi (P1) — kısmi.** Kısa ömürlü
   tamponlarda en iyi çaba `VirtualLock`/`mlock` var; uzun ömürlü anahtar nesneleri,
   Windows'ta ACL/DPAPI/TPM/HSM, Argon2id belleği ve parola dosyası izinleri açık.
   Unix'te `.sdrk` için 0600 zaten uygulanıyor ve test ediliyor.
6. [x] **Tedarik zinciri ve CI (P1) — kısmi.** `.github/workflows/ci.yml` ve
   `fuzz.yml`, RustSec audit-check, CycloneDX SBOM üretimi, `cargo deny check` ve
   kontrollü tekrarlanabilir derleme kontrolü eklendi. İmzalı sürüm henüz yok.
7. [x] **Kullanılabilirlik (P2) — kısmi.** `inspect --json`, `verify --json`,
   `identity --json` ve `sable verify` eklendi; anlaşılır hata mesajları, büyük dosya
   performansı ve diğer kullanılabilirlik işleri açık kalabilir.

Kabul kriterleri: vB-0.9 Beta testleri yeşil; ACVP vektör testleri geçer; fuzz hedefleri
derlenebilir; CI yeşil; belgeler ve güvenlik iddiaları tehdit modeliyle tutarlı.

## Tamamlananlar — v1.0 Stable Untested

- [x] **Dondurma:** tel v1/v2, kimlik v1/v2, CLI komutları ve JSON sözleşmesi
  donduruldu; yeni özellik yok; `docs/V1_RELEASE_CHECKLIST.md`/`.en.md` giriş kapısı ve
  kalan riskleri kaydeder.
- [x] **Performans:** yeniden kullanılan kilitli tamponlarda yerinde AEAD, hot-path'te
  düz/şifreli metin heap kopyası yok, AAD tek tampon ve verify alımı tek allocate.
  Kontrollü A/B (7 dönüşümlü proses çifti, 1–32 MiB): encrypt +3,5–10,1%, decrypt
  +33,3–135,3%.
- [x] **Sağlamlaştırma:** `--force` dizin/bağlantı çıktısını reddeder; açık anahtar
  yazıcıları üzerine yazmaz; Argon2id çalışma blokları açıkça sıfırlanır; AES tur
  anahtarları `zeroize` özellikleriyle temizlenir; LF `SHA256SUMS` ve tek-okuma paketleme;
  final-tag/sürüm kapısı; SBOM ulaşılabilirlik/tip denetimi; bundle repro doğrulaması.
- [x] **Doğrulama:** Sable Rust testleri **Windows 38 / Unix 39** (sayı aynı, daha güçlü
  regresyonlar); Test Me v2 **43**; ACVP **115**; Lab **19/19**; SBOM 139/140 kök `1.0.0`;
  tekrarlanabilir binary `a14bdafe…` / 1.379.840 B.
- [x] **Stable Untested:** dış bağımsız test/denetim yok; kod imzası/SLSA yok; lisans
  seçilmedi; yalnız Windows x86_64 GNU artefaktı; uzun fuzz/SMT/yan kanal/bellek sınırları
  açıkça belgeli.
- [ ] **Üretim uygunluğu kapısı:** bağımsız kriptografik/yazılım güvenliği incelemesi,
  sertifikasyon, anahtar yaşam döngüsü vb. açık; v1.0 güvenlik onayı değildir.

## vB-0.9 sonrası: v1.0 Stable Untested

Ayrıntılı yol haritası: [ROADMAP_v1.0_STABLE_UNTESTED.md](ROADMAP_v1.0_STABLE_UNTESTED.md) /
[English](ROADMAP_v1.0_STABLE_UNTESTED.en.md). Bu, vB-0.9 Beta'dan sonra hedeflenen
`Sable v1.0 Stable Untested` sürüm adayıdır. "Stable" biçim, API ve sürüm disiplininin
dondurulmasını hedefler; "Untested" dışarıdan bağımsız bir güvenlik denetimi veya
kapsamlı dış değerlendirme yapılmadığını açıkça belirtir. Bir güvenlik veya üretim
uygunluğu iddiası değildir.

## Üretim öncesi: üretim uygunluğu kapısı (bağımsız denetim)

`v1.0 Stable Untested` bu kapının geçildiği anlamına gelmez. Aşağıdaki bağımsız
inceleme ve sertifikasyon adımları, üretim uygunluğu iddiası için ayrıca gereklidir.

- [ ] **Bağımsız kriptografik inceleme.** Özellikle hibrit KEM birleştiricimiz, AAD
      düzeni, biçim ve tehdit modeli bir kriptografi uzmanı/denetim firması tarafından
      incelenmeli. Bulgular kapatılmadan "güvenli" denmemeli.
- [ ] Bağımsız yazılım güvenliği incelemesi/sızma testi; bulgu yönetimi.
- [ ] Resmi ACVP/KAT sonuçları; hedef pazar için gerekliyse FIPS 140-3 doğrulanmış modül
      veya Common Criteria yoluyla değerlendirme. (Zorunluluk ürün hedefine bağlıdır.)
- [ ] Biçim v1'in dondurulması, geriye uyumluluk ve kripto çevikliği: algoritma ID'leri,
      yükseltme yolu, eski sürümlerin kullanımdan kaldırılma politikası.
- [ ] Anahtar yaşam döngüsü: rotasyon, iptal, yedekleme, kurtarma, çok cihaz, erişim
      kontrolü, kurumsal entegrasyon (gerekliyse HSM/KMS).
- [ ] Gönderen imzası için güven modeli, anahtar dağıtımı ve trust anchor.
- [ ] Üretim çalıştırma kitabı: sürüm takvimi, geri alma, olay müdahalesi, sorumlu açıklama.
- [ ] 2030/2035 NIST IR 8547 geçişiyle hizalama: klasik algoritmalardan çıkış planı.

## Çeviklik ve uyum

- Suite kimliği ayrı bir alandadır; yeni primitif/parametre seti yeni suite gerektirir.
- Bilinmeyen sürüm/suite reddedilir; gelecekte downgrade koruması yeniden değerlendirilir.
- Uzun ömürlü verilerde bugünden hibrit/PQC sarma kullanılır (harvest-now-decrypt-later).
- KVKK/GDPR, ihracat kontrolü ve anahtar yedeklerinin hukuki durumu için uzman hukuki
  danışmanlık alınmalıdır (bu belge hukuki tavsiye değildir).

## Araştırma hattı (ürünle karışmaz)

Sable Lab ayrı bir araştırma deposudur ([Edipcm-hash/sable-lab](https://github.com/Edipcm-hash/sable-lab));
üretim ürününün parçası değildir.
Bu hattın kuralları:

- "Eğitim/araştırma amaçlıdır; güvenli olduğu iddia edilmez" etiketi;
- gerçek sırlar bu tasarımlarla şifrelenmez;
- üretim Sable kodu bu hattan primitif almaz;
- bağımsız inceleme olmadan güvenlik iddiası yoktur.

## Ürün sınırları

- Yeni blok şifre, hash veya S-box'ı üretim ürününe almak.
- Testleri geçmeyi bağımsız denetim veya resmi doğrulama yerine koymak.
- Bağımsız incelemeden önce "üretimde güvenli" demek.
