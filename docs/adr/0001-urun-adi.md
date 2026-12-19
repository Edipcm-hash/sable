# ADR-0001 — Ürün adı: Sable

- **Durum:** Kabul edildi
- **Tarih:** 2026-12-19
- **Karar veren:** DigEngine geliştirme oturumu
- **İlgili:** [ADR-0002](0002-mvp-kapsam.md)

## Bağlam

`DigEngine` çalışma klasöründe sıfırdan bir şifreleme yazılımı geliştiriliyor. Ürünün
PQC (kuantum sonrası) dayanıklı olması hedefleniyor. İlk önerilen ad Türkçe ve uzundu;
kullanıcı adın **İngilizce ve kısa** olmasını istedi.

## Karar

Ürün adı **Sable**'dır. Crate adı `sable`, ikili adı `sable` (`sable.exe`), uzantılar
`.sdrk` (gizli kimlik), `.sdrpub` (açık anahtar), `.sdr` (konteyner).

- Sable İngilizce bir sözcüktür: "samur" ve hanedanlık siyahı anlamlarına gelir.
- 5 harf, iki hece; telaffuzu ve yazımı kolaydır.
- Arama motoru dostu ve marka çağrışımı güçlüdür: koyu renk, nadir, değerli bir nesne.

## Sonuçlar

- Tüm kod, belge, sihirli baytlar ve alan adları Sable adına göre yazıldı:
  - Konteyner sihri: `SBLE`
  - Kimlik dosyası sihri: `SBLK`
  - Açık anahtar metni öneki: `sable-pub-v1:`
  - Alan adları: `sable/v1/...`
- Ad henüz marka/tescil veya alan adı araması yapılmadan seçildi; kamuya açık ürün
  çıkışından önce marka ve alan adı kontrolü yapılmalıdır.
- Teknik kullanım dışında pazarlama/ürünleştirme kararı bu ADR'nin kapsamında değildir.

## Değerlendirilen alternatifler

| Aday | Neden seçilmedi |
|---|---|
| Sırdaş | Türkçe ve istenen İngilizce/kısa ölçütüne uymuyor (daha önce geçici olarak düşünüldü) |
| Mühür | Türkçe; ayrıca e-imza ürünleriyle karışabilir |
| Onyx | Kısa ve İngilizce ama birçok yazılım ürününde kullanılan jenerik isim |
| Flint | Kısa ve İngilizce; sertlik/çakmaktaşı çağrışımı güzel, ancak Sable daha ayırt edici bulundu |
| Kestrel | İngilizce ama 7 harf; "kısa" isteğine Sable kadar uygun değil |
