# Sable'a katkı

> [English](CONTRIBUTING.md) | **Türkçe**

Sable'a göz attığın için teşekkürler. Proje küçük ve güvenlik açısından hassas;
büyük yeniden yazmalardan çok küçük ve dikkatli değişiklikler daha faydalı.

## Başlamadan önce

- [SECURITY.md](SECURITY.md) ve [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md) belgelerini oku.
- Güvenlik sorunu için herkese açık issue açma; SECURITY.md'deki özel kanalı kullan.
- Yeni bir issue açmadan önce mevcut issue'lara bak.
- v1/v2 konteynerleri ve mevcut JSON alan kümeleri uyumluluk hedefleridir; bunları
  değiştirmek yeni bir biçim sürümü ve tasarım notu gerektirir, hızlı bir PR değil.
  Proje Beta / Experimental olduğu sürece uyumluluk garanti edilmez.

## Geliştirme ortamı

Rust 1.91 veya üstü gerekir.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
cargo test --doc --locked
python3 scripts/check_docs.py
```

Windows GNU araç zincirinde `scripts/build.ps1` kullanılır; ayrıntılar README'de.

Değişiklikle ilgili testleri çalıştır. Yeni davranış için `tests/` altında test, gerekiyorsa
kullanıcıya dönük komutlar için `scripts/test_me.py` içinde kontrol ekle.

## Pull request

- PR'yi odaklı tut. Hangi sorunu çözdüğünü ve neyi değiştirmediğini anlat.
- Yeni bağımlılık varsa neden gerektiğini yaz.
- İlgili belgeleri mümkünse hem İngilizce hem Türkçe güncelle.
- Güvenlik iddiası, "denetlenmiş", "üretime hazır" veya "FIPS uyumlu" ifadesi ekleme.
  Bağımsız denetim bu deponun test paketinin parçası değil.
- Gerçek sırları, özel anahtarları veya üretim verilerini issue, test ya da loglara koyma.

## Commit iletileri

Kısa, emir kipinde bir başlık yeterli:

```text
cli: --passphrase-file olarak dizin verilince reddet
docs: v1.4 test sayısını düzelt
```

## Sürüm ve sürümleme

v1/v2 biçimleri güncel tel sürümleri olarak kalır. Sürümler `vX.Y.0` olarak etiketlenir ve kurgusal
karakter adlarıyla adlandırılır; liste [CREDITS.md](CREDITS.md) içinde. Sürümleri ve
sürüm notlarını bakımcılar yönetir.

## Sorular

Destek kapsamı ve nereden sorulacağı için [SUPPORT.tr.md](SUPPORT.tr.md) belgesine
bak. Doğrulama, güven deposu, interop ve benchmark yardımcı betikleri
[scripts/README.tr.md](scripts/README.tr.md) dizinindedir. Bu projeye bağlı ücretli
destek ya da güvenlik denetimi hizmeti yoktur.
