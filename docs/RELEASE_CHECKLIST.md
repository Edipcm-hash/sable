# vB-0.9 Beta sürüm adayı kontrol listesi

> **Türkçe** | [English](RELEASE_CHECKLIST.en.md)

**Sürüm:** Sable vB-0.9 Beta (**Johnny Bravo**) · Cargo `0.9.0-beta.1` · etiket
`vB-0.9-beta` · **BETA — bağımsız denetim yok, üretimde kullanmayın.**

vB-0.9 beta hattının **son beta / sürüm adayıdır**. Yeni özellik eklenmedi; yalnızca
düzeltme, sağlamlaştırma, test ve belge dondurma yapıldı. Tel biçimi, kimlik biçimi,
kriptografik yapı, CLI davranışı ve JSON sözleşmesi vB-0.8 ile aynıdır.

## 1. Dondurma ve kapsam

- [x] **Yeni özellik yok:** vB-0.9 değişiklikleri yalnızca CI tedarik zinciri
  sağlamlaştırması, test/belge düzeltmeleri ve sürüm notlarıdır.
- [x] **GitHub Actions pinleme:** tüm `uses:` satırları 40 karakterli commit SHA'sına
  sabitlendi; hangi sürüme karşılık geldiği satır sonu yorumunda yazılı.
- [x] **cargo-fuzz sürümü:** `fuzz.yml` içinde `cargo-fuzz 0.13.2` sabit; `--locked`.
- [x] **Biçim/CLI dondurma adayı korunuyor:** v1/v2 okuma-yazma, JSON alan kümeleri,
  hata çıktısı ve 43 kontrollük Test Me v2 değişmedi. Ayrıntı:
  [COMPATIBILITY.md](COMPATIBILITY.md) ve [JSON_CONTRACT.md](JSON_CONTRACT.md).
- [x] **Lisans seçilmedi:** açık risk olarak kaydedildi; bu sürüm lisans eklemez.
  Ayrıntı: [README lisans bölümü](../README.tr.md#lisans).

## 2. Yerel doğrulama (yayın öncesi)

- [x] `cargo test` — Windows'ta **38**, Unix'te **39** test; 12 birim + 5 ACVP + 4
  CLI + 2 sağlamlık + 9 uçtan uca + 3 imzalı konteyner + 1 deterministik KAT + 1 JSON
  sözleşme + 1 doküman; Unix'e özel izin testi dahil.
- [x] `cargo test --doc` — 1/1.
- [x] `cargo clippy --all-targets -- -D warnings` ve `cargo fmt --check` — temiz.
- [x] `cargo check --all-targets --target x86_64-unknown-linux-gnu --offline`.
- [x] `cargo deny check` — advisories, bans, licenses, sources; yalnız 12 duplicate
  uyarısı.
- [x] ACVP vektörleri — **115 vaka**; deterministik KAT'ler değişmedi.
- [x] Test Me v2 — **43 kontrol**, PASS (`Sable Test Me v2 smoke`).
- [x] JSON sözleşmesi — `tests/json_contract.rs` tam anahtar kümesi, tipler, hex
  uzunlukları, v1/v2 inspect, pinsiz verify, hata stdout/stderr ve önek tekrarı yok.
- [x] SBOM — CycloneDX 1.5, kök `sable@0.9.0-beta.1`, **139 bileşen / 140 düğüm**;
  yapısal + resmi şema doğrulaması; değişmedi.
- [x] Tekrarlanabilir derleme — iki release build bayt-özdeş; hash ve boyut
  `RELEASE_MANIFEST.json`/sürüm notlarında; kontrollü aynı ortam sınırı geçerli.
- [x] Fuzz hedefleri — altı `[[bin]]` derlenir; uzun libFuzzer kampanyası yoktur.
- **Bağımsız doğrulama:** [vB-0.9 raporu](research/independent-verification-vB-0.9.md);
  TR/EN rapor ve son link taraması yayın adımında doğrulanır.
- **Göreli bağlantılar:** yayın adımında tüm belgelerde 0 eksik olmalıdır.

## 3. Sable Lab eşleşmesi

- **Lab eşleşmesi:** vB-0.9 Beta (Johnny Bravo) aynı gün/aynı etiketle yayın adımında
  yayınlanır; yeni özellik yok, 19 test (7 kütüphane + 12 entegrasyon), Python
  referansı 9/9, `sl128` sürümü 0.2.2 ve SL-128 v0.2 tasarımı değişmez.

## 4. Yayın günü adımları (vB-0.9 etiketiyle yürütülür)

1. Temiz çalışma ağacı ve `vB-0.9-beta` tag'i; tag commit'inin HEAD'e eşitliği.
2. `scripts/package_release.py --tag vB-0.9-beta` ile sabit zaman damgalı ZIP,
   `RELEASE_MANIFEST.json`, `SHA256SUMS`; manifestte `tag_commit_verified: true`,
   `working_tree_dirty: false`.
3. GitHub Actions CI (test, windows-test, audit, deny, reproducible) ve Lab CI başarılı.
4. GitHub sürümü prerelease olarak oluşturulur; dört varlık yüklenir ve hash'leri
   yeniden indirilerek doğrulanır.
5. Ana sürüm: `Sable vB-0.9 Beta (Johnny Bravo) — BETA (unaudited)`;
   Lab sürümü: `Sable Lab vB-0.9 Beta (Johnny Bravo) — BETA (research)`.

## 5. Dondurulan bilinen sınırlar

- **BETA; bağımsız denetim yok.** vB-0.9 "son beta" olsa da güvenlik onayı değildir.
- Kod imzası, imzalı checksum veya SLSA provenance yoktur; yayınlanan artefakt yalnız
  Windows x86_64 GNU binary'sidir.
- Lisans seçilmemiştir; tüm haklar saklıdır, bu bir üretim/kullanım önerisi değildir.
- Yan kanal probları keşifseldir; kapsamlı ölçüm, maskeleme ve uzman incelemesi yoktur.
- Bellek kilitleme kısa ömürlü tamponlarla ve en iyi çaba düzeyindedir.
- Uzun/çoklu platform fuzz kampanyası, SMT/formel doğrulama, resmi ACVP sertifikasyonu,
  dışarıdan bağımsız test ve denetim yoktur.
- v1.0 Stable Untested ayrı bir sürümdür ve bu sürüm yayınlandığında **otomatik olarak
  yayınlanmaz**.

## 6. v1.0'a kalan açık kapılar

v1.0 etiketi bu sürümle verilmez. Aşağıdaki maddeler hâlâ açıktır ve v1.0 giriş kapısı
[yol haritası](ROADMAP_v1.0_STABLE_UNTESTED.md) belgesindeki koşullarla değerlendirilmelidir:

- [ ] Lisans kararı ve yasal kullanım koşullarının netleştirilmesi.
- [ ] Dış değerlendiricilerden bağımsız test/geri bildirim (Test Me v2 daveti).
- [ ] Bağımsız güvenlik incelemesi/denetim; en azından dışarıdan test.
- [ ] Uzun/çoklu ortam fuzz, yan kanal ve bellek kapsamının genişletilmesi.
- [ ] Kod imzası/SLSA ve ek platform artefaktları (varsa hedef kararı).
- [ ] v1.0 sürüm notu, başlığı ve giriş kapısı kontrol listesinin ayrıca doldurulması.

Bu belge bir garanti, hukuki taahhüt veya bağımsız denetim değildir.
