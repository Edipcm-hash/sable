# Sable

**Sable** — kuantum sonrası çağ için hibrit dosya şifreleme aracı — **v0.2.0-alpha.1 ALPHA**.

> **DURUM: ALPHA — bağımsız denetimden geçmedi — üretimde gerçek sırlar için kullanmayın.**
> Bu sürüm bir mühendislik iskeleti, araştırma prototipi ve öğrenme projesidir. Ayrıntılı
> kapsam ve sınırlar için [tehdit modeli](docs/THREAT_MODEL.md) ile
> [yol haritası](docs/ROADMAP.md) belgelerine bakın. Alpha sürümünün ayrıntılı notları:
> [RELEASE_NOTES_v0.2.0-alpha.1.md](RELEASE_NOTES_v0.2.0-alpha.1.md).

Kısa, İngilizce adı "samur"dan gelen Sable; kendi kriptografik primitifini icat etmez.
Standart primitiflerin olgun Rust kriptografi kütüphanelerindeki uygulamalarını birleştirir;
kendi yazdığımız kısım **dosya biçimi, anahtar yönetimi, akış katmanı ve komut satırıdır**.
Ad kararının gerekçesi: [ADR-0001](docs/adr/0001-urun-adi.md).

## Ne yapıyor?

| Katman | Seçim | Kaynak / standart |
|---|---|---|
| Anahtar kapsülleme | **X25519 + ML-KEM-768** hibrit KEM | FIPS 203 ML-KEM; X25519 RFC 7748 |
| Anahtar türetme | **HKDF-SHA-256** | RFC 5869 |
| İçerik şifreleme | **AES-256-GCM** (AEAD), 64 KiB parçalı akış | NIST SP 800-38D |
| Gönderen imzası (isteğe bağlı, v2) | **Ed25519 + ML-DSA-65** hibrit imza | RFC 8032, FIPS 204 |
| Kimlik dosyası | **Argon2id + AES-256-GCM** | RFC 9106 |
| Rastgelelik | İşletim sistemi CSPRNG'si (`OsRng` / `getrandom`) | — |

Bir dosya için rastgele 256 bitlik içerik anahtarı (CEK) üretilir. CEK her alıcı için
taze bir hibrit KEM işlemiyle türetilen anahtarla sarılır. Dosya gövdesi 64 KiB'lik
parçalar hâlinde AES-256-GCM ile şifrelenir; başlık tamamı ve parça sayacı/son-parça
bayrağı AAD'ye bağlanır. Böylece başlık değiştirilemez, parçalar yeniden sıralanamaz,
tekrarlanamaz veya dosya kesilemez.

Özellikler:

- Çok alıcılı şifreleme (her alıcı ayrı hibrit KEM sarması; `--to` tekrarlanabilir)
- **İsteğe bağlı gönderen imzası** (v2 konteyner): `--sign` ile Ed25519 + ML-DSA-65
  hibrit imza; alıcı `--from <alice.sigpub>` ile beklenen gönderenin açık anahtarını
  sabitleyebilir. İmzasız v1 konteynerler okunmaya devam eder.
- Büyük dosyalarda 64 KiB tamponla akış (dosyayı belleğe tamamen almaz)
- Parola korumalı kimlik dosyası (`.sdrk`), taşınabilir şifreleme açık anahtarı
  (`.sdrpub`) ve gönderen imza açık anahtarı (`.sigpub`). Yeni kimlikler v2'dir;
  v1 kimlik dosyaları okunabilir ancak imzalama anahtarı içermez.
- Şifre çözmede geçici dosya + yeniden adlandırma: bozuk/yanlış anahtarda çıktı dosyası
  oluşmaz. `--force` ile mevcut çıktı önce kaldırıldığından bu yolda kısa bir arada
  dosya bulunmayabilir (tam atomik değildir)
- Mevcut dosyanın üzerine yazmama varsayılanı; açık `--force` gerekir
- Gizli malzeme için `zeroize`; bellek güvenli Rust (`#![forbid(unsafe_code)]`)

## Hızlı başlangıç

### Gereksinimler

- Rust (edition 2021; bu depoda 1.100 ile test edildi)
- Çevrimdışı derleme için bağımlılıklar cargo önbelleğinde mevcut olmalı
  (`Cargo.lock` depoda pinlidir)

Normal bir Rust kurulumunda:

```powershell
cargo build --release --offline
target\release\sable.exe --help
```

### Bu geliştirme ortamında derleme

Bu makinede Rust, `x86_64-pc-windows-gnu` hedefiyle kurulu ve MSVC/MinGW GCC PATH'te
yok. Depodaki [`.cargo/config.toml`](.cargo/config.toml) bu hedef için Rust'ın kendi
`rust-lld` bağlayıcısını seçer. Ayrıca `raw-dylib` içe aktarma kütüphaneleri için
`dlltool` gerekir; yardımcı betik Android NDK'daki LLVM `llvm-dlltool.exe` dosyasını
`.tools\bin\dlltool.exe` olarak kopyalar (`.tools/` .gitignore'dadır):

```powershell
.\scripts\build.ps1                      # cargo build --offline
.\scripts\build.ps1 test --offline       # testler
.\scripts\build.ps1 build --release --offline
```

Alternatif olarak PATH'e bir `dlltool.exe` (ör. LLVM dlltool) ve gerekli DLL klasörünü
kendiniz ekleyebilirsiniz. Bu not yalnızca bu Windows-gnu ortamı içindir; Linux/macOS'ta
standart `cargo build` yeterlidir.

### Kullanım

```powershell
# 1) Kimlik üret: alice.sdrk (gizli), alice.sdrpub (şifreleme açık), alice.sigpub (imza açık)
target\debug\sable.exe keygen --out alice.sdrk

# 2) Açık anahtarın parmak izini gör ve güvenilir kanaldan doğrula
target\debug\sable.exe identity alice.sdrpub

# 3) Dosyayı şifrele (varsayılan çıktı: belge.txt.sdr)
target\debug\sable.exe encrypt belge.txt --to alice.sdrpub

# 4) Çöz (varsayılan çıktı: belge.txt; varsa --force gerekir)
target\debug\sable.exe decrypt belge.txt.sdr --key alice.sdrk

# 5) Parola gerektirmeyen başlık özeti
target\debug\sable.exe inspect belge.txt.sdr

# 6) İmzalı (v2) konteyner: gizli anahtar parolayla açılır, imza parmak izi yazdırılır
target\debug\sable.exe encrypt belge.txt --to bob.sdrpub --sign alice.sdrk -o belge.imzali.sdr
target\debug\sable.exe decrypt belge.imzali.sdr --key bob.sdrk --from alice.sigpub

# Çok alıcılı ve farklı çıktı adıyla
target\debug\sable.exe encrypt belge.txt --to alice.sdrpub --to bob.sdrpub -o belge.sdr
```

Otomasyon/test için `--passphrase-file <DOSYA>` parolayı dosyadan okur (sondaki satır
sonu karakterleri atılır). Parola dosyasını güvenli tutun; süreç argümanı olarak parola
vermekten kaçının. Etkileşimli kullanımda parola uç birimden gizli okunur.

Örnek çıktı (kimlik oluşturma; parmak izi değerleri her kimlikte farklıdır):

```text
Kimlik oluşturuldu.
  Gizli anahtar : alice.sdrk
  Açık anahtar  : alice.sdrpub
  İmza açık anahtarı: alice.sigpub
  Alıcı kimliği : 550b87189b116a868151843d095a5966
  Parmak izi    : c661845521fbfce37c4cef7763a3124cc449fd5277dee358bd309a6c8010420d
```

## Testler

```powershell
.\scripts\build.ps1 test --offline
```

Bu sürümde **24 test** çalışır: 7 birim testi (kimlik, parola sarması, açık anahtar
kodlaması, Ed25519 + ML-DSA-65 imza), 9 uçtan uca entegrasyon testi (64 KiB parça
sınırları, boş dosya, çok alıcı, başlık/gövde bozulması, kesme, ekleme, parça
değiştirme, yanlış kimlik), 3 imzalı konteyner entegrasyon testi (imzalı tur, sınır
boyutları, bozulma/kesme reddi), 4 CLI süreç testi ve 1 doküman testi. Testlerin tümü
bu sürümde geçer.

Testlerin kapsamadığı şeyler: resmi FIPS/ACVP vektörleriyle uyumluluk testi, fuzzing,
zamanlama yan kanal ölçümü, bağımsız güvenlik incelemesi. Bunlar yol haritasındadır ve
"yeşil testler güvenli demek değildir".

## Bilinen sınırlar (v0.2.0-alpha.1)

- **Gönderen imzası isteğe bağlıdır.** `--sign` olmadan üretilen v1 konteynerler
  imzasızdır; alıcı açık anahtarını bilen herkes böyle bir konteyner üretebilir.
  `--sign` ile v2 imzalı konteyner üretilir. Alıcı, gönderenin `.sigpub` dosyasını
  güvenilir bir kanaldan alıp `--from alice.sigpub` ile sabitlemelidir; aksi hâlde
  imza "bir anahtarın imzaladığını" kanıtlar ama o anahtarın kime ait olduğunu
  kanıtlamaz. İmza doğrulaması `ml-dsa 0.1.3` bağımlılığına dayanır; bu kütüphane
  bağımsız denetimden geçmemiştir. ALPHA uyarısı geçerlidir.
- **Meta veri gizliliği yok.** Dosya boyutu (parça sayısı), dosya kimliği, alıcı sayısı
  ve alıcı kimlikleri başlıkta açıktır. Özgün dosya adı konteynerde saklanmaz.
- **İleriye dönük gizlilik yok (uzun vadeli anahtar sapmasına karşı).** Alıcının gizli
  anahtarı sonradan ele geçirilirse, geçmişte ele geçirilmiş konteynerler de açılabilir.
  Hibrit KEM, kuantum sonrası gizliliği hedefler; uç nokta güvenliği veya ileriye dönük
  gizlilik sağlamaz.
- **Kütüphane güveni.** `ml-kem 0.2.3` (RustCrypto) README'si kütüphanenin bağımsız
  denetimden geçmediğini belirtir. Kullandığımız diğer kütüphaneler için de bu depo
  tarafından denetim yapılmamıştır. Birleştirme kurgumuz (HKDF girdi sırası, AAD düzeni,
  v1 biçimi) bağımsız kriptografik inceleme görmedi.
- **Parola / anahtar dosyası.** Varsayılan Argon2id 19 MiB, t=2, p=1'dir; zayıf parola
  çevrimdışı tahminle kırılabilir. Anahtar HSM/TPM'de değil dosyadadır; Windows ACL
  sıkılaştırması bu sürümde yoktur. Gizli anahtar yedeğiniz yoksa veri kaybı kalıcıdır.
- **Uç noktaya güven.** Çalışan makinede zararlı yazılım, tuş kaydedici, bellek dump'ı
  veya düz metnin bulunduğu geçici alanlar bu tasarımın kapsamı dışındadır.
- **Biçim kararlılığı.** v1/v2 biçimleri 1.0 öncesine kadar geriye uyumluluğu garanti
  etmez; deneme amaçlıdır. v0.1 ile üretilmiş v1 konteynerler ve v1 kimlik dosyaları
  v0.2 tarafından okunabilir; v1 kimlikler imzalama anahtarı içermez.
- **Kuantum iddiası koşulludur.** Dayanıklılık ML-KEM-768'in güvenliğine ve hibrit
  birleştiricinin doğruluğuna bağlıdır. X25519 tek başına kuantum sonrası güvenlik
  sağlamaz; hibrit yapı en az bir bileşen sağlam kaldığı sürece korur.
- **Kendi primitifinizi tasarlamayın.** Bu depo AES/ML-KEM taklidi veya yeni S-box
  içermez. Özgün primitif çalışmaları ayrı bir "araştırma" hattında yürütülmelidir;
  ürün koduna karışmamalıdır.

Ayrıntılı tehdit analizi: [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md).

## Dokümanlar

- [Mimari ve tasarım kararları](docs/ARCHITECTURE.md)
- [Tel biçimi (v1/v2)](docs/FORMAT.md)
- [Tehdit modeli](docs/THREAT_MODEL.md)
- [Yol haritası](docs/ROADMAP.md)
- [ADR-0001 — Ürün adı: Sable](docs/adr/0001-urun-adi.md)
- [ADR-0002 — v0.1 MVP kapsamı](docs/adr/0002-mvp-kapsam.md)
- [Güvenlik politikası](SECURITY.md)
- [Değişiklik günlüğü](CHANGELOG.md)

## Depo yapısı

```text
Cargo.toml, Cargo.lock       pinli bağımlılıklar
src/lib.rs                   kütüphane kökü
src/identity.rs              kimlik, açık anahtar kodlaması, .sdrk sarması
src/container.rs             hibrit KEM + akışlı AES-256-GCM konteyner
src/signing.rs               Ed25519 + ML-DSA-65 hibrit gönderen imzası
src/error.rs                 genel hata türleri
src/main.rs                  sable CLI
tests/signing.rs             v2 imzalı konteyner testleri
tests/roundtrip.rs           uçtan uca + bozulma testleri
tests/cli.rs                 gerçek ikiliyle CLI testleri
docs/                        tasarım, biçim, tehdit modeli, ADR'ler, yol haritası
```

## Araştırma hattı (üretim dışı)

[`lab/`](lab/README.md) altında **Sable Lab** adlı ayrı bir araştırma/öğrenme hattı
bulunur. Burada yeni tasarlanmış deneysel primitifler (ilk çalışma: SL-128 v0.2, 128-bit
blok / 256-bit anahtar, ARX + Tip-2 GFN) incelenir. Bu hat **üretim dışıdır**, hiçbir
güvenlik iddiası taşımaz ve üretimdeki Sable bu koddan bağımsızdır; gerçek verilerin
korunmasında kullanılmaz. Ayrıntılar: [lab/README.md](lab/README.md).

## Lisans

Bu sürüm için lisans henüz belirlenmedi (`Cargo.toml` içinde `publish = false`).
Kamuya açık dağıtım öncesi lisans ve marka kontrolü yapılmalıdır.
