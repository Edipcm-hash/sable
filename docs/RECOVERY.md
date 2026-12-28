# Eşikli kurtarma paylaşımları — çevrimdışı N-of-K parola kurtarma

> **Türkçe** | [English](RECOVERY.en.md)

**Durum:** **v2.6.0**'da yayınlandı (Zatanna — Eşikli Kurtarma Sürümü). Beta / Experimental.
Bağımsız denetim yok. Kurtarma servisi, escrow veya anahtar yönetimi standardı değildir.

`sable recovery-split`, bir kimliğin **parolasını** `n` paylaşım dosyasına böler; herhangi
`k` tanesi (eşik) parolayı yeniden oluşturur, `k`'dan az paylaşım ise parola hakkında
hiçbir bilgi vermez. `sable recovery-combine`, en az `k` paylaşımdan parolayı yeniden
oluşturur ve parolayı özel bir çıktı dosyasına yazmadan önce kimliğin `.sdrk` dosyasını
açarak doğrular.

Bu **çevrimdışı bir kurtarma yardımcısıdır**: `.sdrk` dosyası ve en az `k` paylaşım yine
de gerekir. Kaybolan `.sdrk` dosyasını kurtarmaz, sunucuya bağlanmaz ve Argon2id ile kimlik
dosyasının bütünlük kontrollerini atlatmaz. `.sdrk` dosyasını veya `k`'dan az paylaşımı
kaybederseniz kimlik kurtarılamaz.

## Kullanım

```sh
# alice.sdrk parolasını 5 paylaşıma, eşik 3 olarak böl
sable recovery-split --key alice.sdrk --passphrase-file parola.txt \
  --shares 5 --threshold 3 --out-dir kurtarma-paylasimlari

# Herhangi 3 paylaşımdan yeniden oluştur ve aynı kimlikle doğrula
sable recovery-combine --key alice.sdrk \
  --share kurtarma-paylasimlari/share-1-of-5.sable-recovery \
  --share kurtarma-paylasimlari/share-3-of-5.sable-recovery \
  --share kurtarma-paylasimlari/share-5-of-5.sable-recovery \
  -o kurtarilan-parola.txt
```

Paylaşım dosyası adları `share-<indeks>-of-<n>.sable-recovery` biçimindedir; yukarıdaki
komut örnektir — dizininizdeki gerçek paylaşım numaralarını kullanın. Her paylaşım dosyası
rastgele set kimliğini ve alıcı kimliğini kaydeder; bu nedenle farklı `recovery-split`
koşularından veya kimliklerden gelen paylaşımlar reddedilir.

Varsayılanlar `--shares 5 --threshold 3`'tür; burada netlik için ikisi de açıkça
verilmiştir. `recovery-split`, `--passphrase-file` verilmezse kimlik parolasını sorar
(TPM mühürlü parola dosyası kabul edilir). `recovery-combine` `--key` ve `--output`
gerektirir; var olan çıktı `--force` olmadan üzerine yazılmaz. Unix'te paylaşım dosyaları
ve kurtarılan parola dosyası `0600` ile yazılır; Windows'ta geçici dosyanın ACL'si
mümkün olduğunca sıkılaştırıldıktan sonra yerine taşınır.

## Tasarım

- **Gizli paylaşım:** AES polinomuyla (`x^8 + x^4 + x^3 + x + 1`) GF(256) üzerinde
  Shamir şeması; parolanın her baytına ayrı ayrı uygulanır. Her paylaşım değerlendirme
  noktası `x` ile parola baytı başına bir bayt saklar. Bu standart bir eşik şemasıdır;
  GF(256) aritmetiği [`src/recovery.rs`](../src/recovery.rs) içinde uygulanır ve yeni
  bağımlılık kullanmaz.
- **Parametreler:** 2–32 paylaşım; eşik 2 ile paylaşım sayısı arasında; parola en az 8
  Unicode skaler değeri ve en fazla 1024 bayt. 2'den az paylaşım veya eşik 1 reddedilir:
  tek paylaşıma bölmek ya da her paylaşımı parolanın kopyası yapmak eşikli kurtarma
  olmaz.
- **Üst veri:** her dosya biçim sürümü, rastgele 16 baytlık set kimliği, 32 hex karakterli
  alıcı kimliği (açık), paylaşım indeksi, eşik, toplam paylaşım sayısı, parola bayt
  uzunluğu ve hex kodlu paylaşım verisini taşır. `recipient` alanı, `.sdrk` dosyasını
  verilen parolayla açmaktan gelir; böylece `recovery-split` önce parolanın doğru
  olduğunu kanıtlar.
- **Paylaşımlarda doğrulayıcı yoktur:** paylaşım dosyalarında **parola hash'i, checksum
  veya anahtar kontrol değeri yoktur**. Böyle bir değer, tek bir paylaşımın sahibine
  çevrimdışı tahmin saldırısı imkânı verir ve `k`'dan az paylaşımın bilgi-teorik
  gizliliğini yok ederdi. Bu nedenle bozuk veya kötü niyetli bir paylaşım kesin bir hata
  yerine yanlış parola üretir; `recovery-combine` bunu `.sdrk` dosyasını açmayı deneyerek
  tespit eder ve parola kimliği açmıyorsa çıktı yazmayı reddeder.
- **Sıkı ayrıştırma:** bilinmeyen veya yinelenen alanlar, eksik alanlar, kanonik olmayan
  hex/ondalık kodlamalar, yanlış sürümler, aralık dışı değerler, tutarsız uzunluklar,
  paylaşım indeksiyle uyuşmayan veri baytı, bitiş işaretinden sonra veri ve 16 KiB'den
  büyük dosyalar reddedilir.
- **Çıktı güvenliği:** paylaşım dosyaları ve kurtarılan parola özel bir geçici dosyaya
  yazılıp yeniden adlandırılır; başarısız birleştirme çıktı bırakmaz. `recovery-combine`,
  kimlik dosyası veya paylaşım dosyalarından biriyle aynı çıktı yolunu reddeder.
- **Paylaşım yenileme yoktur:** `recovery-split` tekrar çalıştırıldığında yeni bir set
  kimliği ve yeni rastgelelik oluşur. Mevcut bir set içinde ileriye dönük yenileme,
  yeniden paylaştırma veya paylaşım iptali yoktur.

## Doğrulama

- **Birim testleri** (`src/recovery.rs`): GF(256) çarpma/ters/dağılma kontrolleri; 2, 3,
  4 ve 32 eşikleriyle baş/son/orta/tüm paylaşım alt kümeleri için bölme-birleştirme;
  Unicode ve 1024 baytlık parolalar; eşiğin altının reddi; karışık set, çapraz kimlik,
  yinelenen indeks ve kurcalanmış paylaşım durumları; bozuk dosya reddi.
- **CLI testleri** ([`tests/recovery.rs`](../tests/recovery.rs)): gerçek `keygen`,
  `encrypt`/`decrypt` ve kurtarma akışı; kurtarılan parolanın bir konteyneri açması;
  kurcalanmış paylaşım, yanlış kimlik, karışık setler, yinelenen paylaşımlar, eksik
  paylaşımlar, hatalı parametreler, güvenli olmayan çıktı yolları, üzerine yazma ve özel
  izin kontrolleri.
- **Bağımsız uygulama çapraz kontrolü:** isteğe bağlı
  [`scripts/check_recovery.py`](../scripts/check_recovery.py), paylaşım dosyalarını
  ayrıştırıp ayrı bir Python GF(256) uygulamasıyla Lagrange interpolasyonu yapar,
  sonucu parolayla karşılaştırır ve CLI'yı çalıştırır; bu bir ikili uygulama kontrolüdür,
  denetim değildir.
- Özellik **bağımsız denetimden veya dış testten** geçmemiştir. GF(256) aritmetiği ve
  Shamir uygulaması v2.6.0'da eklenen depo içi koddur; sabit zamanlılık veya yan kanal
  iddiası yoktur ve paylaşım dosyaları donanımla korunmaz.

## Sınırlar — bunu okuyun

- **Servis veya escrow değildir.** Kurtarma sunucusu, yönetici geçersiz kılması, anahtar
  saklayıcı, eşik imzası, HSM veya KMS entegrasyonu yoktur. Paylaşımları kendiniz
  saklar ve dağıtırsınız.
- **Paylaşımlar hassastır.** Herhangi `k` paylaşım parolayla eşdeğerdir. Eşiğin altındaki
  tek paylaşım, şemanın varsayımları altında parola hakkında bilgi vermez; ancak yine de
  anahtar malzemesidir, diğerlerinden ve `.sdrk` dosyasından ayrı saklanmalıdır.
- **Parola yine de güçlü olmalıdır.** Eşikli paylaşım parola entropisini artırmaz. Zayıf
  bir parola, kurtarma paylaşımlarından bağımsız olarak `.sdrk` dosyasından tahmin
  edilebilir.
- **Parolayı değiştirmek paylaşımları geçersiz kılar.** `sable passwd` sonrasında eski
  paylaşımlar eski parolayı oluşturur; bu parola kimliği açmaz. `recovery-split` işlemini
  yeniden çalıştırın.
- **Şemada bütünlük veya doğrulanabilirlik yoktur.** Kurcalanmış bir paylaşım yanlış
  parola ürettiği için kurtarma `.sdrk` kontrolünde başarısız olur. Hangi paylaşımın
  bozuk olduğunu anlamanın yolu, hile tespiti veya doğrulanabilir gizli paylaşım yoktur.
  Tam `k` paylaşım veya güvendiğiniz paylaşımlar kullanın; `k`'dan fazla paylaşım
  verirseniz sağlanan tüm paylaşımlar interpolasyona katılır.
- **Çok fazlasını kaybederseniz kurtarma yoktur.** `k`'dan az paylaşım, kaybolmuş veya
  bozulmuş `.sdrk` ya da paylaşım seti olmadan unutulmuş parola kurtarılamaz. Arka kapı
  yoktur.
- **Paylaşımlar kimlik dosyasını içermez.** `.sdrk` dosyasını ayrıca yedekleyin; kurtarma
  seti onun yedeği değildir.
- Beta / Experimental; bağımsız denetim yok. Bkz. [KEY_MANAGEMENT](KEY_MANAGEMENT.md),
  [SECURITY](../SECURITY.md) ve [THREAT_MODEL](THREAT_MODEL.md).
