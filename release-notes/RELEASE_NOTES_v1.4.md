# Sable v1.4 Format-Frozen, Unaudited (Starfire) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v1.4.en.md)

**Tarih:** 27 Aralık 2026
**Etiket:** `v1.4.0`
**Cargo sürümü:** `1.4.0`
**Durum:** **Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**

Bağımsız test dışı yol haritasının ikinci sürümü: **Trust & Interop Groundwork**.
Odak, imzalayan güvenini **yerel güven deposu** ile yönetilebilir kılmak ve doğrulama/çözme
akışına `--trusted` ile bağlamak. Tel biçimi, v1/v2 konteynerleri ve kimlik biçimi değişmedi.

## 0. Sürüm adı

- Takma ad: **Starfire** (Teen Titans).
- Hayran seçimidir; DC Comics/Warner Bros. Discovery ile ortaklık veya onay ima etmez.
- Önceki adlar: v1.3 **Raven**, v1.2 **Buttercup**, v1.1 **Blossom**.

## 1. Yeni: yerel güven deposu (`sable trust`)

```powershell
sable trust add alice.sigpub --label "Alice (hukuk)"
sable trust list
sable trust list --json
sable trust check alice.sigpub --json
sable trust remove <64-hex-parmak-izi>
```

- Depo varsayılanı: Windows'ta `%APPDATA%\sable\trusted_signers.tsv`, Unix'te
  `$XDG_CONFIG_HOME/sable/trusted_signers.tsv` veya `~/.config/sable/trusted_signers.tsv`.
- `SABLE_TRUST_STORE` ortam değişkeni yolu geçersiz kılar (otomasyon/test için).
- Dosya satırları `parmak izi<TAB>etiket` biçimindedir; bozuk satırlar **fail-closed** hatası verir.
- Unix'te depo dosyası `0600` yapılır; Windows'ta sahip-only ACL best-effort uygulanır.
- Güven deposu yalnızca **parmak izi** saklar; imza açık anahtarının kendisini saklamaz.

## 2. Yeni: `--trusted` ile doğrulama ve çözme

```powershell
sable verify signed.sdr --trusted --json
sable decrypt signed.sdr --key alice.sdrk --trusted --json
```

- İmza doğrulanır **ve** imzalayanın parmak izi yerel güven deposunda olmalıdır.
- Depoda olmayan imzalayan reddedilir; çözme yolunda bu kontrol **çıktı yayımlanmadan önce**
  yapılır.
- `--from <sigpub>` açık anahtar pinlemeye devam eder; `--trusted` depo tabanlı güvendir.
  İkisi birlikte kullanılabilir (hem anahtar eşleşmesi hem depo üyeliği).
- `signer_pinned`, `--from` veya `--trusted` kullanıldığında `true` olur; JSON alan kümesi
  değişmedi.
- `--trusted` imza zorunlu kılar: imzasız v1 konteyner reddedilir.

## 3. Testler ve Test Me

- Test Me **v5**: **86 kontrol** (önce 70). Yeni kontroller: bilinmeyen imzalayanın
  `--trusted` ile reddi, `trust add/list/check/remove`, depo tabanlı verify, `--trusted`
  decrypt alanları ve roundtrip.
- Yeni `tests/trust.rs`: 2 test — ekle/listele/kontrol et/kaldır + `--trusted` verify/decrypt;
  bozuk güven dosyasının fail-closed davranışı.
- Toplam: **67 test Windows / 69 Unix** (önceki 65/67 + 2 yeni trust testi).
- README, test/uyumluluk belgeleri güncellendi; bağımsız denetim kapsam dışı kalmaya devam etti.

## 4. Yol haritası durumu

Tamamlanan:

- W3'ün çekirdeği: yerel güven deposu, `trust` komutları, `--trusted` verify/decrypt,
  fail-closed depo ayrıştırma, Test Me v5, trust testleri.
- v1.3'teki `doctor` / `quickstart` ve Test Me v4 davranışı korunur.

Henüz yapılmayan / sonraki sürümlere kalanlar:

- age 1.4 ve RFC 9980 köprüleri (tasarım notu ve PoC v1.5'te)
- Benchmark tablosu, paralel parça akışı, 10 GiB testleri
- KMS/HSM, donanım anahtarı, GUI prototipi
- Metadata gizliliği, key commitment ve v3 karar araştırması

24 haftalık plan: [ROADMAP_NEXT.md](../docs/ROADMAP_NEXT.md) / [English](../docs/ROADMAP_NEXT.en.md).

## 5. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Sable Rust testleri | **67 Windows / 69 Unix** |
| Test Me v5 | **86 kontrol** PASS |
| ACVP | **115 vaka** (değişmedi) |
| SBOM | CycloneDX 1.5, kök `sable@1.4.0`, **140 bileşen / 141 düğüm** |
| Tekrarlanabilir binary (bu ortam) | `9c32cb06ca2fdf3907e9562394b9022a0304f60f11726d5e40f89938de58a8c6` — **1.550.336 B** |
| Formal | 7 SMT yükümlülüğü (model düzeyi, değişmedi) |
| Fuzz | 7 hedef; çoklu-OS workflow; yeni değişiklik yok |
| Bağımsız denetim/dış test | **Yapılmadı (kapsam dışı)** |

## 6. Bilinen sınırlar

- Bağımsız denetim, dış test, sertifikasyon, kod imzası/SLSA provenance yok.
- Yalnız Windows x86_64 GNU artefaktı yayınlanır.
- Güven deposu parmak izi listesidir; anahtar keşfi, sertifika doğrulama, çevrimdışı
  zaman damgası veya PKI sağlamaz. İmzalayan anahtarını güvenilir kanaldan doğrulamak
  kullanıcının sorumluluğundadır.
- Keyring parola/rotasyon, age/OpenPGP köprüsü, KMS/HSM, GUI, paralel akış ve metadata
  gizliliği henüz yoktur.
- OS/allocator/derleyici/bağımlılık kopyaları ve aarch64 GHASH/Polyval zeroize için mutlak
  garanti yoktur; maskeleme/DPA dayanıklılığı yoktur.

## 7. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [ROADMAP_NEXT.md](../docs/ROADMAP_NEXT.md) / [English](../docs/ROADMAP_NEXT.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [English](../CHANGELOG.md#english)
- [docs/TEST_ME.md](../docs/TEST_ME.md) / [English](../docs/TEST_ME.en.md)
- [release-notes/README.md](README.md) / [English](README.en.md)
- [v1.3 sürüm notları](RELEASE_NOTES_v1.3.md) / [English](RELEASE_NOTES_v1.3.en.md)

**Bu yazılım olduğu gibi sunulur; MIT OR Apache-2.0 koşullarıyla sağlanır.**
