# Fuzz hedefleri

> [English](README.md) | **Türkçe**

`fuzz/` crate'i, Sable'ın ayrıştırma ve şifre çözme katmanına yönelik güvenilmeyen
girdiler için libFuzzer hedeflerini içerir:

- `inspect` — kapsayıcı başlığının ayrıştırılması.
- `decrypt` — üretilmiş bir alıcı kimliğine karşı eksiksiz v1/v2 kapsayıcı işlemesi.
- `public_keys` — alıcı ve imzalayan anahtarları için ham/metin biçimindeki açık anahtarların kodunun çözülmesi.
- `identity` — parola gerektirmeyen `.sdrk` başlığı ayrıştırması (`inspect_identity_header`).
- `verify` — şifre çözmeden v2 imza doğrulaması (`verify_signature`).

Yerel olarak çalıştırma (nightly araç zinciri ve `cargo-fuzz` gerekir; Linux/macOS veya Windows MSVC):

```powershell
cargo install cargo-fuzz --locked
cargo +nightly fuzz run inspect
cargo +nightly fuzz run decrypt
cargo +nightly fuzz run public_keys
cargo +nightly fuzz run identity
cargo +nightly fuzz run verify
```

GitHub Actions üzerinden kısa bir smoke çalıştırması yapılabilir: **Actions → Fuzz smoke → Run
workflow**.

`cargo-fuzz`, libFuzzer çalışma zamanını şu anda bu deponun `x86_64-pc-windows-gnu`
geliştirme araç zinciriyle bağlayamıyor. `tests/robustness.rs` içindeki deterministik
mutasyon testleri, desteklenen tüm CI platformlarında hafif bir regresyon ağı olarak
çalışır; kapsam güdümlü fuzzing'in yerini tutmazlar.

Corpus ve artifact dizinleri git tarafından yok sayılır.
