# Sable v1.6 Format-Frozen, Unaudited (Beast Boy — Karar Sürümü) — sürüm notları

> **Türkçe** | [English](RELEASE_NOTES_v1.6.en.md)

**Tarih:** 27 Aralık 2026
**Etiket:** `v1.6.0`
**Cargo sürümü:** `1.6.0`
**Durum:** **Format-Frozen, Unaudited — dışarıdan test edilmedi veya bağımsız denetlenmedi; üretimde kullanmayın.**

**Karar sürümü.** Bağımsız test dışı 24 haftalık yol haritasının kapanışı: v1.6, v3
kararını kayda geçirir, görselleri yeniler ve bakım moduna geçişi ilan eder. Tel biçimi,
v1/v2 konteynerleri, kimlik biçimi ve CLI JSON sözleşmesi değişmedi.

## 0. Sürüm adı

- Takma ad: **Beast Boy** (Teen Titans) — **Decision Release / Karar Sürümü**.
- Hayran seçimidir; DC Comics/Warner Bros. Discovery ile ortaklık veya onay ima etmez.
- Önceki adlar: v1.5 **Cyborg**, v1.4 **Starfire**, v1.3 **Raven**, v1.2 **Buttercup**, v1.1 **Blossom**.

## 1. Karar: v3 bu dönemde uygulanmıyor

Ayrıntılı karar kaydı: [docs/V3_DECISION.md](../docs/V3_DECISION.md) /
[English](../docs/V3_DECISION.en.md).

- **Karar:** v3 biçimi (metadata gizliliği, key commitment, çok faktörlü alıcı, geri
  oynatma/tazelik, algoritma çevikliği, age/OpenPGP köprüsü) bu dönemde **uygulanmayacak**.
- **Gerekçe:** bağımsız test/denetim kapsam dışı; yeni zarf spesifikasyon + KAT + göç/geri
  alma planı + bağımsız biçim incelemesi ister; somut dış kullanıcı talebi henüz yok;
  v1/v2'nin bakımı ve güvenliği daha yüksek öncelikli; interop ayrı bir entegrasyon kararı.
- **Yeniden açılma:** fonlanmış bağımsız değerlendirme, en az 3 dış kullanıcıdan somut
  talep, zorunlu bir entegrasyon sözleşmesi, yeni standart/regülasyon veya kabul edilemez
  bir v1/v2 bulgusu. Yeniden açılırsa ilk adım tasarım + tehdit modeli + KAT + göç planıdır.
- **Sonraki ufuk:** bakım modu (bağımlılık/güvenlik düzeltmeleri, belgeler, topluluk).

## 2. Görseller v1.6 için güncellendi

- [test-summary-v1.6.en.png](../docs/assets/test-summary-v1.6.en.png) /
  [test-summary-v1.6.tr.png](../docs/assets/test-summary-v1.6.tr.png)
  - **67 Windows / 69 Unix** Rust testi, **86 Test Me** kontrolü, **115 ACVP**, **19/19 Lab**
  - **140 bileşen / 141 düğüm SBOM**, **1.550.336 B** binary, 7 fuzz hedefi, 7 SMT
  - **Beast Boy — Decision Release** kimliği
- [fuzz-targets-v1.6.en.png](../docs/assets/fuzz-targets-v1.6.en.png) /
  [fuzz-targets-v1.6.tr.png](../docs/assets/fuzz-targets-v1.6.tr.png)
  - 7 hedef: `inspect`, `decrypt`, `public_keys`, `identity`, `verify`, `valid_mutations`,
    `valid_structural`
- [sable-container-v2.en.png](../docs/assets/sable-container-v2.en.png) /
  [sable-container-v2.tr.png](../docs/assets/sable-container-v2.tr.png)
  - v1.6 / Beast Boy / 27 Aralık 2026 rozet ve alt bilgisi
- README (TR/EN) “Test snapshot / Test özeti” bölümü v1.6 görsellerine bağlandı.

## 3. Bu dönemde ne yapıldı?

| Sürüm | Ad | Katkı |
|---|---|---|
| v1.3 | Raven | `sable doctor`, `sable quickstart`, Test Me v4 (70), delivery testleri |
| v1.4 | Starfire | Yerel güven deposu (`sable trust`), `--trusted` verify/decrypt, Test Me v5 (86), trust testleri |
| v1.5 | Cyborg | [INTEROP](../docs/INTEROP.md) karar notu, [BENCHMARK](../docs/BENCHMARK.md) temeli, Test Me v6 |
| v1.6 | Beast Boy | v3 karar kaydı, görsel yenileme, `CREDITS`, kapanış |

- **67 test Windows / 69 Unix**, **Test Me v7: 86 kontrol**, 115 ACVP, 7 SMT, 7 fuzz hedefi.
- SBOM kök `sable@1.6.0`, 140 bileşen / 141 düğüm.
- Tekrarlanabilir binary (bu ortam): `01d2f1709fd86a25640de791e8fd0b812d29397d05ae484877b45ef0a09142c3`
  — **1.550.336 B**.

## 4. Yapılmayanlar

- age 1.4 / RFC 9980 köprüsü **yok** (v1.5 karar notu; ertelendi).
- KMS/HSM, donanım anahtarı, GUI prototipi, paralel akış, 10 GiB testleri **yok**.
- Karşılaştırmalı benchmark (age/jfcrypt/fcrypt/pqfe/pqcrypt) **yok**; yalnız bellek içi
  `transform_bench` temeli var.
- Metadata gizliliği, key commitment, çok faktörlü alıcı, ileri gizlilik **yok** (v3 kararı).
- Bağımsız denetim/dış test/sertifikasyon/kod imzası/SLSA **yok**.

## 5. Credits / Teşekkür

[docs/CREDITS.md](../CREDITS.md) / [docs/CREDITS.en.md](../CREDITS.en.md):

- v1.0, ad tutarlılığı için geriye dönük **Robin** adını aldı (27 Aralık 2026; özgün etiket/artefaktlar değişmedi).
- **Takım Lideri:** Edipcm ([GitHub: Edipcm-hash](https://github.com/Edipcm-hash))
- **Topluluk desteği ve geri bildirim:** Xander1, GLoi, OneOneCat, SinaiT, Valar1, NeoCode, Andar, IstariDAT
- **Ek topluluk desteği ve geri bildirim:** DevKiller, C0deGhost, SyntaxError, NuLLPo1nt, ByteWizard, DarkC0der, Ph4ntomX, R00tKing, CyberNinja, H4x0rLord, DebugDemon, Scr1ptKid, B1naryBoy, KernelPnc, LogicLord, P1xelPirate, StackOverlow, QueryQueen, C0dagon, Vo1dWalker
- 21 İngilizce ad sürüm adı ilhamı olarak ayrı tutuldu; proje geliştiricisi değildir ve
  gerçek katkı iddiası taşımaz. Gerçek katkıcı listesi commit geçmişi ve GitHub
  katkılarıyla sınırlıdır.

## 6. Doğrulama özeti

| Kontrol | Sonuç |
|---|---|
| Sable Rust testleri | **67 Windows / 69 Unix** (değişmedi) |
| Test Me v7 | **86 kontrol** PASS |
| ACVP | **115 vaka** |
| Formal | 7 SMT yükümlülüğü (model düzeyi) |
| Fuzz | 7 hedef; çoklu-OS workflow; yeni değişiklik yok |
| SBOM | CycloneDX 1.5, kök `sable@1.6.0`, **140 bileşen / 141 düğüm** |
| Tekrarlanabilir binary (bu ortam) | `01d2f1709fd86a25640de791e8fd0b812d29397d05ae484877b45ef0a09142c3` — **1.550.336 B** |
| Görseller | test summary, fuzz map, container — v1.6 TR/EN güncel |
| Bağımsız denetim/dış test | **Yapılmadı (kapsam dışı)** |

## 7. Kaynaklar

- [README.md](../README.md) / [README.tr.md](../README.tr.md)
- [docs/V3_DECISION.md](../docs/V3_DECISION.md) / [English](../docs/V3_DECISION.en.md)
- [docs/INTEROP.md](../docs/INTEROP.md) / [English](../docs/INTEROP.en.md)
- [docs/BENCHMARK.md](../docs/BENCHMARK.md) / [English](../docs/BENCHMARK.en.md)
- [docs/ROADMAP_NEXT.md](../docs/ROADMAP_NEXT.md) / [English](../docs/ROADMAP_NEXT.en.md)
- [CREDITS.md](../CREDITS.md) / [English](../CREDITS.en.md)
- [Changelog (Türkçe)](../CHANGELOG.md#turkce) / [English](../CHANGELOG.md#english)
- [v1.5 sürüm notları](RELEASE_NOTES_v1.5.md) / [English](RELEASE_NOTES_v1.5.en.md)

**Bu yazılım olduğu gibi sunulur; MIT OR Apache-2.0 koşullarıyla sağlanır.**
