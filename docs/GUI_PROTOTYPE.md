# Sable GUI prototipi

> **Türkçe** | [English](GUI_PROTOTYPE.en.md)

**Durum:** prototip, 27 Aralık 2026. **Format-Frozen, Unaudited** — bağımsız denetim,
dış UX/güvenlik incelemesi yok; üretimde veya gerçek sırlarla kullanılamaz.

`scripts/sable_gui.py`, mevcut Sable CLI'sı için küçük bir Tkinter masaüstü
prototipidir. Yeni kriptografi veya ikinci bir kod yolu uygulamaz; argüman listeleri
kurar ve seçilen Sable binary'sini `subprocess` ile (kabuk olmadan) çalıştırır.

## Sağladıkları

- **Anahtar üretimi:** `.sdrk` yolu seçer, parola ister (maskeli); `sable keygen --out
  <anahtar> --passphrase-file <geçici dosya>` çalışır. Eşleşen `.sdrpub`'u CLI üretir.
- **Şifreleme:** girdi dosyası, alıcı `.sdrpub`, çıktı `.sdr`; `sable encrypt <girdi>
  --to <pubkey> --output <çıktı>` (imzasız v2 konteyner).
- **Çözme:** `.sdr`, `.sdrk`, parola ve çıktı; `sable decrypt` komutunu anahtar ve
  parola dosyasıyla çalıştırır.
- **Doğrulama:** v2 konteyner imzasını `sable verify` ile denetler; isteğe bağlı
  `--from <sigpub>` ile beklenen imzalayanı zorunlu kılar.
- Salt-okunur çıktı bölmesi, binary'yi `<binary>` ile göstererek komutu ve CLI
  stdout/stderr'ini yazar. Parolalar komut satırına veya günlüğe konmaz.

## Çalıştırma ve kendini test

```powershell
python scripts/sable_gui.py --binary target/repro-a/release/sable.exe
python scripts/sable_gui.py --self-test
```

Prototip Python 3 + Tkinter ister; sürüm binary'si haricidir. Sürüm ZIP'lerine veya
kurulum aracına dahil değildir ve kod imzası yoktur.

## Güvenlik sınırları

- Parola kısa ömürlü özel bir dosyaya (`mkstemp`; POSIX'te mod 0600, Windows'ta
  `icacls` ile yalnızca geçerli kullanıcı ACL'si) yazılır ve `finally` bloğunda
  silinir (unlink). Unlink güvenli silme değildir; disk kalıntıları, snapshot veya
  yedekler kontrol dışındadır. Parola pano veya komut satırı argümanı olarak
  kullanılmaz.
- GUI, CLI'yi çağırır; CLI'nin biçim, tampon, anahtar ve tehdit modeli sınırlarını
  devralır. Bellek kilitleme, donanım anahtarı, KMS/HSM, keychain veya TPM entegrasyonu
  eklemez.
- Şifreleme bu prototipte bilinçli olarak imzasızdır. Gönderen güvencesi CLI `--sign`
  yolu ve güvenilir `.sigpub` gerektirir; GUI yerel güven deposunu yönetmez.
- Var olan çıktı yolunu engellemez; CLI'nin kendi üzerine yazma kuralları geçerlidir
  (GUI `--force` geçmez).
- Arayüz prototiptir: Türkçe etiketler dışında dil seçeneği, ilerleme çubuğu veya
  iptal, erişilebilirlik incelemesi ve otomatik arayüz testi yoktur. `--self-test`
  yalnızca Tkinter içe aktarımı ve sabit komut öneklerini denetler; geliştirme
  sırasında bir kez ekran dışı örnekleme kontrolü yapılmıştır.

Ayrıca bkz.: [README](../README.tr.md), [KEY_MANAGEMENT](KEY_MANAGEMENT.md),
[THREAT_MODEL](THREAT_MODEL.md), [v3 karar kaydı](V3_DECISION.md).
