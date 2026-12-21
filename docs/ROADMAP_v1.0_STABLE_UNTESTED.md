# v1.0 Stable Untested — Sürüm Yol Haritası

> **Türkçe** | [English](ROADMAP_v1.0_STABLE_UNTESTED.en.md)

**Planlanan ad:** `Sable v1.0 Stable Untested`
**Ön koşul:** `vB-0.9 Beta` tamamlanmış ve yayınlanmış olmalı.
**Durum:** v1.0 Stable Untested sürüm adayı; giriş kapısı kanıtları `docs/V1_RELEASE_CHECKLIST.md` belgesinde, yayın günü adımları aynı belgenin 5. bölümünde. Bu bir güvenlik onayı değildir.

> **Dürüstlük çerçevesi:** Bu sürümün adı bilinçli olarak iddialıdır. **Stable**, biçim,
> API ve sürüm disiplininin dondurulması hedefini; **Untested** ise sürümün dışarıdan
> bağımsız bir güvenlik denetiminden veya kapsamlı bir dış değerlendirmeden geçmemiş
> olmasını ifade eder. "Stable" güvenli veya üretime hazır demek değildir. Dışarıdan
> test edilmiş bir rapor yoksa etiket **her zaman Untested kalır** ve üretim kullanımı
> önerilmez.

## 1. Beta hattından v1.0'a yol

Karakter adları her beta sürümünde yeni, gerçek/popüler bir Cartoon Network karakteri
olarak seçilir; aşağıdaki temalar hedef kapsamıdır, takvim değildir.

| Sürüm | Ana odak | Çıkış kanıtı |
|---|---|---|
| **vB-0.4 Beta (Benson)** | Sürüm notlarının `release-notes/` klasöründe toplanması; **Test Me** yol haritası ve dış değerlendirici smoke betiği; bu v1.0 yol haritası; Lab planlı çözme regresyon testi | Test Me betiği geçer; tüm göreli bağlantılar 0 eksik; bağımsız doğrulama |
| **vB-0.5 Beta** | Dayanıklılık ve fuzz derinliği: daha uzun fuzz çalıştırmaları, bozuk girdi/hata sözleşmesi regresyonları, vaka küçültme ve corpus | Fuzz smoke yeşil; yeni regresyonlar testlerde; bilinen bulgular kapanmış |
| **vB-0.6 Beta** | Tedarik zinciri ve sürüm: SBOM doğrulaması, `cargo deny`, tekrarlanabilir derleme, sürüm artefaktları/checksum; mümkünse build provenance değerlendirmesi | İki derleme aynı; artefakt/checksum karşılaştırması belgeli |
| **vB-0.7 Beta** | Yan kanal ve bellek: DudeCT problarının genişletilmesi, ölçümlerin belirsizliklerle belgelenmesi, kısa ömürlü kilitli bellek kapsamının gözden geçirilmesi | Ölçüm raporu; "kanıt değil" sınırı açıkça yazılı |
| **vB-0.8 Beta** | API/biçim dondurma adayı: CLI JSON sözleşme testleri, geriye uyumluluk matrisi, Test Me v2, belge dondurma; dış testçilerden geri bildirim çağrısı | Dondurma adayı testleri yeşil; açık uyumluluk riskleri listeli |
| **vB-0.9 Beta** | Son beta / sürüm adayı: yeni özellik yok, yalnızca düzeltme ve sağlamlaştırma; tüm regresyonlar; bilinen sınırların ve son sürüm notlarının dondurulması | Tüm CI işleri yeşil; Test Me yeniden geçer; sürüm kontrol listesi tamam |

Her beta çıkışında: iki dilli belgeler, SBOM, bağımsız doğrulama raporu ve iki depo
(Sable + Sable Lab) için eşzamanlı etiket/yayın zorunludur.

## 2. v1.0 giriş kapısı

Aşağıdaki koşullardan biri bile eksikse sürüm **yayınlanmaz** veya etiket yeniden
değerlendirilir:

- vB-0.9 dahil tüm beta çıkış kriterleri tamamlandı; yeni özellik eklenmiyor.
- Windows ve Unix test setleri yeşil; ACVP vektörleri geçiyor; deterministik KAT'ler
      ve Test Me smoke geçiyor.
- Biçim v1/v2, kimlik v1/v2 ve CLI/JSON sözleşmeleri için uyumluluk matrisi yazılı;
      dondurma sonrası değişiklik yalnızca yeni sürümle.
- Proje testlerinde bilinen kritik/yüksek önemli açık yok; kalan bilinen sorunlar
      sürüm notlarında önem derecesiyle listeli. (Bu, bağımsız denetim değildir.)
- Bağımsız doğrulama raporu ve "dışarıdan denetlenmedi" uyarısı sürüm notlarında.
- SBOM güncel ve şema doğrulamalı; `cargo deny` geçiyor; lockfile'lar güncel.
- Kontrollü tekrarlanabilir derleme kontrolü geçiyor; üretilen artefaktların
      SHA-256 değerleri ve kaynağı belgeli.
- `release-notes/` içinde tüm sürüm notları düzenli; Test Me, ROADMAP, THREAT_MODEL,
      SECURITY ve README güncel; tüm göreli bağlantılar 0 eksik.
- Test Me v2 yayında; dış testçiler için davet ve geri bildirim kanalları açık.
- Sürüm başlığı `Sable v1.0 Stable Untested`; gövdede "dışarıdan test edilmedi,
      üretimde kullanmayın" uyarısı açıkça yer alıyor.

## 3. Sürüm günü kontrol listesi

1. **Dondurma:** `main` üzerinde yalnızca sürüm notu/belge ve son düzeltmeler; yeni
   özellik yok. Commit ve tag imleme yöntemi o gün belgelenir; imzalı sürüm yoksa bu
   açıkça yazılır.
2. **Artefaktlar:** Desteklenen platformlar için release derlemeleri; binary SHA-256;
   SBOM; kaynak arşivi. Platform/derleyici sürümü ve tekrarlanabilirlik ortamı notu.
3. **Son doğrulama:** `cargo test --all-targets`, `cargo test --doc`, clippy
   `-D warnings`, fmt, `cargo deny check`, SBOM drift, `cargo check` Linux hedefi,
   `scripts/check_reproducible.py --offline`, Test Me smoke.
4. **Belgeler:** v1.0 sürüm notu (`release-notes/RELEASE_NOTES_v1.0.md` ve `.en.md`),
   `CHANGELOG`, `ROADMAP`, `SECURITY`, `THREAT_MODEL`, `TEST_ME` ve README güncellemesi;
   `release-notes/README` indeksi.
5. **Yayın:** Görünen ad `Sable v1.0 Stable Untested`; etiket `v1.0.0`; sürüm notunda
   "bağımsız denetim yok / dış test yok" ibaresi; Test Me çağrısı; bilinen sınırlar.
   GitHub'da normal (prerelease olmayan) sürüm kanalı kullanılabilir; ancak bu bir
   güvenlik onayı değildir ve başlık **Untested** kalır.
6. **Yayın sonrası:** Bağımsız değerlendirme/denetim sonuçlarını bu yol haritasına ve
   sonraki sürüm notlarına işle; yeni bulgu çıkarsa sürümü geri çekmeyi/yamamayı
   değerlendir.

## 4. Risk kaydı ve durma koşulları

- **Dış test yoksa:** "Stable" etiketi korunabilir; "Untested" kaldırılamaz ve
  "üretimde kullanmayın" uyarısı zorunludur. Dışarıdan bağımsız bir denetim olmadan
  hiçbir "audited", "safe" veya "production-ready" iddiası yazılamaz.
- **Kritik/yüksek bulgu açıksa:** Sürüm çıkarılmaz; bulgu ve etkisi sürüm notuna
  yazılır, düzeltme sonraki beta/adayda doğrulanır.
- **Biçim/API dondurma kırılırsa:** v1.0 etiketi kullanılmaz; yeni major sürüm planı
  ve geriye uyumluluk/geçiş belgesi gerekir.
- **Tekrarlanabilirlik veya SBOM sapması varsa:** Sürüm, kanıt güncellenene kadar
  durur; "ortamlar arası garanti" değil, kontrollü ortam kontrolü olduğu yazılır.
- **Zaman baskısı:** Takvim taahhüdü yoktur; güvenlik iddiası üretmek için sürüm
  tarihi öne alınmaz.

## 5. v1.0'dan sonra

- v1.0, bağımsız değerlendirme için **başlangıç noktasıdır**, denetimin kendisi değil.
- [Test Me](TEST_ME.md) seviyesi L7: dış testçiler, farklı platformlar, daha uzun fuzz
  ve uzman incelemesi; bulgular sürüm notlarına ve yeni sürümlere işlenir.
- 1.0.x düzeltmeleri için geriye uyumluluk ve yayın disiplini; bir güvenlik
  sertifikası veya üretim uygunluğu **iddia edilmez**.
- Bir sonraki büyük adım (ör. bağımsız denetim, imzalı sürüm, KMS/HSM) ancak kanıt,
  kapsam ve belge tamamlandığında duyurulur.

**Bu yol haritası bir niyet beyanıdır; hiçbir güvenlik, süre veya uygunluk garantisi
değildir.**
