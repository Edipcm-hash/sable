# Sable

[English](README.md) | **[Türkçe](README.tr.md)**

Sable, hibrit kuantum sonrası primitifler üzerine kurulu bir dosya şifreleme aracı ve
Rust kütüphanesidir. Dosyaları alıcılar için şifreler; istenirse konteyneri imzalayarak
alıcıların göndereni doğrulamasını sağlar. Bu, v1.9 doğrulama ve prototip sürümü (Speedy — Doğrulama ve Prototip Sürümü);
etiket `Format-Frozen, Unaudited`. v1.0 biçim ve API'leri dondurulmuş durumda;
sürüm dışarıdan test edilmedi ve bağımsız denetlenmedi.

> **Durum: v1.9, Format-Frozen, Unaudited (Speedy — Doğrulama ve Prototip Sürümü).**
> Biçim ve API'ler donduruldu; dış test veya bağımsız denetim yapılmadı. Üretim
> verileri veya gerçek sırlar için kullanmayın. Bkz. [Güvenlik politikası](SECURITY.md)
> ve [Tehdit modeli](docs/THREAT_MODEL.md).

## Özellikler

- **Hibrit anahtar kapsülleme:** X25519 + ML-KEM-768 (FIPS 203); HKDF-SHA-256 ile birleştirme.
- **Kimlik doğrulamalı şifreleme:** 64 KiB parçalı AES-256-GCM; başlık, parça sayacı ve
  son bayrağı AAD'de.
- **İsteğe bağlı gönderen imzası (v2):** Ed25519 (RFC 8032) + ML-DSA-65 (FIPS 204);
  iki imza da doğrulanır. İmza; başlık, alıcı girdileri ve tüm şifreli parçaları kapsar.
- **Birden fazla alıcı:** her alıcı için taze hibrit kapsülleme.
- **Teslim yardımcıları:** `sable doctor [--json]` sürüm, platform, geçici dizin ve
  parola dosyası izinlerini denetler; `sable quickstart` geçici bir klasörde imzalı
  şifrele → doğrula → çöz turu çalıştırır.
- **Yerel imzalayan güveni:** `sable trust add/list/check/remove` SHA-256 imzalayan
  parmak izlerini yerel bir TSV deposunda yönetir. `verify --trusted` ve
  `decrypt --trusted` imzalayanın parmak izinin depoda olmasını zorunlu kılar;
  `--from` açık anahtar pinleme olarak kalır.
- **Parola korumalı kimlik:** Argon2id + AES-256-GCM; şifreleme açık anahtarı
  (`.sdrpub`) ve imza açık anahtarı (`.sigpub`) ayrı dosyalardır.
- **Güvenli dosya işlemleri:** çözüm geçici dosyaya yazılır, yalnızca başarıda yayımlanır;
  mevcut çıktı `--force` verilmeden değiştirilmez.
- **Bellek hijyeni:** Sable'a ait sırlar, açıkça sahip olunan Argon2id çalışma blokları,
  AES/HMAC/HKDF/SHA-2 durumu ve x86/x86_64 GHASH/Polyval durumu için `zeroize`;
  HMAC/HKDF/GHASH/Polyval sıfırlaması crate'lerin `zeroize` özelliklerinden gelir,
  derleme zamanı `ZeroizeOnDrop` assert'leri yalnızca AES-256 ve SHA-256/SHA-512
  çekirdeklerini kapsar; `#![forbid(unsafe_code)]`; geçici
  düz metin, kimlik serileştirmesi, CEK/KEK, shared_x/shared_ml ve IKM için en iyi çaba
  düzeyinde `LockedBuffer`/`LockedKey`. Decrypt CLI'ı düz metni ara `BufWriter` kopyası
  olmadan doğrudan geçici çıktı dosyasına yazar. OS/allocator/derleyici/bağımlılık
  kopyaları ve uzun ömürlü anahtarlar için silinme garantisi yok; upstream aarch64
  PMULL GHASH/Polyval zeroize henüz yok. Maskeleme/DPA dayanıklılığı yok.
  ML-DSA-65 imzalama artık hedged (rastgeleleştirilmiş) imzalama kullanır — FIPS 204
  varsayılanı.
- **Betik dostu inceleme:** `sable inspect <dosya> --json` kararlı bir JSON başlık
  özeti yazar; `signature_verified` `null`'dur çünkü inspect imzayı doğrulamaz;
  doğrulanmış sonuç için `verify --json` veya `decrypt --json` kullanın.
- **Şifre çözmeden imza doğrulama:** `sable verify <dosya> [--from <sigpub>]` v2
  konteynerin Ed25519 + ML-DSA-65 imzasını parola veya alıcı anahtarı olmadan
  doğrular. Başlık, parça çerçeveleri ve footer'ı doğrular, imzalayan parmak izini
  yazdırır, imzasız v1 ile bozuk/kesik konteynerleri reddeder ve `--from` ile
  beklenen imzalayanı sabitleyebilir.
- **Makine okunur çıktılar:** `inspect --json`, `verify --json`, `identity --json`
  ve `decrypt --json` otomasyon için kararlı JSON üretir; `decrypt --json` başarıda
  yalnızca stdout'a
  `{"format_version":1|2, "signature_verified":true|false,
  "signer_fingerprint_hex":"hex"|null, "signer_pinned":true|false}` yazar;
  hatalar stderr'e yazılır, çıkış kodu sıfır
  olmaz ve başarı JSON'u basılmaz. İnsan okunur çıktı korunur.
  `inspect --json` içinde `signature_verified` `null`'dur (kontrol edilmedi); boolean
  `true` yalnızca `verify --json` / `decrypt --json` başarı çıktısında görünür.
- **Yerinde AEAD yolu:** parça şifreleme/çözme, yeniden kullanılan ciphertext
  tamponlarıyla yerinde AES-256-GCM kullanır. `examples/transform_bench.rs` bellek içi
  throughput probudur; sayıları gürültülü bir smoke ölçümüdür, benchmark garantisi değildir.

## Konteynere bakış

![Sable v2 konteyner düzeni: başlık, alıcı girdileri, şifreli parçalar ve imza footer'ı](docs/assets/sable-container-v2.tr.svg)

Bayt düzeyindeki şartname: [docs/FORMAT.md](docs/FORMAT.md).
Görsel v1.9 için günceldir; v2 tel biçimi değişmemiştir.

`sable inspect <dosya> --json`; `version`, `suite`, `chunk_size`, `file_id_hex`,
`recipients` (`recipient_id_hex` nesneleri), `signature_present` ve
`signature_verified` (`null`; inspect imzayı doğrulamaz) alanlarını yazar.
`signature_present` yalnızca başlık sürümünden gelir: footer kesik veya geçersiz olsa
bile v2 başlığında `true`'dur. İnsan okunur inspect çıktısı değişmedi.

`sable verify <dosya>`, v2 imzasını hiçbir şeyi şifreden çözmeden başlık, tüm parça
çerçeveleri ve footer'ın açık anahtar öneki üzerinden doğrular. `--from <sigpub>`
ayrıca imzalayanın bu anahtarla eşleşmesini zorunlu kılar. Doğrulama, gömülü anahtarın
konteyneri imzaladığını kanıtlar; anahtarın kime ait olduğunu kanıtlamaz. v1
konteynerler imzasızdır ve `verify` tarafından reddedilir. Geçerli bir imza, AEAD
etiketinin geçerli veya içeriğin çözülebilir olduğu anlamına gelmez; `verify`
yalnızca imza transcript'ini kontrol eder.

`sable verify <dosya> --json`, başarılı kontrolden sonra
`{"format_version": 2, "signature_verified": true, "signer_fingerprint_hex": "...",
"signer_pinned": false}` yazar. `sable identity <anahtar> --json` ise `kind`
(`recipient` veya `signer`), `fingerprint_hex`, `size_bytes` ve alıcı anahtarları için
`recipient_id_hex` yazar. JSON yalnızca başarıda basılır; insan okunur çıktı değişmedi.

## Derleme

Rust 1.87 veya üzeri gerekir. Bağımlılıklar `Cargo.lock` ile sabitlenmiştir.

```powershell
cargo build --release
target\release\sable.exe --version
```

Windows GNU araç zincirinde `scripts/build.ps1` yerel `dlltool` ve derleme yollarını
ayarlar: `.\scripts\build.ps1 build --release --offline`.

`Platform builds` iş akışı Linux x86_64 GNU, macOS native ve Windows MSVC paketlerini
derleyip duman testinden geçirir (`sable-build-*`). v1.9 bu paketleri Windows x86_64
GNU sürüm paketiyle birlikte yayınlar.

## Hızlı başlangıç

```powershell
# 1. Kimlik oluştur: alice.sdrk, alice.sdrpub ve alice.sigpub yazılır.
target\release\sable.exe keygen --out alice.sdrk

# 2. Açık anahtar parmak izlerini göster; güvenilir kanaldan karşılaştırın.
target\release\sable.exe identity alice.sdrpub
target\release\sable.exe identity alice.sigpub

# 3. Alıcı için imzasız v1 konteyner üret.
target\release\sable.exe encrypt belge.txt --to bob.sdrpub

# 4. İmzalı v2 konteyner üret. Sable alice.sdrk parolasını ister.
target\release\sable.exe encrypt belge.txt --to bob.sdrpub --sign alice.sdrk -o belge.imzali.sdr

# 5. Çöz ve belirli bir gönderen açık anahtarını zorunlu kıl.
target\release\sable.exe decrypt belge.imzali.sdr --key bob.sdrk --from alice.sigpub

# 6. Başlığı incele. İmzayı doğrulamaz ve içeriği çözmez.
target\release\sable.exe inspect belge.imzali.sdr
```

Otomasyon için `--passphrase-file <DOSYA>` parolayı `keygen`, `decrypt` ve
`encrypt --sign` komutlarında dosyadan okur (şifreleme tarafında yalnızca `--sign` ile
kullanılabilir). Sondaki satır sonları ve UTF-8 BOM kırpılır. Unix'te dosya izinleri
denetlenir, grup/diğer erişimi reddedilir; Windows'ta DACL denetimi yapılır
(Everyone/Authenticated Users/Users/Guests erişimi reddedilir). Parolayı komut satırı
argümanı olarak vermekten kaçının.

## Uyumluluk ve biçimler

- v2, hem v1 (imzasız) hem v2 (imzalı) konteynerleri okur. v1 kabul edilmeye devam eder.
- Yeni kimlikler v2'dir ve imza anahtarlarını içerir. v1 kimlik dosyaları açılabilir,
  ancak `--sign` ile kullanılamaz.
- `--from`, imzalayanı beklenen `.sigpub` ile eşleşen bir imzalı konteyner ister.
  `--from` verilmezse imza doğrulanır ve imzalayanın parmak izi yazılır; ancak bu
  anahtarın kime ait olduğu kanıtlanmaz.
- `decrypt --require-signature` imzasız v1 konteynerleri reddeder; `--from` ayrıca
  beklenen imzalayan anahtarını sabitler.
- Ayrıntılı tel biçimi: [docs/FORMAT.md](docs/FORMAT.md).

## Güvenlik notları

- Bu v1.9 doğrulama ve prototip sürümüdür. Bağımsız kriptografik veya güvenlik denetimi ya da dış test yoktur; fuzz
  hedefleri ve keşifsel zamanlama probları vardır ancak kapsamlı fuzzing kampanyası,
  yan kanal denetimi ve resmi FIPS/ACVP doğrulaması yoktur.
- **Gönderen imzası isteğe bağlıdır.** `--sign` kullanılmazsa alıcının açık anahtarını
  bilen herkes geçerli bir imzasız konteyner üretebilir. Gönderen güvencesi
  gerektiğinde `--from` kullanın veya `.sigpub` parmak izini güvenilir kanaldan doğrulayın.
- Gömülü imza anahtarı yalnızca o anahtarın sahipliğini gösterir; bir kimliğin kime ait
  olduğunu kanıtlamaz. Sable PKI, anahtar iptali, rotasyonu veya imza tazeliği/tekrar
  koruması sağlamaz.
- `ml-kem 0.3.8` ve `ml-dsa 0.1.3`, README'lerine göre bağımsız denetimden geçmemiş
  RustCrypto uygulamalarıdır. Ayrıca `ed25519-dalek 3.0.0` ve `x25519-dalek 3.0.0`
  kullanılır (ikisi de yamalı `curve25519-dalek 5.1.0` üzerinde).
- Meta veriler (dosya boyutu, alıcı sayısı ve alıcı kimlikleri) gizlenmez. İleriye
  dönük gizlilik, *garantili* bellek kilitleme (yalnızca en iyi çaba düzeyinde
  `LockedBuffer`/`LockedKey`) ve HSM/TPM desteği yoktur. Windows ACL sertleştirmesi
  kısmidir: `--passphrase-file` DACL denetimi ve `.sdrk`/geçici dosya kısıtlaması
  vardır; tam HSM/TPM/anahtar-gizleme düzeyinde sertleştirme hâlâ yoktur.
- Tel/kimlik biçimleri, CLI komutları ve JSON sözleşmesi v1.0'da dondurulmuştur; değişiklik
  yeni bir major sürüm gerektirir. "Format-Frozen" bir uyumluluk hedefidir; güvenlik veya
  üretime hazırlık iddiası değildir.

## Testler

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

v1.9 ağacında **Windows'ta 67, Unix'te 69 üretim testi** vardır (üç Unix'e
özel izin testi): birim, uçtan uca, imzalı konteyner, CLI, doküman,
deterministik sağlamlık, deterministik konteyner bilinen-cevap testleri (3 altın özet),
resmi NIST ACVP vektör testleri (ML-KEM-768/ML-DSA-65 için 115 vaka), bağımsız ilkel
vektörleri (RFC 5869 HKDF-SHA-256, RFC 7748 X25519, RFC 8032 Ed25519, RFC 9106
Argon2id, NIST AES-256-GCM; [`tests/primitive_vectors.rs`](tests/primitive_vectors.rs)),
kesim matrisi ([`tests/truncation_matrix.rs`](tests/truncation_matrix.rs)) ve
parametre/koruma sınırları ([`tests/guards.rs`](tests/guards.rs)). Test Me
smoke **86 kontrol** ekler. Ayrı
[Sable Lab](https://github.com/Edipcm-hash/sable-lab) `sl128`
araştırma crate'inde 19 test vardır ve kendi CI'ı vardır. Fuzz hedefleri
`inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations`,
`valid_structural`; [`fuzz/`](fuzz/README.tr.md) altında,
genel CI yapılandırması
[`.github/workflows/ci.yml`](.github/workflows/ci.yml), çoklu-OS fuzz workflow'u
(Ubuntu/macOS/Windows, `fuzz/corpus_seed/` içindeki commit'li corpus'tan beslenen yedi
hedef, haftalık varsayılan 180 s/hedef)
[`.github/workflows/fuzz.yml`](.github/workflows/fuzz.yml) altındadır.
CI ayrıca göstergesel `timing-probes` işini (altı dudect probu, her biri 300 sn,
continue-on-error), `reproducible-windows` işini (windows-latest, GNU hedefi, GNU-host
Rust 1.100.0 sabitli; iki hosted derleme bayt-özdeş, run `52094140380`; önceki farklar
varsayılan MSVC-host toolchain'in windows-gnu hedefinde PE zaman damgası ve PDB GUID
üretmesinden geliyordu) ve `osv-scan` işini
(google/osv-scanner-action, depo kökü
taraması) çalıştırır.
Test işi ayrıca yerel bağlantı, sürüm, Test Me sayısı ve destek tablosu tutarlılığı
için `scripts/check_docs.py` çalıştırır.

ACVP vektörleri resmi NIST ACVP-Server internal projection verilerinden filtrelenmiştir;
kaynak ve özetler [`tests/vectors/README.tr.md`](tests/vectors/README.tr.md) dosyasındadır.
Testlerin veya ACVP vektörlerinin geçmesi güvenlik kanıtı ya da FIPS sertifikası değildir.

Cargo metadata'sından CycloneDX 1.5 SBOM'u üretilir:
`python scripts/generate_sbom.py --output sbom.cdx.json`. Anlık görüntü
[`sbom.cdx.json`](sbom.cdx.json) olarak depodadır; CI bunu yeniden üretip yapı
çıktısı olarak yükler.

[`deny.toml`](deny.toml), `cargo deny check` için bağımlılık politikasıdır: RustSec
uyarıları, lisans izin listesi, yinelenen/joker sürüm yasakları ve kayıt/git kaynak
kısıtları. CI bunu ayrı bir `deny` işi olarak çalıştırır.

`python scripts/check_reproducible.py` release ikilisini ayrı hedef dizinlerinde
`--remap-path-prefix` ve `SOURCE_DATE_EPOCH=0` ile iki kez derleyip SHA-256'yı
karşılaştırır. CI bunu ayrı bir `reproducible` işi olarak çalıştırır. Bu, kontrollü
aynı makine/araç zinciri kontrolüdür; ortamlar arası garanti değildir.
v1.9 kontrollü kontrolü `f648236a…` (1.605.632 bayt) üretti; tam hash ve kapsam
için v1.9 sürüm notlarına bakın.

Altı keşifsel DudeCT zamanlama probu [`examples/timing_probe.rs`](examples/timing_probe.rs)
içindedir; vB-0.7 AES-256-GCM etiket doğrulama ve Ed25519 doğrulama problarını, v1.1
ise AES anahtar-biti ve HKDF IKM-biti problarını ekledi.
v0.5 sürüm notları tek bir yerel çalıştırmanın başlangıç değerlerini kaydeder; vB-0.7
gözlemleri ve çekinceleri [docs/SIDE_CHANNEL.md](docs/SIDE_CHANNEL.md) içindedir. Bunlar
bir sabit zamanlılık kanıtı veya yan kanal denetimi değildir.

## Belgeler

- [Mimari](docs/ARCHITECTURE.md)
- [Tel biçimi](docs/FORMAT.md)
- [Tehdit modeli](docs/THREAT_MODEL.md)
- [Anahtar yönetimi ve operasyon](docs/KEY_MANAGEMENT.md)
- [GUI prototipi](docs/GUI_PROTOTYPE.md) — Tkinter prototipi, denetlenmedi
- [Yol haritası](docs/ROADMAP.md)
- [Yol haritası kapanışı (v1.3–v1.9)](docs/ROADMAP_NEXT.md)
- [Test Me — test etme ve değerlendirme yol haritası](docs/TEST_ME.md)
- [v1.0 Stable Untested yol haritası](docs/ROADMAP_v1.0_STABLE_UNTESTED.md)
- [Sürüm süreci ve checksum'lar](docs/RELEASE_PROCESS.md)
- [vB-0.9 sürüm adayı kontrol listesi](docs/RELEASE_CHECKLIST.md)
- [v1.0 sürüm kontrol listesi ve giriş kapısı](docs/V1_RELEASE_CHECKLIST.md)
- [v1.0 performans ve bellek notları](docs/research/v1.0-performance-notes.md)
- [Birlikte çalışabilirlik karar notu](docs/INTEROP.md)
- [Gösterge niteliğinde benchmark](docs/BENCHMARK.md)
- [v3 karar kaydı](docs/V3_DECISION.md)
- [Katkılar ve teşekkür](CREDITS.md)
- [SMT / biçimsel çerçeveleme kontrolleri](formal/README.tr.md)
- [Fuzz hedefleri](fuzz/README.tr.md)
- [Yan kanal probları](docs/SIDE_CHANNEL.md)
- [CLI JSON sözleşmesi](docs/JSON_CONTRACT.md)
- [Betik dizini](scripts/README.tr.md)
- [Uyumluluk matrisi](docs/COMPATIBILITY.md)
- [Güvenlik politikası](SECURITY.md)
- [Destek](SUPPORT.tr.md)
- [Katkı rehberi](CONTRIBUTING.tr.md)
- [Değişiklik günlüğü](CHANGELOG.md) ve sürüm notları: [v1.9 Format-Frozen, Unaudited (Speedy — Doğrulama ve Prototip Sürümü)](release-notes/RELEASE_NOTES_v1.9.md), [v1.8 Format-Frozen, Unaudited (Kid Flash — Bağımlılık Geçişi)](release-notes/RELEASE_NOTES_v1.8.md), [v1.7 Format-Frozen, Unaudited (Aqualad — Bakım Sürümü)](release-notes/RELEASE_NOTES_v1.7.md), [v1.6 Format-Frozen, Unaudited (Beast Boy — Karar Sürümü)](release-notes/RELEASE_NOTES_v1.6.md), [v1.5 Format-Frozen, Unaudited (Cyborg)](release-notes/RELEASE_NOTES_v1.5.md), [v1.4 Format-Frozen, Unaudited (Starfire)](release-notes/RELEASE_NOTES_v1.4.md), [v1.3 Format-Frozen, Unaudited (Raven)](release-notes/RELEASE_NOTES_v1.3.md), [v1.2 Format-Frozen, Unaudited (Buttercup — Güvenlik Güncellemesi)](release-notes/RELEASE_NOTES_v1.2.md), [v1.1 Stable Untested (Blossom)](release-notes/RELEASE_NOTES_v1.1.md), [v1.0 Stable Untested (Robin)](release-notes/RELEASE_NOTES_v1.0.md), [vB-0.9 Beta (Johnny Bravo)](release-notes/RELEASE_NOTES_vB-0.9-beta.md), [vB-0.8 Beta (Edd)](release-notes/RELEASE_NOTES_vB-0.8-beta.md), [vB-0.7 Beta (Ed)](release-notes/RELEASE_NOTES_vB-0.7-beta.md), [vB-0.6 Beta (Bloo)](release-notes/RELEASE_NOTES_vB-0.6-beta.md), [vB-0.5 Beta (Courage)](release-notes/RELEASE_NOTES_vB-0.5-beta.md), [vB-0.4 Beta (Benson)](release-notes/RELEASE_NOTES_vB-0.4-beta.md), [vB-0.3 Beta (Darwin Watterson)](release-notes/RELEASE_NOTES_vB-0.3-beta.md), [vB-0.2 Beta (Rigby)](release-notes/RELEASE_NOTES_vB-0.2-beta.md), [vB-0.1 Beta (Mordecai)](release-notes/RELEASE_NOTES_vB-0.1-beta.md), [v0.9.0-alpha.1 (Bubbles)](release-notes/RELEASE_NOTES_v0.9.0-alpha.1.md), [v0.8.0-alpha.1 (Jake the Dog)](release-notes/RELEASE_NOTES_v0.8.0-alpha.1.md), [v0.7.0-alpha.1 (Steven Universe)](release-notes/RELEASE_NOTES_v0.7.0-alpha.1.md), [v0.6.0-alpha.1 (Ben Tennyson)](release-notes/RELEASE_NOTES_v0.6.0-alpha.1.md), [v0.5.0-alpha.1 (Garnet)](release-notes/RELEASE_NOTES_v0.5.0-alpha.1.md), [v0.4.0-alpha.1 (Gumball Watterson)](release-notes/RELEASE_NOTES_v0.4.0-alpha.1.md), [v0.3.0-alpha.1 (Dexter)](release-notes/RELEASE_NOTES_v0.3.0-alpha.1.md), [v0.2.0-alpha.1 (Samurai Jack)](release-notes/RELEASE_NOTES_v0.2.0-alpha.1.md), [v0.1.0-alpha.1 (Finn the Human)](release-notes/RELEASE_NOTES_v0.1.0-alpha.1.md) — [tüm sürüm notları](release-notes/README.md)
- [Sable Lab](https://github.com/Edipcm-hash/sable-lab/blob/main/README.md) — deneysel kriptografi araştırması; üretim Sable'dan ayrıdır ve onun tarafından kullanılmaz.

Sable Lab, şifreleme ürününün parçası olmayan bağımsız bir araştırma deposudur.
Güvenlik iddiası taşımayan deneysel SL-128 blok şifresini, kendi CI'ını ve sürüm
notlarını içerir. Her belgenin İngilizce ve Türkçe karşılığı vardır; sayfa başındaki
dil bağlantısını kullanın.

## Test Me

Sable'ı denemek veya değerlendirmek ister misiniz? [Test Me yol haritası](docs/TEST_ME.md)
ve black-box smoke betiğiyle başlayın:

```powershell
cargo build --release --locked --offline
python scripts/test_me.py --binary target/release/sable.exe
```

Geçici bir klasörde sentetik kimlikler/dosyalar üretir ve **Test Me v10** smoke ile 86 kontrol
yapar (tam JSON alan kümeleri ve hata çıktısı biçimi dahil). Bu bir
duman testidir, denetim değildir; yalnızca sentetik veya vazgeçilebilir veri kullanın,
gerçek sırlar asla. [v1.0 Stable Untested yol haritası](docs/ROADMAP_v1.0_STABLE_UNTESTED.md)
v1.0 giriş kapısını ve v1.0 sonrası yolu anlatır.

## Test özeti

![Sable v1.9 test özeti: 67/69 Rust testi, 86 Test Me v10 kontrolü, 115 ACVP vakası, 19/19 Lab testi](docs/assets/test-summary-v1.9.tr.png)

![Sable v1.9 fuzz haritası: yedi libFuzzer hedefi](docs/assets/fuzz-targets-v1.9.tr.png)

Bunlar v1.9 mühendislik anlık görüntüleridir; güvenlik kanıtı veya bağımsız denetim
değildir. Kaynaklar: [v1.9 sürüm notları](release-notes/RELEASE_NOTES_v1.9.md),
[v3 karar kaydı](docs/V3_DECISION.md) ve [Test Me yol haritası](docs/TEST_ME.md).

## Sürüm adları

| Sürüm | Takma ad |
|---|---|
| v0.1.0-alpha.1 | Finn the Human |
| v0.2.0-alpha.1 | Samurai Jack |
| v0.3.0-alpha.1 | Dexter |
| v0.4.0-alpha.1 | Gumball Watterson |
| v0.5.0-alpha.1 | Garnet |
| v0.6.0-alpha.1 | Ben Tennyson |
| v0.7.0-alpha.1 | Steven Universe |
| v0.8.0-alpha.1 | Jake the Dog |
| v0.9.0-alpha.1 | Bubbles |
| vB-0.1 Beta | Mordecai |
| vB-0.2 Beta | Rigby |
| vB-0.3 Beta | Darwin Watterson |
| vB-0.4 Beta | Benson |
| vB-0.5 Beta | Courage |
| vB-0.6 Beta | Bloo |
| vB-0.7 Beta | Ed |
| vB-0.8 Beta | Edd |
| vB-0.9 Beta | Johnny Bravo |
| v1.0 Stable Untested | Robin (retroactive) |
| v1.1 Stable Untested | Blossom |
| v1.2 Format-Frozen, Unaudited | Buttercup — Security Update |
| v1.3 Format-Frozen, Unaudited | Raven |
| v1.4 Format-Frozen, Unaudited | Starfire |
| v1.5 Format-Frozen, Unaudited | Cyborg |
| v1.6 Format-Frozen, Unaudited | Beast Boy — Karar Sürümü |
| v1.7 Format-Frozen, Unaudited | Aqualad — Bakım Sürümü |
| v1.8 Format-Frozen, Unaudited | Kid Flash — Bağımlılık Geçişi |
| v1.9 Format-Frozen, Unaudited | Speedy — Doğrulama ve Prototip Sürümü |

Sürüm takma adları hayranlar tarafından seçilmiş Cartoon Network karakteri adlarıdır.
Cartoon Network veya Warner Bros. Discovery ile bir bağlantı ya da onay ima edilmez.

## Depo yapısı

```text
src/                  Sable kütüphanesi: konteyner, kimlik, imza, hatalar, dışa aktarımlar
src/main.rs           komut satırı arayüzü
tests/                uçtan uca, imzalı konteyner ve CLI testleri
docs/                 mimari, tel biçimi, tehdit modeli, yol haritaları, Test Me rehberi
release-notes/        tüm iki dilli sürüm notları ve indeksi
scripts/              Windows GNU derleme yardımcısı, Test Me smoke, SBOM + tekrarlanabilirlik denetleyicisi
fuzz/                 güvenilmeyen girdiler için libFuzzer hedefleri
sbom.cdx.json         CycloneDX 1.5 SBOM anlık görüntüsü
deny.toml             cargo-deny bağımlılık politikası
examples/             keşifsel zamanlama probu
```

## Lisans

Sable **MIT OR Apache-2.0** çift lisansıyla lisanslanmıştır; Copyright (c) 2026 Sable
katkıcıları. Bkz. [LICENSE-MIT](LICENSE-MIT) ve [LICENSE-APACHE](LICENSE-APACHE).
`Cargo.toml` içinde `publish = false` kalır (crates.io'ya yayınlanmaz); lisans kaynak
kullanımı için geçerlidir.
