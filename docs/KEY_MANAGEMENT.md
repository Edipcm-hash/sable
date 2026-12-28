# Anahtar yönetimi ve operasyon

> **Türkçe** | [English](KEY_MANAGEMENT.en.md)

**Kapsam:** Sable v2.6.0 (Beta / Experimental). 28 Aralık 2026.

Bu rehber Sable anahtarlarının, imzalayan parmak izlerinin ve yerel güven deposunun
nasıl ele alınması gerektiğini anlatır. Mevcut komutları ve sınırlarını açıklar; bir
denetim, uyumluluk eşlemesi veya anahtar yönetimi standardı değildir.

## 1. Dosyalar ve içerikleri

`sable keygen --out alice.sdrk` üç dosya yazar:

| Dosya | İçerik | Paylaşılır mı? |
|---|---|---|
| `alice.sdrk` | Parolayla korunan (Argon2id + AES-256-GCM) gizli alıcı ve imzalayan anahtarları | Hayır |
| `alice.sdrpub` | Açık alıcı anahtarı | Evet |
| `alice.sigpub` | Açık imzalayan anahtarı | Evet |

- Parola `.sdrk` dosyasını diskte korur. Unutulursa anahtarlara erişim de kaybolur;
  kurtarma yolu veya arka kapı yoktur.
- Açık anahtarın SHA-256 parmak izi `sable identity <dosya> --json` ile görülür.
  Parmak izi, anahtarın ayrı bir kanaldan kontrol edilmesinin yerine geçmez.
- `.sdrk`, parola dosyaları ve çözülmüş çıktı hassas kabul edilmelidir. Sable'ın
  sayfa kilitleme ve zeroize davranışı en iyi çabadır; işletim sistemi, swap,
  hibernation ve çökme dökümleri Sable'ın kontrolünde değildir.
- Anahtar yedeği `.sdrk` dosyasını ve parolasını birlikte kapsamalıdır; bunları ayrı
  yerlerde (ör. parola yöneticisi veya çevrimdışı şifreli bir disk) saklayın. Parolayla
  aynı yerde tutulan yedek, makine hırsızlığına karşı koruma sağlamaz.
- TPM mühürlü parola dosyası (`*.tpm`, bkz. [TPM](TPM.md)) isteğe bağlı, makineye
  bağlı bir parola kopyasıdır; yedek veya kurtarma mekanizması değildir. Asıl parolayı
  ayrıca saklayın; TPM temizlenirse veya dosya başka makineye taşınırsa mühürlü dosya
  çalışmaz.

## 2. Parmak izleri ve yerel güven deposu

Sable'da PKI, CA, anahtar sunucusu veya keşif hizmeti yoktur. Güven açıkça kurulur:

1. Açık anahtarı güvendiğiniz bir kanaldan alın.
2. Parmak izini ayrı bir kanaldan elde edilen değerle karşılaştırın.
3. Her komutta `--from <sigpub>` ile sabitleyin veya yerel depoya ekleyin:

```powershell
sable trust add alice.sigpub --label "Alice - release signer"
sable trust list --json
sable trust check alice.sigpub --json
sable verify file.sable --trusted
sable decrypt file.sable --key bob.sdrk --trusted
```

- `--trusted`, parmak izi yerel depoda olan geçerli bir imza ister. `--from` tek bir
  açık imzalayan anahtarını sabitler. `inspect` imzayı hiç doğrulamaz.
- `sable trust remove <64-hex-parmak-izi>` yerel kaydı kaldırır. Kaydı kaldırmak eski
  dosyaları geçersiz kılmaz ve diğer kullanıcılara bildirim göndermez.
- Depo sekme ayraçlı bir dosyadır. Varsayılan yol Windows'ta
  `%APPDATA%\sable\trusted_signers.tsv`, Unix'te
  `$XDG_CONFIG_HOME/sable/trusted_signers.tsv` veya
  `~/.config/sable/trusted_signers.tsv` olur. `SABLE_TRUST_STORE` ile değiştirilebilir.
- Deponun imzası veya TPM koruması yoktur. Sable dosya izinlerini yazarken kısıtlar
  (Unix'te 0600; Windows'ta mümkün olduğunda yalnızca sahibi), bozuk depoyu hatalı
  satırları atlamak yerine reddeder. Bu dosyayı yazabilen yerel bir saldırgan güvendiğiniz
  listeyi değiştirebilir.
- Sable'da yerleşik dışa/içe aktarma alt komutu yoktur. `scripts/trust_store.py` kontrollü
  yardımcılar sunar: `check [--store PATH]`, `export OUTPUT [--force]`,
  `import INPUT [--replace]` ve `--self-test`. İçe aktarma her kaydı doğrular, parmak
  izine göre birleştirir (içe aktarılan etiket kazanır) veya depoyu değiştirir, atomik
  yazar ve dosya izinlerini kısıtlar. Parmak izlerinin gerçekliğini kanıtlamaz. Dosyayı
  güvenilir bir kanaldan taşıyın, inceleyin ve kopyalanan depoya güvenmeden önce parmak
  izlerini yeniden kontrol edin.

## 3. Rutin iş akışı

- **İmzalayan ekleme:** parmak izini ayrı kanaldan doğrulayın, `.sigpub` dosyasını
  ekleyin, `sable trust check` ve bilinen imzalı bir dosyayla deneyin.
- **İmzalama:** mümkünse imzalama için ayrı bir kimlik kullanın. İmzalayan anahtar
  malzemesi alıcı anahtarıyla aynı `.sdrk` dosyasındadır; bu dosyayı korumak iki rolü
  birlikte korur.
- **Şifreleme:** bir `.sdrpub` kullanmadan önce alıcının parmak izini kontrol edin.
  Tek anahtar kaybına dayanıklı olması gereken dosyaları birden fazla alıcıya şifreleyin;
  herhangi biri çözebilir, bu da dosyayı okuyabilecek kişi sayısını artırır.
- **Doğrulama:** `--from` veya `--trusted` kullanın; `inspect` çıktısındaki
  `signature_present` değerini doğrulama saymayın. Otomasyon gerekiyorsa `verify` veya
  `decrypt` JSON sonucunu kullanın.
- **Geçici dosyalar:** çözülmüş çıktıyı ve parola dosyalarını uygun işletim sistemi
  erişim denetimi olan bir birimde tutun ve iş bitince kaldırın. `--passphrase-file`
  Windows DACL izinlerini denetler; diğer dosyalar otomatik silinmez.

## 4. Rotasyon

Otomatik rotasyon protokolü, anahtar geçiş imzası veya son kullanma alanı yoktur.

**İmzalayan anahtarının rotasyonu:**

1. `sable keygen --out NEW.sdrk` ile yeni kimlik üretin; geçiş bitene kadar eski
   anahtarı saklayın.
2. `NEW.sigpub` ve parmak izini öncekiyle aynı güvenilir kanaldan yayınlayın.
3. Alıcılar parmak izini doğrulasın, `sable trust add NEW.sigpub` çalıştırsın ve hazır
   olduklarında eski parmak izini `sable trust remove <eski>` ile kaldırsın.
4. Eski anahtarla imzalanmış dosyalar yalnızca politika gerektirdiği sürece kabul
   edilsin; bu dosyaları doğrulamak için eski açık anahtar gerekir.
   `sable verify --from OLD.sigpub` ile açıkça sabitlenebilir.

**Alıcı anahtarının rotasyonu (`sable rekey`):**

1. Yeni bir alıcı kimliği üretin ve `NEW.sdrpub` dosyasını güvenilir kanaldan dağıtın.
2. Mevcut konteyneri yeni alıcı (ve istenirse yeni imzalayan) için düz metni elle
   ele almadan yeniden şifreleyin:

   ```sh
   sable rekey rapor.sdr --key OLD.sdrk --passphrase-file OLD_PASS \
     --to NEW.sdrpub --sign SIGNER.sdrk --sign-passphrase-file SIGNER_PASS \
     -o rapor.yeni.sdr
   ```

   `rekey` eski konteyneri çözüp doğrular, çıktı dizininde geçici bir düz metin
   dosyasına yazar (Windows'ta yalnız geçerli kullanıcı ACL'si), sonra yeni alıcılar
   için taze CEK, dosya kimliği ve nonce önekiyle yeniden şifreler. Yalnız başlığı
   sarmalama değil, tam yeniden şifrelemedir. Geçici düz metin hem başarıda hem hatada
   silinir; unlink güvenli silme değildir.
3. İmzalı (v2) girdi için yeni konteynerde `--sign` zorunludur; olmadan rekey gönderen
   imzasını sessizce düşürmez. `--allow-unsigned` açıkça v1 imzasız çıktıya dönüştürür.
   `--from` / `--trusted` eski göndereni sabitleyebilir/zorunlu kılabilir; yeni çıktı
   yeni `--sign` anahtarıyla imzalanır.
4. SSH Ed25519 eski/yeni alıcılar `--ssh-key` / `-R` ile çalışır; yeni SSH yolu yine
   classical-only'dir (X25519, ML-KEM yok).
5. Yeni dosyalar dağıtılıp doğrulandıktan sonra eski şifreli kopyaları silin. Eski açık
   anahtarı güven deposundan kaldırmak erişimi **iptal etmez**; eski `.sdrk` dosyasına
   sahip olan kişi eski şifreli metni açmaya devam eder.

**Kimlik parolasını değiştirme (`sable passwd`):**

```sh
sable passwd --key alice.sdrk --old-passphrase-file eski.txt --new-passphrase-file yeni.txt
```

Bu, kimliği eski parolayla okur ve **aynı anahtarları** yeni salt ve Argon2id
parametreleriyle yeniden mühürler; `.sdrpub`, `.sigpub` ve parmak izleri değişmez.
Yeni dosya özel bir geçici dosyaya yazılır ve eskisinin yerine atomik geçer; yanlış
eski parola dosyayı değiştirmez. `.sdrk` dosyası kopyalandıysa yardımcı olmaz; parola
değiştirme yalnız henüz kopyalanmamış dosyayı korur. Değiştirmeden önce test edilmiş
bir yedek tutun; parola kurtarma yoktur.

**TPM mühürlü parola (`sable tpm-seal`, isteğe bağlı):**

```sh
sable tpm-seal --key alice.sdrk --passphrase-file parola.txt -o alice.sdrk.tpm
sable decrypt rapor.sdr --key alice.sdrk --passphrase-file alice.sdrk.tpm -o rapor.txt
```

Mühürlü dosya `--passphrase-file` kabul edilen her yerde kullanılabilir. Parolayı
yerel TPM 2.0'e yalnız donanım varlığıyla mühürler (PIN/biyometrik istem yoktur);
bu nedenle makineye bağlı bir kolaylıktır, yerel kötü amaçlı yazılıma karşı koruma
değildir. Sable anahtarlarını donanım destekli yapmaz ve 64 baytlık parolalarla
sınırlıdır. `sable passwd` sonrası eski TPM dosyası geçersizdir: yeni parolayı yeniden
mühürleyin. TPM temizlenirse veya dosya kaybolursa diye asıl parolayı yedekte tutun.
Ayrıntılar ve sınırlar: [TPM](TPM.md).

## 5. İptal ve güven ihlali

- Sable'da sertifika iptal listesi, OCSP, gossip veya anahtar şeffaflık günlüğü yoktur.
- İmzalayan iptali yereldir: her kullanıcı parmak izini kendi deposundan kaldırmalıdır.
  Anlık bildirim, son kullanma veya otomatik güncelleme yoktur.
- Teslim edilmiş dosyalar için alıcı anahtarı iptal edilemez. Bir alıcının `.sdrk`
  dosyası açığa çıktıysa alıcıları değiştirin ve önceki dosyaları o anahtarı ele geçiren
  kişiye açık kabul edin.
- İmzalayan anahtarı açığa çıktıysa onu kabul etmeyi durdurun (her doğrulayıcıda
  `trust remove`), yeni parmak izini ayrı kanaldan yayınlayın ve eski imzaya bağlı
  malzemeyi yeniden imzalayın.
- Yalnızca parola açığa çıktıysa ve `.sdrk` kopyalanmadıysa yeni kimliğe geçin ve
  eskisini kaldırın; yalnızca parola açığa çıktıysa `sable passwd` mevcut dosyanın
  parolasını da değiştirebilir. `.sdrk` kopyalandıysa parolayı değiştirmek yardımcı
  olmaz.
- Sable anahtarın kopyalandığını veya yerel deponun değiştirildiğini algılayamaz.

## 6. Kayıp ve kurtarma

- Kurtarma servisi, escrow servisi, kurtarma anahtarı, yönetici istisnası veya eşik
  imzası yoktur. **Çevrimdışı eşikli kurtarma paylaşımları** (`recovery-split` /
  `recovery-combine`, v2.6.0) parolayı `n` paylaşıma bölebilir; herhangi `k` tanesi
  parolayı yeniden oluşturur. Yine de `.sdrk` dosyası gerekir ve bu paylaşımlar onun
  yedeği değildir. Bkz. [RECOVERY](RECOVERY.md).
- Bir `.sdrk` dosyasının tüm kopyaları ve parolası kaybolursa o alıcıya şifrelenmiş
  dosyalar Sable ile açılamaz. Tek kurtarma planı test edilmiş bir yedektir.
- `sable quickstart` yalnızca tek kullanımlık test malzemesi üretir; çıktısını yeniden
  kullanmayın.
- Bir yedeğe güvenmeden önce `.sdrk` ve parolayla başka bir dizin veya makinede geri
  yükleme provası yapın; ilgili açık anahtarları da erişilebilir tutun.
- TPM mühürlü parola dosyası yedek değildir: TPM temizlenir, değiştirilir veya dosya
  başka makineye taşınırsa açılamaz. Bu durumda `.sdrk` dosyasını açmak için asıl
  parola yine gerekir.

**Mevcut araçlarla escrow:** yerleşik bir escrow servisi yoktur; parola korumalı bir
`.sdrk` Sable'ın kendisiyle bir veya daha fazla kurtarma alıcısına yedeklenebilir:

```sh
sable encrypt alice.sdrk --to recovery.sdrpub --sign alice.sdrk --armor -o alice.sdrk.escrow
sable decrypt alice.sdrk.escrow --key recovery.sdrk --from alice.sigpub -o alice.sdrk
```

Escrow konteynerini, kurtarma kimliğini ve asıl parolayı ayrı güvenilir yerlerde tutun.
Escrow kayıp parolayı **kurtarmaz**: `.sdrk` yükü yine parola korumalıdır. Kayıp veya
bozuk anahtar dosyasını kurtarır. Kurtarma sonrasında `rekey` ile şifreli metinler
döndürülebilir.

**Eşikli kurtarma paylaşımları (`recovery-split` / `recovery-combine`, v2.6.0):** kimlik
parolası 2–32 paylaşıma bölünebilir; eşik 2 veya daha büyüktür ve paylaşımlar ayrı
yerlerde saklanır. Eşik sayıda paylaşım ve aynı `.sdrk` dosyası parolayı yeniden
oluşturup doğrular:

```sh
sable recovery-split --key alice.sdrk --passphrase-file parola.txt \
  --shares 5 --threshold 3 --out-dir kurtarma-paylasimlari
sable recovery-combine --key alice.sdrk --share kurtarma-paylasimlari/share-1-of-5.sable-recovery \
  --share kurtarma-paylasimlari/share-3-of-5.sable-recovery \
  --share kurtarma-paylasimlari/share-5-of-5.sable-recovery -o kurtarilan-parola.txt
```

Her paylaşımda parola hash'i veya doğrulayıcı yoktur; bu nedenle `k`'dan az paylaşım
parola hakkında bilgi vermez. Kurcalama yalnız yeniden oluşturulan parolanın `.sdrk`
dosyasını açamamasıyla tespit edilir. Paylaşımlar hassastır: herhangi `k` tanesi
parolayla eşdeğerdir. Bu çevrimdışı bir yardımcıdır, kurtarma servisi değildir; bir set
içinde paylaşım yenileme yoktur ve **parolayı `passwd` ile değiştirmek mevcut paylaşımları
geçersiz kılar** (sonrasında yeniden bölün). Ayrıntılar ve sınırlar:
[RECOVERY](RECOVERY.md).

## 7. Sağlanmayanlar

- HSM, akıllı kart, donanım destekli Sable anahtarları, Windows Hello/biyometrik
  kullanıcı varlığı politikası, FIDO2/passkey veya KMS entegrasyonu. (TPM 2.0 mühürlü
  **parola** seçeneği vardır; Sable anahtar işlemlerini donanımda yapmaz.)
- PKI, anahtar dizini, keşif hizmeti veya otomatik güven yenileme.
- İmzalayan iptal listeleri, son kullanma, rotasyon bildirimleri veya anahtar şeffaflığı.
- Kurtarma servisi, yönetilen escrow, eşik imzaları, otomatik paylaşım yenileme veya
  yeniden paylaştırma, paylaşım iptali, doğrulanabilir gizli paylaşım, çok faktörlü alıcı
  politikası veya kurumsal onay akışı. (Çevrimdışı N-of-K parola kurtarma paylaşımları
  vardır; bkz. [RECOVERY](RECOVERY.md).)
- Otomatik zamanlanmış rotasyon, kurtarma veya `.sdrk` yedekleme.
- Bu prosedürlerin veya uygulamanın bağımsız denetimi.

Bunlar v2.0 kapsamının dışında bırakıldı. Gerekiyorsa güven deposunu kopyalayarak taklit
edilmek yerine yeni bir tasarım kalemi olarak ele alınmalıdır.

## 8. Runbook'ta tutulması gerekenler

Sable'a dayanan bir kurulumda en az şunlar kaydedilmelidir:

- hangi anahtar dosyası ve parmak izinin hangi role ve kişiye ait olduğu;
- `.sdrk` yedeklerinin ve parolaların nerede durduğu, kimin geri yükleyebildiği;
- güvenilen imzalayan listesi ve her parmak izinin hangi kanaldan doğrulandığı;
- `trust add` ve `trust remove` işlemlerini kimin yapabileceği ve bu değişikliklerin nasıl
  incelendiği;
- eski dosyaları doğrulamak veya çözmek için hangi anahtarların saklanması gerektiği;
- çevrimdışı bir kurtarma paylaşım seti olup olmadığı, eşiği, paylaşımların nerede
  durduğu ve kimde olduğu; her parola değişikliğinden sonra yeniden bölme;
- Sable'da yerleşik son kullanma olmasa da bir geri yükleme provası ve rotasyon planı.

Ayrıca bakınız: [README](../README.tr.md), [SECURITY](../SECURITY.md),
[TPM](TPM.md), [RECOVERY](RECOVERY.md), [THREAT_MODEL](THREAT_MODEL.md),
[COMPATIBILITY](COMPATIBILITY.md).
