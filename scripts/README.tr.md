# Betikler

> [English](README.md) | **Türkçe**

Doğrulama, paketleme ve operasyon için yardımcı betikler. Bunlar bir denetim değildir
ve Rust testlerinin yerine geçmez. Depo kökünden Python 3 ile çalıştırın.

| Betik | Amaç |
|---|---|
| `build.ps1` | Windows geliştirme yardımcısı: yerel `dlltool`/PATH/temp ayarlayıp Cargo çalıştırır |
| `test_me.py` | Siyah kutu Test Me v11 smoke: sürüm ikilisine 86 kontrol |
| `check_age_testkit.py` | C2SP/CCTV age testkit koşucusu; sabitlenmiş testkit tarball'ını indirir |
| `check_openpgp_interop.py` | GnuPG 2.4.9 OpenPGP şifreleme/çözme, imzalama (ayrık/clearsigned/inline/imzalı+şifreli) ve doğrulama interop kontrolleri |
| `check_tpm.py` | Yerel TPM 2.0 mühürle/aç ve parola rotasyonu kontrolü |
| `check_docs.py` | Yerel Markdown bağlantıları, sürüm/Test Me sayıları, destek tabloları ve README hash iddiası |
| `trust_store.py` | Yerel imzalayan güven deposunu doğrula, dışa aktar veya içe aktar; `--self-test` |
| `interop_age.py` | Tek dosya için yardımcı Sable ↔ age 1.4 dönüşümü; yerel uyumluluk değil |
| `bench_age.py` | Yeniden çalıştırılabilir Sable vs age 1.4 CLI benchmark'ı |
| `bench_memory.py` | Sınırlı bellek (Job Object / RLIMIT_AS) ve POSIX soğuk önbellek CLI kontrolü |
| `bench_pqfe.py` | Yeniden çalıştırılabilir parola konteyneri pqfe 1.7.x CLI benchmark'ı |
| `bench_v21.py` | v2.1 hibrit vs SSH klasik, imzasız vs imzalı CLI probu (`ssh-keygen` gerekir) |
| `sable_gui.py` | keygen/encrypt/decrypt/verify için Tkinter prototipi; denetlenmedi |
| `check_formal.py` | Z3 model düzeyi çerçeveleme/alan kontrolleri; `z3-solver` gerekir |
| `generate_sbom.py` | Cargo metadata'sından `sbom.cdx.json` üretir |
| `validate_sbom.py` | Yapısal ve isteğe bağlı CycloneDX JSON-Schema doğrulaması |
| `check_reproducible.py` | İki kontrollü sürüm derlemesini karşılaştırır; isteğe bağlı paket kontrolü |
| `package_release.py` | Sürüm ZIP'i, manifest ve `SHA256SUMS` üretir |
| `make_demo.py` | README demo GIF'ini örnek terminal akışından yeniden üretir |

Yaygın komutlar:

```powershell
python scripts/test_me.py --binary target/release/sable.exe
python scripts/check_age_testkit.py --binary target/release/sable.exe
python scripts/check_openpgp_interop.py --sable target/release/sable.exe --gpg gpg
python scripts/check_tpm.py --sable target/release/sable.exe
python scripts/check_docs.py
python scripts/trust_store.py --self-test
python scripts/interop_age.py --help
python scripts/bench_age.py --help
python scripts/bench_memory.py --help
python scripts/bench_pqfe.py --help
python scripts/bench_v21.py --help
python scripts/check_reproducible.py --offline
python scripts/validate_sbom.py --sbom sbom.cdx.json
python scripts/make_demo.py
```

Notlar:

- `interop_age.py` ve `bench_age.py` harici Sable/age ikilileri ister ve CI'da
  çalışmaz. Özel bir dizinde geçici düz metin/anahtar yazabilir ve temizler;
  `--temp-dir` / `--work-dir` ve `--keep` seçeneklerini bilinçli kullanın.
- `trust_store.py` yalnızca parmak izi ve etiket işler; özel anahtarlara dokunmaz.
- `check_age_testkit.py` ve `check_openpgp_interop.py` ana CI'da koşar;
  `check_tpm.py` yerel TPM 2.0 ister ve barındırılan CI'da yer almaz.
- Sürüm varlıkları, imza durumu ve tekrarlanabilirlik sınırları
  [docs/RELEASE_PROCESS.md](../docs/RELEASE_PROCESS.md) içindedir.
- `build.ps1` geliştirme ortamına özgü yollar içerir (örneğin Android NDK LLVM
  araçları); başka makinede düz `cargo` kullanın veya `SABLE_LLVM_BIN` ayarlayın.
