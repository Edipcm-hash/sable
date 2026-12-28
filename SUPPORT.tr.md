# Destek

> [English](SUPPORT.md) | **Türkçe**

Sable küçük, bakım modunda bir açık kaynak projedir. Destek en iyi çabadır; SLA,
ücretli destek veya acil müdahale yoktur.

## Nereden sorulur

- **Hata veya belge düzeltmesi:** hata/özellik şablonuyla issue açın.
- **Güvenlik açığı:** genel issue açmayın.
  [GitHub özel güvenlik açığı bildirimi](https://github.com/Edipcm-hash/sable/security/advisories/new)
  kullanın; bkz. [SECURITY.md](SECURITY.md).
- **Kullanım veya değerlendirme sorusu:** önce [README.tr.md](README.tr.md),
  [Test Me](docs/TEST_ME.md), [Anahtar yönetimi](docs/KEY_MANAGEMENT.md) ve
  [Tehdit modeli](docs/THREAT_MODEL.md) belgelerine bakın; hâlâ belirsizse issue açın.

## Issue açmadan önce

Şunları ekleyin:

- `sable --version` ve platform;
- tam komut ile beklenen/gerçekleşen sonuç;
- ilgili stderr veya `--json` çıktısı; yollar/kişisel veriler temizlenmiş olsun;
- girdinin sentetik test verisi olup olmadığı.

Gerçek anahtar, parola, düz metin veya üretim dosyası yapıştırmayın.

Mümkünse yerel kontrolleri çalıştırın:

```powershell
python scripts/test_me.py --binary target/release/sable.exe
python scripts/check_docs.py
```

## Desteklenen sürümler ve sınırlar

- Son sürüm: v2.3.0 Beta / Experimental (Blue Beetle — Anahtar Yönetimi ve Birlikte Çalışabilirlik Sürümü).
- Güvenlik düzeltmeleri yalnızca son sürümü hedefler; eski etiketler tarihsel sürüm
  olarak dondurulmuş kalır.
- Bağımsız güvenlik denetimi, üretim destek sözleşmesi veya belirli bir sürede yanıt
  garantisi yoktur.
- v3 ve [docs/ROADMAP_NEXT.md](docs/ROADMAP_NEXT.md) içinde teslim edilmediği yazılan
  özellikler bugün desteklenmiyor.
