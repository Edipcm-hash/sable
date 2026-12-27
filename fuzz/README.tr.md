# Fuzz hedefleri

> [English](README.md) | **Türkçe**

`fuzz/` crate'i, Sable'ın ayrıştırma ve şifre çözme katmanına yönelik güvenilmeyen
girdiler için libFuzzer hedeflerini içerir:

- `inspect` — kapsayıcı başlığının ayrıştırılması.
- `decrypt` — üretilmiş bir alıcı kimliğine karşı eksiksiz v1/v2 kapsayıcı işlemesi.
- `public_keys` — alıcı ve imzalayan anahtarları için ham/metin biçimindeki açık anahtarların kodunun çözülmesi.
- `identity` — parola gerektirmeyen `.sdrk` başlığı ayrıştırması (`inspect_identity_header`).
- `verify` — şifre çözmeden v2 imza doğrulaması (`verify_signature`).
- `valid_mutations` — fuzz girdisini sabit, geçerli bir imzalı v2 konteynerin baytları
  üzerine XOR mutasyonu olarak uygular ve `inspect`, `verify_signature`,
  `decrypt_with_info` yollarını çalıştırır; girdinin ilk `container.len()` baytı
  kullanılır. Tamamen rastgele girdinin nadiren ulaştığı ayrıştırma/AEAD yollarına
  ulaşmayı amaçlar. Manifest onu bir `[[bin]]` hedefi olarak kaydeder.
- `valid_structural` — fuzz girdisini sabit, geçerli bir imzalı v2 konteyner üzerinde
  *yapısal* mutasyon olarak yorumlar. 0. bayt işlemi seçer: kesme, bir bayt ekleme,
  bir aralığı silme, bir aralığı çoğaltma, iki bitişik aralığı takas etme veya bir
  aralığı XOR'lama; kalan baytlar konum/uzunluk/değer türetir (tüm aritmetik
  sınırlanmış ve doyurucudur; panik yok). Yalnızca XOR yapan `valid_mutations`'ın
  üretemediği, uzunluk değiştiren bozulma sınıflarını hedefler ve ardından aynı
  `inspect`, `verify_signature`, `decrypt_with_info` denetimlerini çalıştırır.

Yerel olarak çalıştırma (nightly araç zinciri ve `cargo-fuzz` gerekir; Linux/macOS veya Windows MSVC):

```powershell
cargo install cargo-fuzz --locked
cargo +nightly fuzz run inspect fuzz/corpus_seed/inspect
cargo +nightly fuzz run decrypt fuzz/corpus_seed/decrypt
cargo +nightly fuzz run public_keys fuzz/corpus_seed/public_keys
cargo +nightly fuzz run identity fuzz/corpus_seed/identity
cargo +nightly fuzz run verify fuzz/corpus_seed/verify
cargo +nightly fuzz run valid_mutations fuzz/corpus_seed/valid_mutations
cargo +nightly fuzz run valid_structural fuzz/corpus_seed/valid_structural
```

## Son koşu

27 Aralık 2026'da çoklu-OS workflow koşusu `52032046784`, yedi hedefin tamamını
Ubuntu, macOS ve Windows'ta **hedef başına 180 saniye** çalıştırdı. Bu zamanlı bir
koşu; sürekli/uzun kampanya değil. Daha uzun zamanlanmış koşuların birikmesi gerekiyor.

## Seed corpus

`fuzz/corpus_seed/`, hedef başına bir dizin olacak şekilde depoya eklenmiş (commit'li)
bir seed corpus'tur. Deponun derlenmiş `target/debug/sable.exe` binary'siyle, tek
kullanımlık bir kimlikten üretildi (yalnızca bu corpus'un kullandığı parola:
`corpus-passphrase-123`):

- `public_keys/seed.sdrpub` (alıcı anahtarı) ve `public_keys/seed.sigpub` (imza anahtarı);
- `identity/seed.sdrk` (parola korumalı kimlik) ve `identity/seed.sdrpub`;
- `inspect/`, `decrypt/`, `verify/`, `valid_mutations/`, `valid_structural/` içinde:
  - `seed-1.sdr` — 3 KiB'lık metin yükünün imzasız v1 konteyneri;
  - `seed-2.sdr` — aynı yükün imzalı v2 konteyneri;
  - `seed-3.sdr` … `seed-5.sdr` — üç farklı noktadan kesik kopyalar
    (v1'in %25'i, v2'nin ilk 8 baytı, v2'nin %75'i).

Workflow her `cargo +nightly fuzz run` çağrısına başlangıç corpus'u olarak
`fuzz/corpus_seed/$target` dizinini geçirir; böylece kampanyalar geçerli yapılardan
başlar. Corpus'u yeniden üretmek için (derlenmiş `target/debug/sable.exe` gerekir):

```powershell
# depo kökünden; TEMP/TMP çalışma alanının içinde olmalı
$work = Join-Path $PWD 'target\corpus-work'
New-Item -ItemType Directory -Force $work, (Join-Path $PWD 'target\tmp') | Out-Null
$env:TEMP = Join-Path $PWD 'target\tmp'; $env:TMP = $env:TEMP
Set-Content -NoNewline -Path (Join-Path $work 'passphrase.txt') -Value 'corpus-passphrase-123'
$unit = "sable fuzz corpus payload 0123456789 ABCDEFGHIJKLMNOPQRSTUVWXYZ`n"
$sb = [System.Text.StringBuilder]::new()
while ($sb.Length -lt 3072) { [void]$sb.Append($unit) }
[System.IO.File]::WriteAllText((Join-Path $work 'payload.txt'), $sb.ToString().Substring(0, 3072))
Push-Location $work
..\..\target\debug\sable.exe keygen --out alice.sdrk --public-out alice.sdrpub --signer-public-out alice.sigpub --passphrase-file passphrase.txt
..\..\target\debug\sable.exe encrypt payload.txt --to alice.sdrpub --output v1.sdr
..\..\target\debug\sable.exe encrypt payload.txt --to alice.sdrpub --sign alice.sdrk --passphrase-file passphrase.txt --output v2.sdr
$v1 = [System.IO.File]::ReadAllBytes('v1.sdr')
$v2 = [System.IO.File]::ReadAllBytes('v2.sdr')
[System.IO.File]::WriteAllBytes('truncated-1.sdr', $v1[0..([math]::Floor($v1.Length * 0.25) - 1)])
[System.IO.File]::WriteAllBytes('truncated-2.sdr', $v2[0..7])
[System.IO.File]::WriteAllBytes('truncated-3.sdr', $v2[0..([math]::Floor($v2.Length * 0.75) - 1)])
Pop-Location
# sonra dosyaları yukarıda açıklandığı gibi fuzz\corpus_seed\<hedef>\ altına kopyalayın
```

Çoklu-OS workflow (`.github/workflows/fuzz.yml`), yedi hedefin tamamı için Ubuntu,
macOS ve Windows runner'larını çalıştırır: haftalık zamanlamayla varsayılan hedef
başına 180 s, manuel çağrıda daha uzun süre seçilebilir; corpus/crash artefaktları
yüklenir. Workflow sabit `cargo-fuzz 0.13.2` kurar. Commit'li seed corpus her
çalıştırmada başlangıç corpus'u olarak verilir; haftalık corpus'un çalıştırmalar
arasında saklanıp geri yüklenmesi bilinen bir TODO'dur (workflow'daki yoruma bakın).

`cargo-fuzz`, libFuzzer çalışma zamanını şu anda bu deponun yerel
`x86_64-pc-windows-gnu` geliştirme araç zinciriyle bağlayamıyor; workflow Windows ayağı
için MSVC runner kullanır. `tests/robustness.rs` içindeki deterministik
mutasyon testleri, desteklenen tüm CI platformlarında hafif bir regresyon ağı olarak
çalışır; kapsam güdümlü fuzzing'in yerini tutmazlar.

Seed corpus (`fuzz/corpus_seed/`) git'e commit'lenir; fuzzing'in ürettiği `corpus/`
ve `artifacts/` dizinleri yine yok sayılır. `fuzz/.gitignore`, depo kökündeki
`*.sdr` / `*.sdrk` / `*.sdrpub` yok sayma desenlerine karşı `corpus_seed/` dizinini
yeniden dahil eder.
