# Sable v0.6.0-alpha.1 (Ben Tennyson) — ALPHA sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v0.6.0-alpha.1.en.md)

**Tarih:** 20 Aralık 2026
**Etiket:** `v0.6.0-alpha.1`
**Durum:** **ALPHA — bağımsız denetim yok, üretimde kullanmayın.**

v0.6, tel biçimini, kimlik biçimini veya CLI'yi değiştirmez. Bu sürüm **kontrollü
tekrarlanabilir derleme doğrulaması** ve **kimlik başlığı için fuzz kapsamı** ekler.

## 1. Tekrarlanabilir release kontrolü

- `scripts/check_reproducible.py` release ikilisini iki ayrı hedef dizininde
  (`target/repro-a`, `target/repro-b`) baştan derler.
- `RUSTFLAGS` içine `--remap-path-prefix=<repo>=/sable` eklenir ve
  `SOURCE_DATE_EPOCH=0` ayarlanır; böylece checkout yolu ve zaman damgası binary'ye
  bağımsız olarak gömülmez.
- İki binary'nin SHA-256 özeti ve boyutu karşılaştırılır; farklıysa betik hata verir.
- CI'da ayrı `reproducible` işi vardır (Ubuntu): `python3
  scripts/check_reproducible.py`.
- Yerel Windows x64 GNU çalıştırmasında iki release derlemesi bayt-özdeş çıktı
  (1.347.072 bayt).

Bu **kontrollü** bir aynı makine/araç zinciri kontrolüdür. Farklı işletim sistemleri,
derleyiciler, kütüphaneler veya ortam değişkenleri arasında bayt-özdeşlik garanti
edilmez; bağımsız bir yeniden üretim veya imzalı sürüm değildir.

## 2. Kimlik başlığı fuzz kapsamı

- Yeni public API: `sable::identity::inspect_identity_header(&[u8])`. En az 50 baytlık
  ham `.sdrk` başlığından sihir, sürüm, KDF/AEAD kimliği ve Argon2id parametrelerini
  parola olmadan doğrular; fazladan baytları yok sayar. Şifreli sırrı veya AEAD
  etiketini açmaz.
- `inspect_identity_file` dosyayı okuyup bu ayrıştırıcıyı kullanır.
- Yeni libFuzzer hedefi: `fuzz/fuzz_targets/identity.rs`.
- Yeni parser için doğrudan birim testi: kısa girdi, fazladan baytlar, geçersiz
  sihir/sürüm/KDF/AEAD ve güvenli aralık dışı parametreler.
- `fuzz.yml` smoke işi artık `inspect`, `decrypt`, `public_keys`, `identity`
  hedeflerini çalıştırır.
- Fuzz README'leri (İngilizce/Türkçe) yeni hedefle güncellendi.

Fuzz hedefinin eklenmesi kapsamlı bir fuzzing kampanyası veya bağımsız denetim
anlamına gelmez. Windows GNU yerel ortamında `cargo check --manifest-path
fuzz/Cargo.toml --bins` başarılıdır; libFuzzer smoke çalıştırması GitHub Actions
Ubuntu üzerinde yapılır.

## 3. Test ve doğrulama durumu

| Kontrol | Sonuç |
|---|---|
| Üretim testleri | **Windows'ta 35, Unix'te 36** (11 birim; yeni başlık parser testi dahil) |
| ACVP vektörleri | **115 vaka** (ML-KEM-768 60, ML-DSA-65 55) |
| Sable Lab testleri | **14/14** |
| Clippy (`-D warnings`) / fmt | temiz |
| `cargo deny check` | advisories, bans, licenses, sources — geçti |
| `scripts/check_reproducible.py` | iki release derlemesi bayt-özdeş (yerel Windows) |
| GitHub CI | test, audit, deny ve reproducible işleri |
| Bağımsız doğrulama | [independent-verification-v0.6.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.6.md) |

Bağımsız doğrulama raporu yayından önce eklenmiştir. Testlerin, ACVP
vektörlerinin, `cargo deny` sonucunun veya tekrarlanabilirlik kontrolünün geçmesi
güvenlik kanıtı değildir.

## 4. Uyumluluk ve bağımlılıklar

- Tel biçimi, kimlik biçimi, kriptografik yapı ve CLI v0.5.0-alpha.1 ile aynıdır.
- Yeni normal veya dev bağımlılığı yoktur; SBOM kök sürümü `0.6.0-alpha.1` olur
  (CycloneDX 1.5, 139 bileşen, 140 bağımlılık düğümü).
- Yeni public API: `sable::identity::inspect_identity_header`. Mevcut
  `inspect_identity_file` davranışı korunur; kısa dosyalar için okuma hatası yine
  `read_exact` aşamasında oluşur.
- CI'a ayrı `reproducible` işi eklendi; test, audit, deny ve SBOM drift adımları korunur.
- Fuzz crate'ine `identity` ikilisi eklendi.

## 5. Bilinen sınırlar

- **ALPHA; bağımsız denetim yok.**
- Tekrarlanabilirlik yalnızca kontrollü aynı ortamda doğrulandı; ortamlar arası
  garanti, imzalı sürüm veya bağımsız yeniden üretim yoktur.
- Kapsamlı yan kanal ölçümü, maskeleme incelemesi ve bağımsız değerlendirme yoktur;
  `examples/timing_probe.rs` keşifseldir.
- Bellek kilitleme yalnızca kısa ömürlü tamponlarla sınırlıdır ve en iyi çaba
  düzeyindedir; Windows ACL/DPAPI/TPM/HSM ve uzun ömürlü anahtar kilitleme yoktur.
- Kapsamlı libFuzzer kampanyası yoktur; dört hedef ve smoke işi vardır.
- `cargo deny` yinelenen sürümleri yalnızca uyarır.
- Gönderen imzası isteğe bağlıdır; `--from` veya bant dışı doğrulanmış `.sigpub`
  olmadan imza anahtarının sahibi kanıtlanmaz.
- SL-128 laboratuvar hattı üretim dışıdır ve v0.6'da değiştirilmedi.

## 6. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [Changelog (English)](../CHANGELOG.md#english)
- [docs/ROADMAP.md](../docs/ROADMAP.md) / [docs/ROADMAP.en.md](../docs/ROADMAP.en.md)
- [docs/THREAT_MODEL.md](../docs/THREAT_MODEL.md) / [docs/THREAT_MODEL.en.md](../docs/THREAT_MODEL.en.md)
- [SECURITY.md](../SECURITY.md) / [SECURITY.en.md](../SECURITY.en.md)
- [scripts/check_reproducible.py](../scripts/check_reproducible.py)
- [fuzz/README.md](../fuzz/README.md) / [fuzz/README.tr.md](../fuzz/README.tr.md)
- [sbom.cdx.json](../sbom.cdx.json)
- [lab/docs/research/independent-verification-v0.6.md](https://github.com/Edipcm-hash/sable-lab/blob/main/docs/research/independent-verification-v0.6.md)

**Bu yazılım olduğu gibi sunulur; hiçbir açık veya zımni garanti verilmez.**
