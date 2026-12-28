//! Sable komut satırı arayüzü.

#![forbid(unsafe_code)]

use std::fmt;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use sable::armor;
use sable::container::{
    encrypt, encrypt_signed, inspect, verify_signature, CHUNK_SIZE, SIGNED_FORMAT_VERSION,
    SUITE_HYBRID_X25519_MLKEM768_AES256GCM, SUITE_X25519_SSH_ED25519_AES256GCM,
};
use sable::identity::{
    read_identity_file, read_public_key_file, seal_identity, write_identity_file,
    write_public_key_file, Identity, IdentityFileParams, RecipientPublic, RECIPIENT_PUBLIC_LEN,
};
use sable::signing::{
    read_signer_public_file, write_signer_public_file, SignerPublic, SIGNER_PUBLIC_LEN,
    SIGNER_PUBLIC_TEXT_PREFIX,
};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

const WARNING: &str = concat!(
    "UYARI: Sable v",
    env!("CARGO_PKG_VERSION"),
    " Beta / Experimental'dır; biçimler deneysel olup değişebilir; bağımsız denetim ve dış test yok; üretimde kullanmayın."
);
const STATUS: &str = "Beta / Experimental";

#[derive(Parser)]
#[command(
    name = "sable",
    version = concat!(env!("CARGO_PKG_VERSION"), " (Beta / Experimental)"),
    about = "Sable — hibrit kuantum sonrası dosya şifreleme (Beta / Experimental)",
    long_about = concat!(
        "Sable: X25519 + ML-KEM-768 hibrit anahtar kapsülleme, HKDF-SHA-256, ",
        "AES-256-GCM parçalı akış şifreleme, Argon2id korumalı kimlikler ",
        "ve isteğe bağlı Ed25519 + ML-DSA-65 gönderen imzası.\n\n",
        "UYARI: Sable v",
        env!("CARGO_PKG_VERSION"),
        " Beta / Experimental: biçimler deneysel olup değişebilir; bağımsız denetim yok; üretimde kullanmayın."
    )
)]
#[command(
    after_help = "Örnekler:\n  sable doctor\n  sable quickstart\n  sable keygen --out alice.sdrk\n  sable passwd --key alice.sdrk --old-passphrase-file eski.txt --new-passphrase-file yeni.txt\n  sable tpm-seal --key alice.sdrk --passphrase-file eski.txt -o alice.sdrk.tpm\n  sable encrypt belge.txt --to alice.sdrpub\n  sable encrypt belge.txt --to alice.sdrpub --sign alice.sdrk\n  sable decrypt belge.txt.sdr --key alice.sdrk --from alice.sigpub\n  sable rekey belge.txt.sdr --key alice.sdrk --to bob.sdrpub --sign alice.sdrk -o yeni.sdr\n  sable age-encrypt belge.txt -r age1... -o belge.txt.age\n  sable age-encrypt belge.txt -r age1... --armor -o belge.txt.age\n  sable age-encrypt belge.txt --ssh-key id_ed25519.pub -o belge.txt.age\n  sable age-encrypt belge.txt --passphrase-file parola.txt -o belge.txt.age\n  sable age-decrypt belge.txt.age --age-identity age-key.txt -o belge.txt\n  sable age-decrypt belge.txt.age --passphrase-file parola.txt -o belge.txt\n  sable openpgp-encrypt belge.txt --recipient alice.asc -o belge.txt.gpg\n  sable openpgp-encrypt belge.txt --recipient alice.asc --sign-key alice.sec.asc -o belge.txt.gpg\n  sable openpgp-encrypt belge.txt --symmetric --message-passphrase-file parola.txt -o belge.txt.gpg\n  sable openpgp-decrypt belge.txt.gpg --key alice.sec.asc -o belge.txt\n  sable openpgp-decrypt belge.txt.gpg --key alice.sec.asc --verify-key alice.asc -o belge.txt\n  sable openpgp-decrypt belge.txt.gpg --symmetric --passphrase-file parola.txt -o belge.txt\n  sable openpgp-verify imzali.asc --key alice.asc -o duz.txt\n  sable openpgp-verify belge.txt --key alice.asc --signature belge.txt.sig\n  sable openpgp-sign belge.txt --key alice.sec.asc --armor -o belge.txt.sig.asc\n  sable openpgp-sign not.txt --key alice.sec.asc --clearsign -o not.asc\n  sable recovery-split --key alice.sdrk --passphrase-file parola.txt --shares 5 --threshold 3 --out-dir paylasimlar\n  sable recovery-combine --key alice.sdrk --share paylasimlar/share-1-of-5.sable-recovery --share paylasimlar/share-2-of-5.sable-recovery --share paylasimlar/share-3-of-5.sable-recovery -o kurtarilan-parola.txt\n  sable verify belge.txt.sdr --from alice.sigpub\n  sable inspect belge.txt.sdr --json"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Kurulum ve ortam sorunlarını kontrol eder
    Doctor(DoctorArgs),
    /// Geçici bir klasörde şifrele → imzala → doğrula → çöz turunu çalıştırır
    Quickstart,
    /// Yerel güvenilir imzalayan (trust store) deposunu yönetir
    Trust(TrustArgs),
    /// Yeni bir kimlik üretir (gizli .sdrk, açık .sdrpub, imza açık .sigpub)
    Keygen(KeygenArgs),
    /// Gizli anahtar dosyasının parolasını yerinde değiştirir
    Passwd(PasswdArgs),
    /// Bir dosyayı bir veya daha fazla alıcı için şifreler
    Encrypt(EncryptArgs),
    /// Bir Sable konteynerini kimliğinizle çözer
    Decrypt(DecryptArgs),
    /// Çözer ve içeriği yeni alıcılar için taze anahtarla yeniden şifreler
    Rekey(RekeyArgs),
    /// age v1 biçiminde şifreler (X25519, ssh-ed25519 veya scrypt parola)
    AgeEncrypt(AgeEncryptArgs),
    /// age v1 dosyasını açar (X25519, ssh-ed25519 veya scrypt parola)
    AgeDecrypt(AgeDecryptArgs),
    /// OpenPGP mesajını alıcı sertifikalarına şifreler (SEIPD v1, AES-256); --sign-key ile imzalar
    OpenpgpEncrypt(OpenPgpEncryptArgs),
    /// OpenPGP mesajını gizli anahtarla çözer; --verify-key ile gömülü imzayı doğrular
    OpenpgpDecrypt(OpenPgpDecryptArgs),
    /// OpenPGP imzalı mesajı/clearsigned metni veya ayrık imzayı doğrular
    OpenpgpVerify(OpenPgpVerifyArgs),
    /// OpenPGP ayrık imzası, clearsigned metin veya imzalı mesaj üretir
    OpenpgpSign(OpenPgpSignArgs),
    /// Gizli anahtar parolasını yerel TPM 2.0 ile mühürler
    TpmSeal(TpmSealArgs),
    /// Gizli anahtar parolasını eşikli kurtarma paylaşımlarına böler (çevrimdışı Shamir)
    RecoverySplit(RecoverySplitArgs),
    /// Eşik sayıda kurtarma paylaşımından kimlik parolasını yeniden oluşturur
    RecoveryCombine(RecoveryCombineArgs),
    /// Bir v2 konteynerin gönderen imzasını parola/anahtar olmadan doğrular
    Verify(VerifyArgs),
    /// Bir konteynerin parola gerektirmeyen başlık özetini gösterir
    Inspect {
        /// İncelenecek .sdr dosyası
        input: PathBuf,
        /// İnsan metni yerine kararlı, makine okunur JSON yaz
        #[arg(long)]
        json: bool,
    },
    /// Bir açık anahtar dosyasının alıcı kimliğini ve parmak izini gösterir
    Identity {
        /// Açık anahtar dosyası (.sdrpub)
        key: PathBuf,
        /// İnsan metni yerine kararlı, makine okunur JSON yaz
        #[arg(long)]
        json: bool,
    },
}

#[derive(Args)]
struct KeygenArgs {
    /// Gizli anahtar dosyası (.sdrk olarak yazılır)
    #[arg(long, value_name = "DOSYA")]
    out: PathBuf,
    /// Açık anahtar dosyası (varsayılan: --out ile aynı ad, .sdrpub uzantılı)
    #[arg(long, value_name = "DOSYA")]
    public_out: Option<PathBuf>,
    /// İmza açık anahtarı dosyası (varsayılan: açık anahtar adından .sigpub uzantılı)
    #[arg(long, value_name = "DOSYA")]
    signer_public_out: Option<PathBuf>,
    /// Parolayı etkileşimsiz okumak için dosya yolu (otomasyon/test)
    #[arg(long, value_name = "DOSYA")]
    passphrase_file: Option<PathBuf>,
    /// Argon2id bellek maliyeti (KiB)
    #[arg(long, default_value_t = 19_456, value_name = "KIB")]
    argon_mem_kib: u32,
    /// Argon2id yineleme sayısı
    #[arg(long, default_value_t = 2, value_name = "N")]
    argon_t: u32,
    /// Argon2id paralellik derecesi
    #[arg(long, default_value_t = 1, value_name = "N")]
    argon_p: u32,
}

#[derive(Args)]
struct PasswdArgs {
    /// Gizli anahtar dosyası (.sdrk)
    #[arg(long, short = 'k', value_name = "ANAHTAR")]
    key: PathBuf,
    /// Mevcut parolayı dosyadan oku (otomasyon/test)
    #[arg(long, value_name = "DOSYA")]
    old_passphrase_file: Option<PathBuf>,
    /// Yeni parolayı dosyadan oku (otomasyon/test)
    #[arg(long, value_name = "DOSYA")]
    new_passphrase_file: Option<PathBuf>,
    /// Yeni Argon2id bellek maliyeti (KiB)
    #[arg(long, default_value_t = 19_456, value_name = "KIB")]
    argon_mem_kib: u32,
    /// Yeni Argon2id yineleme sayısı
    #[arg(long, default_value_t = 2, value_name = "N")]
    argon_t: u32,
    /// Yeni Argon2id paralellik derecesi
    #[arg(long, default_value_t = 1, value_name = "N")]
    argon_p: u32,
}

#[derive(Args)]
struct EncryptArgs {
    /// Şifrelenecek düz metin dosyası
    #[arg(value_name = "DOSYA")]
    input: PathBuf,
    /// Alıcı açık anahtar dosyası (.sdrpub); birden fazla alıcı için tekrarlayın
    #[arg(long = "to", value_name = "PUBKEY")]
    recipients: Vec<PathBuf>,
    /// SSH Ed25519 açık anahtarı (ör. ~/.ssh/id_ed25519.pub); yalnız klasik X25519, ML-KEM yok
    #[arg(short = 'R', long = "ssh-recipient", value_name = "SSH_PUBKEY")]
    ssh_recipients: Vec<PathBuf>,
    /// Çıktı dosyası (varsayılan: <girdi>.sdr)
    #[arg(long, short = 'o', value_name = "DOSYA")]
    output: Option<PathBuf>,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
    /// Bu dosyayı bir v2 imzalı konteyner olarak imzala (gizli anahtar dosyası .sdrk)
    #[arg(long, value_name = "ANAHTAR")]
    sign: Option<PathBuf>,
    /// İmza anahtarını açmak için parolayı dosyadan oku (otomasyon/test)
    #[arg(long, value_name = "DOSYA")]
    passphrase_file: Option<PathBuf>,
    /// Çıktıyı PEM benzeri Base64 ASCII armor bloğu olarak yaz
    #[arg(long)]
    armor: bool,
}

#[derive(Args)]
struct DecryptArgs {
    /// Çözülecek Sable konteyneri (.sdr)
    #[arg(value_name = "DOSYA")]
    input: PathBuf,
    /// Gizli anahtar dosyası (.sdrk); --ssh-key ile birlikte kullanılamaz
    #[arg(long, short = 'k', value_name = "ANAHTAR")]
    key: Option<PathBuf>,
    /// SSH Ed25519 gizli anahtarı (ör. ~/.ssh/id_ed25519); yalnız klasik X25519
    #[arg(long = "ssh-key", value_name = "SSH_PRIVATE_KEY")]
    ssh_key: Option<PathBuf>,
    /// Çıktı dosyası (varsayılan: .sdr uzantısı kaldırılmış ad)
    #[arg(long, short = 'o', value_name = "DOSYA")]
    output: Option<PathBuf>,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
    /// Parolayı etkileşimsiz okumak için dosya yolu (otomasyon/test)
    #[arg(long, value_name = "DOSYA")]
    passphrase_file: Option<PathBuf>,
    /// Beklenen gönderen imza açık anahtarı (.sigpub); verilirse imza zorunludur
    #[arg(long, value_name = "SIGNPUB")]
    from: Option<PathBuf>,
    /// İmzalayanın parmak izi yerel güven deposunda olmalı (imzayı zorunlu kılar)
    #[arg(long)]
    trusted: bool,
    /// İmzasız (v1) konteynerleri reddet; gönderen imzasını zorunlu kıl
    #[arg(long)]
    require_signature: bool,
    /// İnsan metni yerine kararlı, makine okunur JSON yaz (yalnız başarıda)
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct RekeyArgs {
    /// Yeniden şifrelenecek Sable konteyneri (.sdr)
    #[arg(value_name = "DOSYA")]
    input: PathBuf,
    /// Eski gizli anahtar (.sdrk); --ssh-key ile birlikte kullanılamaz
    #[arg(long, short = 'k', value_name = "ANAHTAR")]
    key: Option<PathBuf>,
    /// Eski SSH Ed25519 gizli anahtarı; yalnız klasik X25519
    #[arg(long = "ssh-key", value_name = "SSH_PRIVATE_KEY")]
    ssh_key: Option<PathBuf>,
    /// Yeni alıcı açık anahtarı (.sdrpub); tekrarlayın
    #[arg(long = "to", value_name = "PUBKEY")]
    recipients: Vec<PathBuf>,
    /// Yeni SSH Ed25519 açık anahtarı; tekrarlayın (classical-only)
    #[arg(short = 'R', long = "ssh-recipient", value_name = "SSH_PUBKEY")]
    ssh_recipients: Vec<PathBuf>,
    /// Yeni konteyneri bu kimlikle imzala (.sdrk)
    #[arg(long, value_name = "ANAHTAR")]
    sign: Option<PathBuf>,
    /// Eski anahtarı açmak için parola dosyası
    #[arg(long, value_name = "DOSYA")]
    passphrase_file: Option<PathBuf>,
    /// Yeni imza anahtarı için ayrı parola dosyası (varsayılan: --passphrase-file)
    #[arg(long, value_name = "DOSYA")]
    sign_passphrase_file: Option<PathBuf>,
    /// Eski konteynerde beklenen gönderen imzası (.sigpub)
    #[arg(long, value_name = "SIGNPUB")]
    from: Option<PathBuf>,
    /// Eski imzalayan yerel güven deposunda olmalı
    #[arg(long)]
    trusted: bool,
    /// Çıktı dosyası (gerekli; girdinin/anahtarların üzerine yazılamaz)
    #[arg(long, short = 'o', value_name = "DOSYA", required = true)]
    output: PathBuf,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
    /// Çıktıyı ASCII armor olarak yaz
    #[arg(long)]
    armor: bool,
    /// İmzalı (v2) girdide imzayı düşürüp imzasız (v1) çıktı üretmeye izin ver
    #[arg(long)]
    allow_unsigned: bool,
}

#[derive(Args)]
struct AgeEncryptArgs {
    /// age biçiminde şifrelenecek dosya
    #[arg(value_name = "DOSYA")]
    input: PathBuf,
    /// Klasik age X25519 alıcısı (age1…); birden fazla için tekrarlayın
    #[arg(short = 'r', long = "age-recipient", value_name = "AGE_RECIPIENT")]
    recipients: Vec<String>,
    /// OpenSSH ssh-ed25519 açık anahtar dosyası; birden fazla için tekrarlayın
    #[arg(long = "ssh-key", value_name = "SSH_PUBLIC_KEY")]
    ssh_keys: Vec<PathBuf>,
    /// age dosyasını parola ile şifrele (scrypt); alıcılarla birleştirilemez
    #[arg(
        long = "passphrase",
        conflicts_with_all = ["recipients", "ssh_keys", "passphrase_file"]
    )]
    passphrase: bool,
    /// scrypt parolasını dosyadan oku; alıcılarla birleştirilemez
    #[arg(
        long = "passphrase-file",
        value_name = "DOSYA",
        conflicts_with_all = ["recipients", "ssh_keys"]
    )]
    passphrase_file: Option<PathBuf>,
    /// scrypt work factor (log2 N); yalnız parola kipinde, varsayılan 18
    #[arg(long = "work-factor", default_value_t = sable::age::DEFAULT_SCRYPT_WORK_FACTOR, value_name = "N")]
    work_factor: u8,
    /// İkili age yerine ASCII zırhlı age çıktısı üret
    #[arg(long)]
    armor: bool,
    /// Çıktı dosyası (varsayılan: <girdi>.age)
    #[arg(long, short = 'o', value_name = "DOSYA")]
    output: Option<PathBuf>,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct AgeDecryptArgs {
    /// Çözülecek age v1 dosyası
    #[arg(value_name = "DOSYA")]
    input: PathBuf,
    /// Klasik AGE-SECRET-KEY-1… veya parolasız OpenSSH ssh-ed25519 kimliği
    /// (birden fazla için tekrarlayın; karışık alıcılı dosyalar için gerekir)
    #[arg(long = "age-identity", value_name = "AGE_KEY_FILE")]
    identity: Vec<PathBuf>,
    /// scrypt parolasını dosyadan oku
    #[arg(long = "passphrase-file", value_name = "DOSYA")]
    passphrase_file: Option<PathBuf>,
    /// scrypt parolasını etkileşimli sor
    #[arg(long = "passphrase", conflicts_with = "passphrase_file")]
    passphrase: bool,
    /// Çıktı dosyası (varsayılan: .age uzantısı kaldırılmış ad)
    #[arg(long, short = 'o', value_name = "DOSYA")]
    output: Option<PathBuf>,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct OpenPgpEncryptArgs {
    /// OpenPGP ile şifrelenecek dosya
    #[arg(value_name = "DOSYA")]
    input: PathBuf,
    /// OpenPGP açık anahtar sertifikası (.asc veya ikili); birden fazla için tekrarlayın
    #[arg(long = "recipient", value_name = "CERT")]
    recipients: Vec<PathBuf>,
    /// İkili yerine ASCII zırhlı OpenPGP çıktısı üret
    #[arg(long)]
    armor: bool,
    /// Mesajı bu OpenPGP gizli anahtarıyla imzala (imzalı + şifreli mesaj)
    #[arg(long = "sign-key", value_name = "SECRET_KEY")]
    sign_key: Option<PathBuf>,
    /// İmza gizli anahtarının parolasını dosyadan oku
    #[arg(long = "passphrase-file", value_name = "DOSYA")]
    passphrase_file: Option<PathBuf>,
    /// İmza gizli anahtarının parolasını etkileşimli sor
    #[arg(long = "passphrase", conflicts_with = "passphrase_file")]
    passphrase: bool,
    /// Parola tabanlı (simetrik) OpenPGP mesajı üretir; --recipient ile kullanılamaz
    #[arg(long, conflicts_with = "recipients")]
    symmetric: bool,
    /// Simetrik mesaj parolasını dosyadan oku (--symmetric gerekir)
    #[arg(
        long = "message-passphrase-file",
        value_name = "DOSYA",
        requires = "symmetric"
    )]
    message_passphrase_file: Option<PathBuf>,
    /// Simetrik mesaj parolasını etkileşimli sor (--symmetric gerekir)
    #[arg(
        long = "message-passphrase",
        requires = "symmetric",
        conflicts_with = "message_passphrase_file"
    )]
    message_passphrase: bool,
    /// Çıktı dosyası (varsayılan: <girdi>.gpg; --armor ile <girdi>.gpg.asc)
    #[arg(long, short = 'o', value_name = "DOSYA")]
    output: Option<PathBuf>,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct OpenPgpDecryptArgs {
    /// Çözülecek OpenPGP mesajı (.gpg, .asc veya ikili)
    #[arg(value_name = "DOSYA")]
    input: PathBuf,
    /// OpenPGP gizli anahtarı (.asc veya ikili); birden fazla için tekrarlayın
    #[arg(long = "key", value_name = "SECRET_KEY")]
    keys: Vec<PathBuf>,
    /// Gömülü imzayı doğrulamak için OpenPGP açık anahtar sertifikası;
    /// verilirse imza zorunludur (birden fazla için tekrarlayın)
    #[arg(long = "verify-key", value_name = "CERT")]
    verify_keys: Vec<PathBuf>,
    /// Gizli anahtar parolasını dosyadan oku
    #[arg(long = "passphrase-file", value_name = "DOSYA")]
    passphrase_file: Option<PathBuf>,
    /// Gizli anahtar parolasını etkileşimli sor
    #[arg(long = "passphrase", conflicts_with = "passphrase_file")]
    passphrase: bool,
    /// Parola tabanlı (simetrik) mesajı çözer; --key ile kullanılamaz.
    /// Mesaj parolası --passphrase-file veya --passphrase ile verilir.
    #[arg(long, conflicts_with = "keys")]
    symmetric: bool,
    /// Çıktı dosyası (varsayılan: .gpg veya .asc uzantısı kaldırılmış ad)
    #[arg(long, short = 'o', value_name = "DOSYA")]
    output: Option<PathBuf>,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct OpenPgpVerifyArgs {
    /// Doğrulanacak OpenPGP imzalı mesaj veya --signature ile ayrık imza verisi
    #[arg(value_name = "DOSYA")]
    input: PathBuf,
    /// Doğrulama için OpenPGP açık anahtar sertifikası; birden fazla için tekrarlayın
    #[arg(long = "key", value_name = "CERT", required = true)]
    keys: Vec<PathBuf>,
    /// Ayrık OpenPGP imzası (.sig/.asc); verilirse girdi veri dosyasıdır
    #[arg(long = "signature", value_name = "SIG")]
    signature: Option<PathBuf>,
    /// Doğrulanan düz metni bu dosyaya yaz (yalnız imzalı mesajlarda)
    #[arg(long, short = 'o', value_name = "DOSYA")]
    output: Option<PathBuf>,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct OpenPgpSignArgs {
    /// İmzalanacak dosya (clearsigned kipte UTF-8 metin)
    #[arg(value_name = "DOSYA")]
    input: PathBuf,
    /// İmzalama için OpenPGP gizli anahtarı (.asc veya ikili)
    #[arg(long = "key", value_name = "SECRET_KEY", required = true)]
    key: PathBuf,
    /// Ayrık imza yerine clearsigned metin üret (yalnız UTF-8 metin)
    #[arg(long, conflicts_with_all = ["inline", "armor"])]
    clearsign: bool,
    /// Ayrık imza yerine imzalı OpenPGP mesajı (signed-only) üret
    #[arg(long, conflicts_with = "clearsign")]
    inline: bool,
    /// Ayrık imza veya imzalı mesajı ASCII zırhlı yaz (clearsigned zaten zırhlıdır)
    #[arg(long, conflicts_with = "clearsign")]
    armor: bool,
    /// Gizli anahtar parolasını dosyadan oku
    #[arg(long = "passphrase-file", value_name = "DOSYA")]
    passphrase_file: Option<PathBuf>,
    /// Gizli anahtar parolasını etkileşimli sor
    #[arg(long = "passphrase", conflicts_with = "passphrase_file")]
    passphrase: bool,
    /// Çıktı dosyası (varsayılan: ayrık .sig/.sig.asc, clearsigned .asc, inline .signed/.signed.asc)
    #[arg(long, short = 'o', value_name = "DOSYA")]
    output: Option<PathBuf>,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct TpmSealArgs {
    /// Parolası TPM ile mühürlenecek Sable gizli anahtarı (.sdrk)
    #[arg(long, value_name = "DOSYA")]
    key: PathBuf,
    /// Mevcut parolayı dosyadan oku (yoksa etkileşimli sorulur)
    #[arg(long = "passphrase-file", value_name = "DOSYA")]
    passphrase_file: Option<PathBuf>,
    /// TPM mühürlü parola dosyası (varsayılan: <gizli-anahtar>.tpm)
    #[arg(long, short = 'o', value_name = "DOSYA")]
    output: Option<PathBuf>,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct RecoverySplitArgs {
    /// Parolası bölünecek gizli anahtar (.sdrk); parola bu kimlikle doğrulanır
    #[arg(long, short = 'k', value_name = "ANAHTAR")]
    key: PathBuf,
    /// Kimlik parolasını dosyadan oku (yoksa etkileşimli sorulur)
    #[arg(long = "passphrase-file", value_name = "DOSYA")]
    passphrase_file: Option<PathBuf>,
    /// Kimlik parolasını etkileşimli sor (dosya kullanılmıyorsa zaten sorulur)
    #[arg(long = "passphrase", conflicts_with = "passphrase_file")]
    passphrase: bool,
    /// Toplam paylaşım sayısı (2-32)
    #[arg(long, default_value_t = 5, value_name = "N")]
    shares: u8,
    /// Parolayı yeniden oluşturmak için gereken paylaşım sayısı (2..=shares)
    #[arg(long, default_value_t = 3, value_name = "K")]
    threshold: u8,
    /// Paylaşım dosyalarının yazılacağı dizin (yoksa oluşturulur)
    #[arg(long = "out-dir", value_name = "DIZIN")]
    out_dir: PathBuf,
    /// Var olan paylaşım dosyalarının üzerine yaz
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct RecoveryCombineArgs {
    /// Kurtarılan parolanın doğrulanacağı gizli anahtar (.sdrk)
    #[arg(long, short = 'k', value_name = "ANAHTAR")]
    key: PathBuf,
    /// Kurtarma paylaşımı dosyası; en az eşik sayıda tekrarlayın
    #[arg(long = "share", value_name = "DOSYA", required = true)]
    shares: Vec<PathBuf>,
    /// Kurtarılan parolanın yazılacağı dosya (özel izinlerle)
    #[arg(long, short = 'o', value_name = "DOSYA", required = true)]
    output: PathBuf,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct VerifyArgs {
    /// Doğrulanacak Sable konteyneri (.sdr)
    #[arg(value_name = "DOSYA")]
    input: PathBuf,
    /// Beklenen gönderen imza açık anahtarı (.sigpub); verilirse eşleşme zorunludur
    #[arg(long, value_name = "SIGNPUB")]
    from: Option<PathBuf>,
    /// İmzalayanın parmak izi yerel güven deposunda olmalı
    #[arg(long)]
    trusted: bool,
    /// İnsan metni yerine kararlı, makine okunur JSON yaz (yalnız başarıda)
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct DoctorArgs {
    /// Parola dosyasını izin/DACL açısından da kontrol et
    #[arg(long, value_name = "DOSYA")]
    passphrase_file: Option<PathBuf>,
    /// İnsan metni yerine kararlı, makine okunur JSON yaz
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct TrustArgs {
    #[command(subcommand)]
    command: TrustCommand,
}

#[derive(Subcommand)]
enum TrustCommand {
    /// Bir imza açık anahtarını (.sigpub) yerel güven deposuna ekler
    Add {
        /// İmza açık anahtarı (.sigpub)
        key: PathBuf,
        /// İsteğe bağlı görünen etiket
        #[arg(long)]
        label: Option<String>,
    },
    /// Güven deposundaki parmak izlerini listeler
    List {
        /// İnsan metni yerine JSON yaz
        #[arg(long)]
        json: bool,
    },
    /// Bir parmak izini güven deposundan kaldırır
    Remove {
        /// 64 haneli küçük harf SHA-256 parmak izi
        fingerprint: String,
    },
    /// Bir imza açık anahtarının güven deposunda olup olmadığını gösterir
    Check {
        /// İmza açık anahtarı (.sigpub)
        key: PathBuf,
        /// İnsan metni yerine JSON yaz
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug)]
struct CliError(String);

impl CliError {
    fn msg(text: impl Into<String>) -> Self {
        Self(text.into())
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CliError {}

impl From<sable::Error> for CliError {
    fn from(value: sable::Error) -> Self {
        Self(value.to_string())
    }
}

impl From<std::io::Error> for CliError {
    fn from(value: std::io::Error) -> Self {
        Self(format!("G/Ç hatası: {value}"))
    }
}

type CliResult<T> = Result<T, CliError>;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli.command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("hata: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> CliResult<()> {
    match command {
        Command::Doctor(args) => cmd_doctor(args),
        Command::Quickstart => cmd_quickstart(),
        Command::Trust(args) => cmd_trust(args),
        Command::Keygen(args) => cmd_keygen(args),
        Command::Passwd(args) => cmd_passwd(args),
        Command::Encrypt(args) => cmd_encrypt(args),
        Command::Decrypt(args) => cmd_decrypt(args),
        Command::Rekey(args) => cmd_rekey(args),
        Command::AgeEncrypt(args) => cmd_age_encrypt(args),
        Command::AgeDecrypt(args) => cmd_age_decrypt(args),
        Command::OpenpgpEncrypt(args) => cmd_openpgp_encrypt(args),
        Command::OpenpgpDecrypt(args) => cmd_openpgp_decrypt(args),
        Command::OpenpgpVerify(args) => cmd_openpgp_verify(args),
        Command::OpenpgpSign(args) => cmd_openpgp_sign(args),
        Command::TpmSeal(args) => cmd_tpm_seal(args),
        Command::RecoverySplit(args) => cmd_recovery_split(args),
        Command::RecoveryCombine(args) => cmd_recovery_combine(args),
        Command::Verify(args) => cmd_verify(args),
        Command::Inspect { input, json } => cmd_inspect(&input, json),
        Command::Identity { key, json } => cmd_identity(&key, json),
    }
}

/// İki yolun aynı dosyaya işaret edip etmediğini elinden geldiğince anlar.
fn same_path(a: &Path, b: &Path) -> bool {
    let normalize = |p: &Path| -> PathBuf {
        fs::canonicalize(p)
            .unwrap_or_else(|_| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf()))
    };
    let left = normalize(a);
    let right = normalize(b);
    #[cfg(windows)]
    {
        left.to_string_lossy()
            .to_lowercase()
            .eq(&right.to_string_lossy().to_lowercase())
    }
    #[cfg(not(windows))]
    {
        left == right
    }
}

fn ensure_distinct(a: &Path, b: &Path, message: &str) -> CliResult<()> {
    if same_path(a, b) {
        return Err(CliError::msg(message));
    }
    Ok(())
}

fn prompt_passphrase(confirm: bool) -> CliResult<Zeroizing<String>> {
    let first = rpassword::prompt_password("Parola: ")?;
    let first = Zeroizing::new(first);
    if confirm {
        let second = Zeroizing::new(rpassword::prompt_password("Parola (tekrar): ")?);
        if first.as_bytes().ct_eq(second.as_bytes()).unwrap_u8() == 0 {
            return Err(CliError::msg("parolalar eşleşmiyor"));
        }
    }
    Ok(first)
}

fn read_passphrase_file(path: &Path) -> CliResult<Zeroizing<String>> {
    // Unix: izinler 0600 olmalı. Windows: DACL'de geniş SID'lere (Everyone,
    // Authenticated Users, Users, Guests) okuma/yürütme veren Allow ACE
    // bulunmamalı (B-001).
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(path)?.permissions().mode();
        if mode & 0o077 != 0 {
            return Err(CliError::msg(
                "parola dosyası başkaları tarafından okunabilir; izinleri sıkılaştırın (chmod 600)",
            ));
        }
    }
    #[cfg(windows)]
    {
        if !sable::winacl::is_private_file(path) {
            return Err(CliError::msg(
                "parola dosyası başkaları tarafından okunabilir; erişimi yalnızca kendinize kısıtlayın (ör. icacls <dosya> /inheritance:r /grant:r %USERNAME%:R)",
            ));
        }
    }
    let mut bytes = Zeroizing::new(fs::read(path)?);
    while matches!(bytes.last(), Some(b'\n' | b'\r')) {
        bytes.pop();
    }
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        bytes.drain(..3);
    }
    if sable::tpm::is_tpm_passphrase(bytes.as_slice()) {
        return sable::tpm::unseal_passphrase(bytes.as_slice()).map_err(|e| {
            CliError::msg(format!(
                "TPM mühürlü parola açılamadı ({}): {e}",
                path.display()
            ))
        });
    }
    let text = std::str::from_utf8(&bytes)
        .map_err(|_| CliError::msg("parola dosyası geçerli UTF-8 değil"))?;
    Ok(Zeroizing::new(text.to_owned()))
}

fn obtain_passphrase(file: Option<&Path>, confirm: bool) -> CliResult<Zeroizing<String>> {
    match file {
        Some(path) => read_passphrase_file(path),
        None => prompt_passphrase(confirm),
    }
}

fn default_public_path(secret: &Path) -> PathBuf {
    secret.with_extension("sdrpub")
}

fn default_signer_public_path(public: &Path) -> PathBuf {
    public.with_extension("sigpub")
}

fn default_encrypt_output(input: &Path) -> PathBuf {
    let mut os = input.as_os_str().to_os_string();
    os.push(".sdr");
    PathBuf::from(os)
}

fn default_decrypt_output(input: &Path) -> Option<PathBuf> {
    let name = input.file_name()?.to_str()?;
    let stripped = name
        .strip_suffix(".sdr.asc")
        .or_else(|| name.strip_suffix(".sdr"))?;
    if stripped.is_empty() {
        return None;
    }
    Some(input.with_file_name(stripped))
}

type ContainerReader = BufReader<Box<dyn Read>>;
type OpenedContainer = (ContainerReader, Option<tempfile::NamedTempFile>);

/// Opens a binary container or decodes an ASCII-armored one into a temporary
/// binary file. The returned guard (if any) keeps the temporary file alive.
fn open_container(path: &Path) -> CliResult<OpenedContainer> {
    let file = File::open(path)
        .map_err(|e| CliError::msg(format!("konteyner açılamadı ({}): {e}", path.display())))?;
    let mut probe = BufReader::new(file);
    if armor::is_armored(&mut probe)
        .map_err(|e| CliError::msg(format!("ASCII armor başlığı okunamadı: {e}")))?
    {
        // Prefer the input's directory: it avoids depending on a writable system
        // TEMP and keeps the decoded ciphertext next to the armor file. Fall back
        // to the system temp dir when the input directory is read-only.
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let mut tmp = tempfile::Builder::new()
            .prefix(".sable-armor-")
            .tempfile_in(parent)
            .or_else(|_| tempfile::Builder::new().prefix("sable-armor-").tempfile())
            .map_err(|e| CliError::msg(format!("ASCII armor için geçici dosya açılamadı: {e}")))?;
        armor::decode(&mut probe, tmp.as_file_mut()).map_err(|e| {
            CliError::msg(format!("ASCII armor çözülemedi ({}): {e}", path.display()))
        })?;
        tmp.as_file_mut().flush()?;
        let reopened = tmp
            .reopen()
            .map_err(|e| CliError::msg(format!("geçici armor dosyası yeniden açılamadı: {e}")))?;
        Ok((BufReader::new(Box::new(reopened)), Some(tmp)))
    } else {
        // `is_armored` filled the probe buffer, so reopen the file rather than
        // using `into_inner()` (which would discard the buffered first bytes).
        let file = File::open(path)
            .map_err(|e| CliError::msg(format!("konteyner açılamadı ({}): {e}", path.display())))?;
        Ok((BufReader::new(Box::new(file)), None))
    }
}

fn cmd_keygen(args: KeygenArgs) -> CliResult<()> {
    let public_out = args
        .public_out
        .clone()
        .unwrap_or_else(|| default_public_path(&args.out));
    let signer_public_out = args
        .signer_public_out
        .clone()
        .unwrap_or_else(|| default_signer_public_path(&public_out));
    ensure_distinct(
        &args.out,
        &public_out,
        "gizli ve açık anahtar yolları aynı olamaz",
    )?;
    ensure_distinct(
        &args.out,
        &signer_public_out,
        "gizli anahtar ve imza açık anahtarı yolları aynı olamaz",
    )?;
    ensure_distinct(
        &public_out,
        &signer_public_out,
        "açık anahtar ve imza açık anahtarı yolları aynı olamaz",
    )?;
    if args.out.exists() {
        return Err(CliError::msg(format!(
            "gizli anahtar dosyası zaten var, üzerine yazılmayacak: {}",
            args.out.display()
        )));
    }
    if public_out.exists() {
        return Err(CliError::msg(format!(
            "açık anahtar dosyası zaten var, üzerine yazılmayacak: {}",
            public_out.display()
        )));
    }
    if signer_public_out.exists() {
        return Err(CliError::msg(format!(
            "imza açık anahtarı dosyası zaten var, üzerine yazılmayacak: {}",
            signer_public_out.display()
        )));
    }

    let passphrase = obtain_passphrase(args.passphrase_file.as_deref(), true)?;
    if passphrase.chars().count() < 8 {
        return Err(CliError::msg("parola en az 8 karakter olmalı"));
    }

    let params = IdentityFileParams {
        m_cost_kib: args.argon_mem_kib,
        t_cost: args.argon_t,
        p_cost: args.argon_p,
    };
    if args.argon_mem_kib < 19_456 || args.argon_t < 2 {
        eprintln!(
            "UYARI: Argon2id parametreleri OWASP asgarisinin (19 MiB, t=2, p=1) altında; çevrimdışı parola tahminine direnç düşer."
        );
    }
    let identity = Identity::generate()?;
    let public = identity.recipient_public();
    let signer_public = identity
        .signer_public()
        .ok_or_else(|| CliError::msg("üretilen kimlikte imza anahtarı yok"))?;

    // Önce açık anahtarları yaz; gizli anahtar yazımı başarısız olursa geri al.
    write_public_key_file(&public_out, &public)?;
    if let Err(e) = write_signer_public_file(&signer_public_out, &signer_public) {
        let _ = fs::remove_file(&public_out);
        return Err(e.into());
    }
    if let Err(e) = write_identity_file(&args.out, &identity, &passphrase, params) {
        let _ = fs::remove_file(&public_out);
        let _ = fs::remove_file(&signer_public_out);
        return Err(e.into());
    }

    eprintln!("{WARNING}");
    println!("Kimlik oluşturuldu.");
    println!("  Gizli anahtar : {}", args.out.display());
    println!("  Açık anahtar  : {}", public_out.display());
    println!("  İmza açık anahtarı: {}", signer_public_out.display());
    println!("  Alıcı kimliği : {}", public.recipient_id_hex());
    println!("  Parmak izi    : {}", public.fingerprint_hex());
    println!("  İmza parmak izi: {}", signer_public.fingerprint_hex());
    println!("  Açık anahtar boyutu: {RECIPIENT_PUBLIC_LEN} bayt");
    println!("  İmza açık anahtarı boyutu: {SIGNER_PUBLIC_LEN} bayt");
    println!("Parmak izini güvenilir bir kanaldan karşı tarafla doğrulayın.");
    Ok(())
}

fn load_recipients(paths: &[PathBuf]) -> CliResult<Vec<RecipientPublic>> {
    let mut recipients = Vec::with_capacity(paths.len());
    for path in paths {
        let public = read_public_key_file(path).map_err(|e| {
            CliError::msg(format!(
                "alıcı açık anahtarı okunamadı ({}): {e}",
                path.display()
            ))
        })?;
        recipients.push(public);
    }
    Ok(recipients)
}

fn load_ssh_recipients(paths: &[PathBuf]) -> CliResult<Vec<RecipientPublic>> {
    let mut recipients = Vec::with_capacity(paths.len());
    for path in paths {
        let text = fs::read_to_string(path).map_err(|e| {
            CliError::msg(format!(
                "SSH açık anahtarı okunamadı ({}): {e}",
                path.display()
            ))
        })?;
        let public = sable::ssh::recipient_from_openssh_public(&text).map_err(|e| {
            CliError::msg(format!(
                "SSH açık anahtarı kullanılamadı ({}): {e}",
                path.display()
            ))
        })?;
        recipients.push(public);
    }
    Ok(recipients)
}

fn load_ssh_private_key(
    path: &Path,
    passphrase_file: Option<&Path>,
) -> CliResult<sable::ssh::SshKey> {
    let text = fs::read_to_string(path).map_err(|e| {
        CliError::msg(format!(
            "SSH gizli anahtarı okunamadı ({}): {e}",
            path.display()
        ))
    })?;
    match sable::ssh::key_from_openssh_private(&text, None) {
        Ok(key) => Ok(key),
        Err(sable::Error::Passphrase(_)) => {
            let passphrase = obtain_passphrase(passphrase_file, false)?;
            sable::ssh::key_from_openssh_private(&text, Some(passphrase.as_str())).map_err(|e| {
                CliError::msg(format!(
                    "SSH gizli anahtarı açılamadı ({}): {e}",
                    path.display()
                ))
            })
        }
        Err(e) => Err(CliError::msg(format!(
            "SSH gizli anahtarı kullanılamadı ({}): {e}",
            path.display()
        ))),
    }
}

fn backup_path_for(out: &Path) -> PathBuf {
    use rand::Rng;
    let parent = out.parent().unwrap_or_else(|| Path::new("."));
    let name = out
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("sable-out");
    let mut last = parent.join(format!(".{name}.sable-backup-"));
    for _ in 0..5 {
        let mut suffix = [0u8; 8];
        rand::rng().fill_bytes(&mut suffix);
        last = parent.join(format!(".{name}.sable-backup-{}", hex::encode(suffix)));
        if !last.exists() {
            return last;
        }
    }
    last
}

fn ensure_output_replaceable(out: &Path) -> CliResult<()> {
    if out.exists() {
        let metadata = fs::symlink_metadata(out).map_err(|e| {
            CliError::msg(format!("çıktı yolu incelenemedi ({}): {e}", out.display()))
        })?;
        if !metadata.file_type().is_file() {
            return Err(CliError::msg(format!(
                "çıktı yolu mevcut bir normal dosya değil; üzerine yazılmaz: {}",
                out.display()
            )));
        }
    }
    Ok(())
}

fn commit_temp(tmp: tempfile::NamedTempFile, out: &Path, force: bool) -> CliResult<()> {
    ensure_output_replaceable(out)?;
    if !out.exists() {
        return tmp
            .persist_noclobber(out)
            .map(|_| ())
            .map_err(|e| CliError::msg(format!("çıktı dosyası yazılamadı: {}", e.error)));
    }
    if !force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            out.display()
        )));
    }

    // Keep the previous output until the new file is in place. If persist fails,
    // restore it instead of losing both the old and the replacement file.
    let backup = backup_path_for(out);
    fs::rename(out, &backup).map_err(|e| {
        CliError::msg(format!(
            "mevcut çıktı yedeklenemedi ({}): {e}",
            out.display()
        ))
    })?;
    match tmp.persist(out) {
        Ok(_) => {
            if let Err(e) = fs::remove_file(&backup) {
                eprintln!(
                    "UYARI: önceki çıktının geçici yedeği silinemedi ({}): {e}; dosyayı güvenli biçimde silin",
                    backup.display()
                );
            }
            Ok(())
        }
        Err(e) => match fs::rename(&backup, out) {
            Ok(_) => Err(CliError::msg(format!(
                "çıktı dosyası yazılamadı: {}",
                e.error
            ))),
            Err(restore_error) => Err(CliError::msg(format!(
                "çıktı dosyası yazılamadı: {}; önceki çıktı geri yüklenemedi ({}), yedek: {}",
                e.error,
                restore_error,
                backup.display()
            ))),
        },
    }
}

fn cmd_encrypt(args: EncryptArgs) -> CliResult<()> {
    let output = args.output.clone().unwrap_or_else(|| {
        let default = default_encrypt_output(&args.input);
        if args.armor {
            default.with_extension("sdr.asc")
        } else {
            default
        }
    });
    ensure_distinct(
        &args.input,
        &output,
        "girdi ve çıktı aynı dosya olamaz (girdiyi korumak için)",
    )?;
    if !args.input.is_file() {
        return Err(CliError::msg(format!(
            "girdi dosyası bulunamadı veya normal bir dosya değil: {}",
            args.input.display()
        )));
    }
    for path in &args.recipients {
        ensure_distinct(
            path,
            &output,
            "çıktı dosyası bir açık anahtar dosyasının üzerine yazamaz",
        )?;
    }
    for path in &args.ssh_recipients {
        ensure_distinct(
            path,
            &output,
            "çıktı dosyası bir SSH açık anahtarı dosyasının üzerine yazamaz",
        )?;
    }
    if let Some(sign_path) = &args.sign {
        ensure_distinct(
            sign_path,
            &output,
            "çıktı dosyası imza anahtarının üzerine yazamaz",
        )?;
    }
    if args.sign.is_none() && args.passphrase_file.is_some() {
        return Err(CliError::msg(
            "--passphrase-file yalnızca --sign ile kullanılabilir",
        ));
    }
    ensure_output_replaceable(&output)?;
    if output.exists() && !args.force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            output.display()
        )));
    }

    if args.recipients.is_empty() && args.ssh_recipients.is_empty() {
        return Err(CliError::msg(
            "en az bir alıcı gerekli: --to <PUBKEY> veya --ssh-recipient/-R <SSH_PUBKEY>",
        ));
    }
    if !args.recipients.is_empty() && !args.ssh_recipients.is_empty() {
        return Err(CliError::msg(
            "Sable (.sdrpub) ve SSH alıcıları aynı komutta karıştırılamaz; ayrı konteynerler üretin",
        ));
    }
    let ssh_classical = !args.ssh_recipients.is_empty();
    let recipients = if ssh_classical {
        eprintln!(
            "UYARI: SSH Ed25519 alıcıları yalnızca X25519 (klasik) kullanır; bu konteynerde ML-KEM kuantum sonrası koruma YOKTUR."
        );
        load_ssh_recipients(&args.ssh_recipients)?
    } else {
        load_recipients(&args.recipients)?
    };
    let signer_identity = if let Some(sign_path) = &args.sign {
        let sign_passphrase = obtain_passphrase(args.passphrase_file.as_deref(), false)?;
        let identity = read_identity_file(sign_path, &sign_passphrase).map_err(|e| {
            CliError::msg(format!(
                "imza kimliği açılamadı ({}): {e}",
                sign_path.display()
            ))
        })?;
        if identity.signing_identity().is_none() {
            return Err(CliError::msg(format!(
                "kimlik imza anahtarı içermiyor (v1 biçimi): {}",
                sign_path.display()
            )));
        }
        Some(identity)
    } else {
        None
    };
    let signer_fingerprint = signer_identity
        .as_ref()
        .and_then(|identity| identity.signer_public())
        .map(|public| public.fingerprint_hex());
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    let mut tmp = tempfile::Builder::new()
        .prefix(".sable-out-")
        .tempfile_in(parent)
        .map_err(|e| CliError::msg(format!("çıktı klasörüne geçici dosya yazılamadı: {e}")))?;
    #[cfg(windows)]
    if let Err(e) = sable::winacl::restrict_to_owner(tmp.path()) {
        eprintln!("UYARI: geçici dosya ACL'si sıkılaştırılamadı: {e}");
    }

    {
        let input_file = File::open(&args.input)?;
        let mut reader = BufReader::new(input_file);
        let mut writer = BufWriter::with_capacity(1024 * 1024, tmp.as_file_mut());
        if let Some(identity) = signer_identity.as_ref() {
            let signer = identity
                .signing_identity()
                .ok_or_else(|| CliError::msg("imza anahtarı bulunamadı"))?;
            encrypt_signed(&mut reader, &mut writer, &recipients, signer)?;
        } else {
            eprintln!("UYARI: imzasız konteyner üretiliyor; alıcılar göndereni doğrulayamaz. İmzalamak için --sign <anahtar.sdrk> kullanın.");
            encrypt(&mut reader, &mut writer, &recipients)?;
        }
        writer.flush()?;
    }
    tmp.as_file().sync_all()?;
    if args.armor {
        let mut armor_tmp = tempfile::Builder::new()
            .prefix(".sable-armor-")
            .tempfile_in(parent)
            .map_err(|e| {
                CliError::msg(format!("armor çıktısı için geçici dosya yazılamadı: {e}"))
            })?;
        {
            let binary = File::open(tmp.path())
                .map_err(|e| CliError::msg(format!("geçici konteyner açılamadı: {e}")))?;
            let mut src = BufReader::new(binary);
            let mut dst = BufWriter::new(armor_tmp.as_file_mut());
            armor::encode(&mut src, &mut dst)
                .map_err(|e| CliError::msg(format!("ASCII armor yazılamadı: {e}")))?;
            dst.flush()?;
        }
        armor_tmp.as_file().sync_all()?;
        commit_temp(armor_tmp, &output, args.force)?;
    } else {
        commit_temp(tmp, &output, args.force)?;
    }

    eprintln!("{WARNING}");
    println!("Şifrelendi: {}", output.display());
    println!("Alıcı sayısı: {}", recipients.len());
    for (i, recipient) in recipients.iter().enumerate() {
        println!("  Alıcı {}: {}", i + 1, recipient.recipient_id_hex());
    }
    if args.armor {
        println!("ASCII armor: evet (-----BEGIN SABLE MESSAGE-----)");
    }
    if ssh_classical {
        println!("Alıcı suite: X25519-SSH (classical-only; ML-KEM yok)");
    }
    if let Some(fingerprint) = signer_fingerprint {
        println!("İmza: Ed25519 + ML-DSA-65 (v2)");
        println!("İmza parmak izi: {fingerprint}");
    } else {
        println!("İmza: yok (v1 imzasız konteyner)");
    }
    Ok(())
}

fn cmd_decrypt(args: DecryptArgs) -> CliResult<()> {
    let output = match args.output.clone() {
        Some(path) => path,
        None => default_decrypt_output(&args.input).ok_or_else(|| {
            CliError::msg("girdi adı .sdr ile bitmiyor; lütfen --output belirtin")
        })?,
    };
    ensure_distinct(&args.input, &output, "girdi ve çıktı aynı dosya olamaz")?;
    if let Some(key) = &args.key {
        ensure_distinct(
            key,
            &output,
            "çıktı dosyası gizli anahtar dosyasının üzerine yazamaz",
        )?;
    }
    if let Some(ssh_key) = &args.ssh_key {
        ensure_distinct(
            ssh_key,
            &output,
            "çıktı dosyası SSH gizli anahtarı dosyasının üzerine yazamaz",
        )?;
    }
    ensure_output_replaceable(&output)?;
    if output.exists() && !args.force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            output.display()
        )));
    }
    if !args.input.is_file() {
        return Err(CliError::msg(format!(
            "girdi dosyası bulunamadı veya normal bir dosya değil: {}",
            args.input.display()
        )));
    }

    if args.require_signature {
        let (mut reader, _armor_tmp) = open_container(&args.input)?;
        let header = inspect(&mut reader)?;
        if header.version != SIGNED_FORMAT_VERSION {
            return Err(CliError::msg(
                "konteyner imzasız; --require-signature gönderen imzasını zorunlu kılar",
            ));
        }
    }

    if args.key.is_some() == args.ssh_key.is_some() {
        return Err(CliError::msg(
            "tam olarak biri gerekli: --key <SABLE_KEY> veya --ssh-key <SSH_PRIVATE_KEY>",
        ));
    }
    let identity = if let Some(key_path) = &args.key {
        let passphrase = obtain_passphrase(args.passphrase_file.as_deref(), false)?;
        Some(read_identity_file(key_path, &passphrase).map_err(|e| {
            CliError::msg(format!("kimlik açılamadı ({}): {e}", key_path.display()))
        })?)
    } else {
        None
    };
    let ssh_key = if let Some(ssh_path) = &args.ssh_key {
        Some(load_ssh_private_key(
            ssh_path,
            args.passphrase_file.as_deref(),
        )?)
    } else {
        None
    };
    let expected_signer = if let Some(signer_path) = &args.from {
        ensure_distinct(
            signer_path,
            &output,
            "çıktı dosyası imza açık anahtarının üzerine yazamaz",
        )?;
        Some(read_signer_public_file(signer_path).map_err(|e| {
            CliError::msg(format!(
                "imza açık anahtarı okunamadı ({}): {e}",
                signer_path.display()
            ))
        })?)
    } else {
        None
    };

    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut tmp = tempfile::Builder::new()
        .prefix(".sable-out-")
        .tempfile_in(parent)
        .map_err(|e| CliError::msg(format!("çıktı klasörüne geçici dosya yazılamadı: {e}")))?;
    #[cfg(windows)]
    if let Err(e) = sable::winacl::restrict_to_owner(tmp.path()) {
        eprintln!("UYARI: geçici dosya ACL'si sıkılaştırılamadı: {e}");
    }

    let info = {
        let (mut reader, _armor_tmp) = open_container(&args.input)?;
        let mut writer = BufWriter::with_capacity(1024 * 1024, tmp.as_file_mut());
        let info = if let Some(ssh) = &ssh_key {
            sable::decrypt_ssh_with_info(&mut reader, &mut writer, ssh)?
        } else {
            sable::decrypt_with_info(
                &mut reader,
                &mut writer,
                identity.as_ref().expect("key veya ssh-key doğrulandı"),
            )?
        };
        writer.flush()?;
        info
    };
    if let Some(expected) = &expected_signer {
        match &info.signer {
            Some(actual) if bool::from(actual.ct_eq(expected)) => {}
            Some(_) => {
                return Err(CliError::msg("imzalayan beklenen anahtar değil"));
            }
            None => {
                return Err(CliError::msg(
                    "konteyner imzasız; --from bir imza zorunlu kılar",
                ));
            }
        }
    }
    if args.trusted {
        match &info.signer {
            Some(actual) if is_trusted(actual.fingerprint_hex().as_str())? => {}
            Some(_) => {
                return Err(CliError::msg(
                    "imzalayan yerel güven deposunda değil; önce `sable trust add <sigpub>` kullanın",
                ));
            }
            None => {
                return Err(CliError::msg(
                    "konteyner imzasız; --trusted bir imza zorunlu kılar",
                ));
            }
        }
    }
    tmp.as_file().sync_all()?;
    commit_temp(tmp, &output, args.force)?;

    eprintln!("{WARNING}");
    let pinned = expected_signer.is_some() || args.trusted;
    if args.json {
        match &info.signer {
            Some(signer) => println!(
                "{{\"format_version\": {}, \"signature_verified\": true, \"signer_fingerprint_hex\": \"{}\", \"signer_pinned\": {}}}",
                info.format_version,
                signer.fingerprint_hex(),
                pinned
            ),
            None => println!(
                "{{\"format_version\": {}, \"signature_verified\": false, \"signer_fingerprint_hex\": null, \"signer_pinned\": {}}}",
                info.format_version,
                pinned
            ),
        }
        return Ok(());
    }
    println!("Çözüldü: {}", output.display());
    if let Some(signer) = &info.signer {
        if pinned {
            println!("Gönderen imzası doğrulandı (Ed25519 + ML-DSA-65).");
            println!("İmza parmak izi: {}", signer.fingerprint_hex());
            if expected_signer.is_some() {
                println!("Beklenen imza anahtarıyla eşleşiyor.");
            } else {
                println!("İmzalayan yerel güven deposunda.");
            }
        } else {
            println!("İmza geçerli (Ed25519 + ML-DSA-65), ancak gönderen anahtarı sabitlenmedi.");
            println!("İmza parmak izi: {}", signer.fingerprint_hex());
            println!("Güvenilir kanaldan doğrulayın veya --from <sigpub> kullanın.");
        }
    } else {
        println!("Konteyner imzasız (gönderen doğrulanmadı).");
    }
    Ok(())
}

fn cmd_rekey(args: RekeyArgs) -> CliResult<()> {
    if args.key.is_some() == args.ssh_key.is_some() {
        return Err(CliError::msg(
            "tam olarak biri gerekli: --key <ESKI_SABLE_KEY> veya --ssh-key <ESKI_SSH_KEY>",
        ));
    }
    if args.recipients.is_empty() && args.ssh_recipients.is_empty() {
        return Err(CliError::msg(
            "en az bir yeni alıcı gerekli: --to <PUBKEY> veya -R <SSH_PUBKEY>",
        ));
    }
    if !args.recipients.is_empty() && !args.ssh_recipients.is_empty() {
        return Err(CliError::msg(
            "Sable (.sdrpub) ve SSH alıcıları aynı komutta karıştırılamaz",
        ));
    }
    ensure_distinct(
        &args.input,
        &args.output,
        "rekey girdi ve çıktı aynı dosya olamaz; yeni bir çıktı adı verin",
    )?;
    for key in args
        .key
        .iter()
        .chain(args.ssh_key.iter())
        .chain(args.sign.iter())
    {
        ensure_distinct(
            key,
            &args.output,
            "çıktı dosyası bir anahtar dosyasının üzerine yazamaz",
        )?;
    }
    ensure_output_replaceable(&args.output)?;
    if args.output.exists() && !args.force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            args.output.display()
        )));
    }
    if !args.input.is_file() {
        return Err(CliError::msg(format!(
            "girdi dosyası bulunamadı veya normal bir dosya değil: {}",
            args.input.display()
        )));
    }

    let old_version = {
        let (mut reader, _armor_tmp) = open_container(&args.input)?;
        inspect(&mut reader)?.version
    };
    if old_version == SIGNED_FORMAT_VERSION && args.sign.is_none() && !args.allow_unsigned {
        return Err(CliError::msg(
            "girdi v2 imzalı; --sign olmadan rekey eski gönderen imzasını düşürür. Yeni --sign <ANAHTAR> verin veya açıkça --allow-unsigned kullanın",
        ));
    }

    let parent = args
        .output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let tmp = tempfile::Builder::new()
        .prefix(".sable-rekey-")
        .tempfile_in(parent)
        .map_err(|e| CliError::msg(format!("geçici dosya oluşturulamadı: {e}")))?;
    let temp_plain = tmp.path().to_path_buf();
    drop(tmp);

    let decrypted = cmd_decrypt(DecryptArgs {
        input: args.input.clone(),
        key: args.key.clone(),
        ssh_key: args.ssh_key.clone(),
        output: Some(temp_plain.clone()),
        force: true,
        passphrase_file: args.passphrase_file.clone(),
        from: args.from.clone(),
        trusted: args.trusted,
        require_signature: args.from.is_some() || args.trusted,
        json: false,
    });
    if let Err(e) = decrypted {
        let _ = fs::remove_file(&temp_plain);
        return Err(e);
    }
    #[cfg(windows)]
    if let Err(e) = sable::winacl::restrict_to_owner(&temp_plain) {
        eprintln!("UYARI: geçici düz metin dosyası ACL'si sıkılaştırılamadı: {e}");
    }

    let encrypted = cmd_encrypt(EncryptArgs {
        input: temp_plain.clone(),
        recipients: args.recipients.clone(),
        ssh_recipients: args.ssh_recipients.clone(),
        output: Some(args.output.clone()),
        force: args.force,
        sign: args.sign.clone(),
        passphrase_file: if args.sign.is_some() {
            args.sign_passphrase_file
                .clone()
                .or(args.passphrase_file.clone())
        } else {
            None
        },
        armor: args.armor,
    });
    let _ = fs::remove_file(&temp_plain);
    encrypted?;

    println!("Yeniden şifrelendi: {}", args.output.display());
    if args.sign.is_none() {
        println!("Çıktı imzasız (v1); eski gönderen imzası yeni konteynerde yoktur.");
    }
    Ok(())
}

fn persist_age_output(tmp: tempfile::NamedTempFile, output: &Path, force: bool) -> CliResult<()> {
    if output.exists() {
        if !force {
            return Err(CliError::msg(format!(
                "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
                output.display()
            )));
        }
        fs::remove_file(output).map_err(|e| {
            CliError::msg(format!(
                "eski çıktı kaldırılamadı ({}): {e}",
                output.display()
            ))
        })?;
    }
    tmp.persist(output).map_err(|e| {
        CliError::msg(format!(
            "çıktı yazılamadı ({}): {}",
            output.display(),
            e.error
        ))
    })?;
    Ok(())
}

fn cmd_age_encrypt(args: AgeEncryptArgs) -> CliResult<()> {
    let output = args
        .output
        .clone()
        .unwrap_or_else(|| PathBuf::from(format!("{}.age", args.input.display())));
    ensure_distinct(&args.input, &output, "girdi ve çıktı aynı dosya olamaz")?;
    ensure_output_replaceable(&output)?;
    if output.exists() && !args.force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            output.display()
        )));
    }
    if !args.input.is_file() {
        return Err(CliError::msg(format!(
            "girdi dosyası bulunamadı veya normal bir dosya değil: {}",
            args.input.display()
        )));
    }
    let use_passphrase = args.passphrase || args.passphrase_file.is_some();
    let mut recipients: Vec<sable::age::AgeRecipient> = Vec::new();
    for value in &args.recipients {
        recipients.push(sable::age::AgeRecipient::X25519(
            sable::age::parse_age_recipient(value)?,
        ));
    }
    for path in &args.ssh_keys {
        let text = fs::read_to_string(path).map_err(|e| {
            CliError::msg(format!(
                "SSH açık anahtar dosyası okunamadı ({}): {e}",
                path.display()
            ))
        })?;
        let public = sable::age::parse_ssh_ed25519_recipient(&text).map_err(|e| {
            CliError::msg(format!(
                "SSH açık anahtarı kullanılamadı ({}): {e}",
                path.display()
            ))
        })?;
        recipients.push(sable::age::AgeRecipient::SshEd25519(public));
    }
    if !use_passphrase && recipients.is_empty() {
        return Err(CliError::msg(
            "en az bir -r/--age-recipient, --ssh-key veya --passphrase/--passphrase-file gerekli",
        ));
    }
    let passphrase = if use_passphrase {
        Some(obtain_passphrase(args.passphrase_file.as_deref(), true)?)
    } else {
        None
    };
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let bin_tmp = tempfile::Builder::new()
        .prefix(".sable-age-")
        .tempfile_in(parent)
        .map_err(|e| CliError::msg(format!("geçici dosya oluşturulamadı: {e}")))?;
    {
        let file =
            File::open(&args.input).map_err(|e| CliError::msg(format!("girdi açılamadı: {e}")))?;
        let mut reader = BufReader::new(file);
        let mut writer = BufWriter::new(bin_tmp.as_file());
        match &passphrase {
            Some(passphrase) => sable::age::encrypt_age_with_passphrase(
                &mut reader,
                &mut writer,
                passphrase.as_str(),
                args.work_factor,
            )?,
            None => sable::age::encrypt_age_to(&mut reader, &mut writer, &recipients)?,
        }
        writer.flush()?;
    }
    if args.armor {
        let armor_tmp = tempfile::Builder::new()
            .prefix(".sable-age-armor-")
            .tempfile_in(parent)
            .map_err(|e| CliError::msg(format!("geçici dosya oluşturulamadı: {e}")))?;
        {
            let file = bin_tmp
                .reopen()
                .map_err(|e| CliError::msg(format!("geçici age dosyası yeniden açılamadı: {e}")))?;
            let mut reader = BufReader::new(file);
            let mut writer = BufWriter::new(armor_tmp.as_file());
            sable::age::armor_age(&mut reader, &mut writer)?;
            writer.flush()?;
        }
        persist_age_output(armor_tmp, &output, args.force)?;
        println!("age dosyası (ASCII zırhlı) yazıldı: {}", output.display());
    } else {
        persist_age_output(bin_tmp, &output, args.force)?;
        println!("age dosyası yazıldı: {}", output.display());
    }
    println!(
        "UYARI: bu age uyumlu yoldur; Sable hibrit PQ şifrelemesi veya gönderen imzası içermez."
    );
    if passphrase.is_some() {
        println!("UYARI: scrypt parola tabanlı şifrelemedir; klasiktir, kuantum sonrası değildir.");
    } else if !args.ssh_keys.is_empty() {
        println!(
            "UYARI: ssh-ed25519 alıcıları klasiktir ve başlıkta 32-bit açık anahtar parmak izi taşır."
        );
    }
    Ok(())
}

fn cmd_age_decrypt(args: AgeDecryptArgs) -> CliResult<()> {
    let output = match args.output.clone() {
        Some(path) => path,
        None => {
            let name = args.input.to_string_lossy();
            match name.strip_suffix(".age") {
                Some(base) if !base.is_empty() => PathBuf::from(base),
                _ => {
                    return Err(CliError::msg(
                        "girdi adı .age ile bitmiyor; lütfen --output belirtin",
                    ));
                }
            }
        }
    };
    ensure_distinct(&args.input, &output, "girdi ve çıktı aynı dosya olamaz")?;
    for identity in &args.identity {
        ensure_distinct(
            identity,
            &output,
            "çıktı dosyası age kimlik dosyasının üzerine yazamaz",
        )?;
    }
    ensure_output_replaceable(&output)?;
    if output.exists() && !args.force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            output.display()
        )));
    }
    if !args.input.is_file() {
        return Err(CliError::msg(format!(
            "girdi dosyası bulunamadı veya normal bir dosya değil: {}",
            args.input.display()
        )));
    }
    let use_passphrase = args.passphrase || args.passphrase_file.is_some();
    if args.identity.is_empty() && !use_passphrase {
        return Err(CliError::msg(
            "en az bir --age-identity, --passphrase veya --passphrase-file gerekli",
        ));
    }
    let mut identities = Vec::new();
    for identity in &args.identity {
        let text = fs::read_to_string(identity).map_err(|e| {
            CliError::msg(format!(
                "age kimlik dosyası okunamadı ({}): {e}",
                identity.display()
            ))
        })?;
        let parsed = sable::age::parse_age_identity_file(&text).map_err(|e| {
            CliError::msg(format!(
                "age kimlik dosyası kullanılamadı ({}): {e}",
                identity.display()
            ))
        })?;
        identities.extend(parsed);
    }
    let passphrase = if use_passphrase {
        Some(obtain_passphrase(args.passphrase_file.as_deref(), false)?)
    } else {
        None
    };
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let armored_binary = {
        let file =
            File::open(&args.input).map_err(|e| CliError::msg(format!("girdi açılamadı: {e}")))?;
        let mut probe = BufReader::with_capacity(64 * 1024, file);
        if sable::age::is_age_armored(&mut probe)? {
            let decoded = tempfile::Builder::new()
                .prefix(".sable-age-bin-")
                .tempfile_in(parent)
                .map_err(|e| CliError::msg(format!("geçici dosya oluşturulamadı: {e}")))?;
            {
                let mut writer = BufWriter::new(decoded.as_file());
                sable::age::dearmor_age(&mut probe, &mut writer)?;
                writer.flush()?;
            }
            Some(decoded)
        } else {
            None
        }
    };
    let tmp = tempfile::Builder::new()
        .prefix(".sable-age-")
        .tempfile_in(parent)
        .map_err(|e| CliError::msg(format!("geçici dosya oluşturulamadı: {e}")))?;
    #[cfg(windows)]
    if let Err(e) = sable::winacl::restrict_to_owner(tmp.path()) {
        eprintln!("UYARI: geçici düz metin dosyası ACL'si sıkılaştırılamadı: {e}");
    }
    {
        let file = match &armored_binary {
            Some(decoded) => decoded
                .reopen()
                .map_err(|e| CliError::msg(format!("geçici age dosyası yeniden açılamadı: {e}")))?,
            None => File::open(&args.input)
                .map_err(|e| CliError::msg(format!("girdi açılamadı: {e}")))?,
        };
        let mut reader = BufReader::new(file);
        let mut writer = BufWriter::new(tmp.as_file());
        sable::age::decrypt_age_with(
            &mut reader,
            &mut writer,
            &identities,
            passphrase.as_ref().map(|p| p.as_str()),
        )?;
        writer.flush()?;
    }
    persist_age_output(tmp, &output, args.force)?;
    println!("age dosyası çözüldü: {}", output.display());
    println!("UYARI: age v1 yolu; Sable gönderen imzası doğrulanmadı (age imza taşımaz).");
    if passphrase.is_some() {
        println!("UYARI: scrypt parola tabanlı şifrelemedir; klasiktir, kuantum sonrası değildir.");
    }
    Ok(())
}

const OPENPGP_KEY_FILE_LIMIT: u64 = 8 * 1024 * 1024;

fn read_openpgp_key_file(path: &Path, what: &str) -> CliResult<Vec<u8>> {
    let meta = fs::metadata(path)
        .map_err(|e| CliError::msg(format!("{what} okunamadı ({}): {e}", path.display())))?;
    if !meta.is_file() {
        return Err(CliError::msg(format!(
            "{what} normal bir dosya değil: {}",
            path.display()
        )));
    }
    if meta.len() > OPENPGP_KEY_FILE_LIMIT {
        return Err(CliError::msg(format!(
            "{what} 8 MiB sınırından büyük: {}",
            path.display()
        )));
    }
    fs::read(path).map_err(|e| CliError::msg(format!("{what} okunamadı ({}): {e}", path.display())))
}

fn cmd_openpgp_encrypt(args: OpenPgpEncryptArgs) -> CliResult<()> {
    let output = args.output.clone().unwrap_or_else(|| {
        let suffix = if args.armor { ".gpg.asc" } else { ".gpg" };
        PathBuf::from(format!("{}{suffix}", args.input.display()))
    });
    ensure_distinct(&args.input, &output, "girdi ve çıktı aynı dosya olamaz")?;
    if let Some(sign_key) = &args.sign_key {
        ensure_distinct(
            sign_key,
            &output,
            "çıktı dosyası OpenPGP imza anahtarının üzerine yazamaz",
        )?;
    }
    ensure_output_replaceable(&output)?;
    if output.exists() && !args.force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            output.display()
        )));
    }
    if !args.input.is_file() {
        return Err(CliError::msg(format!(
            "girdi dosyası bulunamadı veya normal bir dosya değil: {}",
            args.input.display()
        )));
    }
    if args.symmetric && !args.recipients.is_empty() {
        return Err(CliError::msg(
            "--symmetric ile --recipient birlikte kullanılamaz; ya parola ya alıcı sertifikası seçin",
        ));
    }
    if !args.symmetric && args.recipients.is_empty() {
        return Err(CliError::msg(
            "en az bir --recipient <SERTİFİKA> gerekli (OpenPGP açık anahtarı); parola tabanlı mesaj için --symmetric kullanın",
        ));
    }
    if !args.symmetric && (args.message_passphrase || args.message_passphrase_file.is_some()) {
        return Err(CliError::msg(
            "--message-passphrase veya --message-passphrase-file yalnız --symmetric ile kullanılabilir",
        ));
    }
    let message_password = if args.symmetric {
        let message_flags = args.message_passphrase || args.message_passphrase_file.is_some();
        let alias_flags =
            args.sign_key.is_none() && (args.passphrase || args.passphrase_file.is_some());
        if message_flags && alias_flags {
            return Err(CliError::msg(
                "simetrik mesaj parolası iki kez verildi: --message-passphrase* ile --passphrase* arasında yalnız birini kullanın",
            ));
        }
        if message_flags {
            Some(obtain_passphrase(
                args.message_passphrase_file.as_deref(),
                true,
            )?)
        } else if alias_flags {
            Some(obtain_passphrase(args.passphrase_file.as_deref(), true)?)
        } else {
            return Err(CliError::msg(
                "--symmetric için mesaj parolası gerekli: --message-passphrase-file <DOSYA> veya --message-passphrase (--sign-key yoksa --passphrase-file/--passphrase da kullanılabilir)",
            ));
        }
    } else {
        if args.sign_key.is_none() && (args.passphrase || args.passphrase_file.is_some()) {
            return Err(CliError::msg(
                "--passphrase veya --passphrase-file yalnız --sign-key veya --symmetric ile kullanılabilir",
            ));
        }
        None
    };
    let mut recipients = Vec::new();
    for path in &args.recipients {
        let bytes = read_openpgp_key_file(path, "OpenPGP açık anahtarı")?;
        let parsed = sable::openpgp::OpenPgpRecipient::parse(&bytes).map_err(|e| {
            CliError::msg(format!(
                "OpenPGP alıcı sertifikası kullanılamadı ({}): {e}",
                path.display()
            ))
        })?;
        println!(
            "OpenPGP alıcısı: {} — parmak izi {}",
            path.display(),
            parsed.fingerprint()
        );
        recipients.push(parsed);
    }
    let signer = if let Some(path) = &args.sign_key {
        let bytes = read_openpgp_key_file(path, "OpenPGP imza gizli anahtarı")?;
        let identity = sable::openpgp::OpenPgpIdentity::parse(&bytes).map_err(|e| {
            CliError::msg(format!(
                "OpenPGP imza gizli anahtarı kullanılamadı ({}): {e}",
                path.display()
            ))
        })?;
        let use_passphrase = args.passphrase || args.passphrase_file.is_some();
        let passphrase = if use_passphrase {
            Some(obtain_passphrase(args.passphrase_file.as_deref(), false)?)
        } else {
            None
        };
        Some((identity, passphrase))
    } else {
        None
    };
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let tmp = tempfile::Builder::new()
        .prefix(".sable-pgp-")
        .tempfile_in(parent)
        .map_err(|e| CliError::msg(format!("geçici dosya oluşturulamadı: {e}")))?;
    let info = {
        let file =
            File::open(&args.input).map_err(|e| CliError::msg(format!("girdi açılamadı: {e}")))?;
        let mut reader = BufReader::new(file);
        let mut writer = BufWriter::new(tmp.as_file());
        let info = if let Some(password) = &message_password {
            if let Some((identity, sign_passphrase)) = &signer {
                sable::openpgp::encrypt_openpgp_password_signed(
                    &mut reader,
                    &mut writer,
                    password.as_str(),
                    identity,
                    sign_passphrase.as_ref().map(|p| p.as_str()),
                    args.armor,
                )
                .map_err(|e| {
                    CliError::msg(format!(
                        "OpenPGP imzalı simetrik şifreleme başarısız: {e}. İPUCU: imza anahtarı parola korumalıysa --passphrase-file veya --passphrase kullanın."
                    ))
                })?
            } else {
                sable::openpgp::encrypt_openpgp_password(
                    &mut reader,
                    &mut writer,
                    password.as_str(),
                    args.armor,
                )?;
                sable::openpgp::OpenPgpEncryptInfo::default()
            }
        } else if let Some((identity, passphrase)) = &signer {
            sable::openpgp::encrypt_openpgp_signed(
                &mut reader,
                &mut writer,
                &recipients,
                identity,
                passphrase.as_ref().map(|p| p.as_str()),
                args.armor,
            )
            .map_err(|e| {
                CliError::msg(format!(
                    "OpenPGP imzalı şifreleme başarısız: {e}. İPUCU: imza anahtarı parola korumalıysa --passphrase-file veya --passphrase kullanın."
                ))
            })?
        } else {
            sable::openpgp::encrypt_openpgp(&mut reader, &mut writer, &recipients, args.armor)?;
            sable::openpgp::OpenPgpEncryptInfo::default()
        };
        writer.flush()?;
        info
    };
    persist_age_output(tmp, &output, args.force)?;
    println!("OpenPGP mesajı yazıldı: {}", output.display());
    if args.symmetric {
        println!(
            "Simetrik OpenPGP mesajı: SKESK v4 + SEIPD v1 (AES-256); S2K yinelemeli-tuzlu SHA-256'dır ve bellek-sert değildir. Güçlü bir mesaj parolası kullanın."
        );
    }
    println!(
        "UYARI: OpenPGP yolu klasik OpenPGP kriptografisi kullanır (RSA/ECDH/Ed25519-Curve25519); Sable hibrit PQ şifrelemesi veya Sable gönderen imzası içermez."
    );
    if info.signed {
        println!(
            "OpenPGP imzası eklendi: {} ({})",
            info.signer_fingerprint.as_deref().unwrap_or("bilinmiyor"),
            if info.signer_is_subkey {
                "imzalama alt anahtarı"
            } else {
                "birincil anahtar"
            }
        );
        println!(
            "UYARI: Bu klasik bir OpenPGP imzasıdır; Sable gönderen imzası değildir. Alıcı, düz metni doğrulanmış saymak için openpgp-decrypt --verify-key kullanmalıdır; aksi halde çözme imzayı doğrulamadan uyarı verir."
        );
    } else {
        println!("UYARI: bu komut OpenPGP imzası eklemez; yalnız şifreleme yapar.");
    }
    Ok(())
}

fn cmd_openpgp_decrypt(args: OpenPgpDecryptArgs) -> CliResult<()> {
    let output = match args.output.clone() {
        Some(path) => path,
        None => {
            let name = args.input.to_string_lossy();
            match name
                .strip_suffix(".gpg")
                .or_else(|| name.strip_suffix(".asc"))
            {
                Some(base) if !base.is_empty() => PathBuf::from(base),
                _ => {
                    return Err(CliError::msg(
                        "girdi adı .gpg veya .asc ile bitmiyor; lütfen --output belirtin",
                    ));
                }
            }
        }
    };
    ensure_distinct(&args.input, &output, "girdi ve çıktı aynı dosya olamaz")?;
    for key in &args.keys {
        ensure_distinct(
            key,
            &output,
            "çıktı dosyası OpenPGP gizli anahtarının üzerine yazamaz",
        )?;
    }
    for key in &args.verify_keys {
        ensure_distinct(
            key,
            &output,
            "çıktı dosyası OpenPGP doğrulama sertifikasının üzerine yazamaz",
        )?;
    }
    ensure_output_replaceable(&output)?;
    if output.exists() && !args.force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            output.display()
        )));
    }
    if !args.input.is_file() {
        return Err(CliError::msg(format!(
            "girdi dosyası bulunamadı veya normal bir dosya değil: {}",
            args.input.display()
        )));
    }
    if args.symmetric {
        if !(args.passphrase || args.passphrase_file.is_some()) {
            return Err(CliError::msg(
                "--symmetric için mesaj parolası gerekli: --passphrase-file <DOSYA> veya --passphrase",
            ));
        }
    } else if args.keys.is_empty() {
        return Err(CliError::msg(
            "en az bir --key <GİZLİ_ANAHTAR> gerekli (OpenPGP gizli anahtarı); parola tabanlı mesaj için --symmetric kullanın",
        ));
    }
    let mut identities = Vec::new();
    for path in &args.keys {
        let bytes = read_openpgp_key_file(path, "OpenPGP gizli anahtarı")?;
        let parsed = sable::openpgp::OpenPgpIdentity::parse(&bytes).map_err(|e| {
            CliError::msg(format!(
                "OpenPGP gizli anahtarı kullanılamadı ({}): {e}",
                path.display()
            ))
        })?;
        identities.push(parsed);
    }
    let mut verify_keys = Vec::new();
    for path in &args.verify_keys {
        let bytes = read_openpgp_key_file(path, "OpenPGP doğrulama sertifikası")?;
        let parsed = sable::openpgp::OpenPgpRecipient::parse(&bytes).map_err(|e| {
            CliError::msg(format!(
                "OpenPGP doğrulama sertifikası kullanılamadı ({}): {e}",
                path.display()
            ))
        })?;
        verify_keys.push(parsed);
    }
    let use_passphrase = args.passphrase || args.passphrase_file.is_some();
    let passphrase = if use_passphrase {
        Some(obtain_passphrase(args.passphrase_file.as_deref(), false)?)
    } else {
        None
    };
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let tmp = tempfile::Builder::new()
        .prefix(".sable-pgp-")
        .tempfile_in(parent)
        .map_err(|e| CliError::msg(format!("geçici dosya oluşturulamadı: {e}")))?;
    #[cfg(windows)]
    if let Err(e) = sable::winacl::restrict_to_owner(tmp.path()) {
        eprintln!("UYARI: geçici düz metin dosyası ACL'si sıkılaştırılamadı: {e}");
    }
    let info = {
        let file =
            File::open(&args.input).map_err(|e| CliError::msg(format!("girdi açılamadı: {e}")))?;
        let mut reader = BufReader::new(file);
        let mut writer = BufWriter::new(tmp.as_file());
        let verified = if args.symmetric {
            let message_password = passphrase
                .as_ref()
                .map(|p| p.as_str())
                .ok_or_else(|| CliError::msg("--symmetric için mesaj parolası gerekli"))?;
            if verify_keys.is_empty() {
                sable::openpgp::decrypt_openpgp_password(&mut reader, &mut writer, message_password)
            } else {
                sable::openpgp::decrypt_openpgp_password_verified(
                    &mut reader,
                    &mut writer,
                    message_password,
                    &verify_keys,
                )
            }
        } else if verify_keys.is_empty() {
            sable::openpgp::decrypt_openpgp(
                &mut reader,
                &mut writer,
                &identities,
                passphrase.as_ref().map(|p| p.as_str()),
            )
        } else {
            sable::openpgp::decrypt_openpgp_verified(
                &mut reader,
                &mut writer,
                &identities,
                passphrase.as_ref().map(|p| p.as_str()),
                &verify_keys,
            )
        };
        let info = verified.map_err(|e| match &e {
            sable::Error::OpenPgp(_) => {
                CliError::msg(format!("OpenPGP imza doğrulaması başarısız: {e}"))
            }
            _ if args.symmetric => CliError::msg(format!(
                "OpenPGP mesajı çözülemedi: {e}. İPUCU: simetrik mesaj parolasının doğru olduğundan ve mesajın parola tabanlı bir OpenPGP mesajı olduğundan emin olun."
            )),
            _ => CliError::msg(format!(
                "OpenPGP mesajı çözülemedi: {e}. İPUCU: gizli anahtar parola korumalıysa --passphrase-file veya --passphrase kullanın; anahtarın mesajın alıcısı olduğundan emin olun."
            )),
        })?;
        writer.flush()?;
        info
    };
    persist_age_output(tmp, &output, args.force)?;
    println!("OpenPGP mesajı çözüldü: {}", output.display());
    if args.symmetric {
        println!("Parola tabanlı (simetrik) OpenPGP mesajı çözüldü.");
    }
    if info.compressed {
        println!("Bilgi: OpenPGP sıkıştırma katmanı açıldı.");
    }
    if !info.verified_by.is_empty() {
        println!("OpenPGP imzası doğrulandı: {}", info.verified_by.join(", "));
        println!(
            "Doğrulama açıkça verilen sertifikalarla yapıldı; güven ağı, iptal veya son kullanma politikası uygulanmadı."
        );
    } else if info.signed {
        println!(
            "UYARI: mesaj OpenPGP imzası taşıyor ancak --verify-key verilmedi; imza DOĞRULANMADI ve düz metin doğrulanmış sayılmaz."
        );
    } else {
        println!("UYARI: OpenPGP imzası doğrulanmadı (bu komut OpenPGP imza doğrulaması yapmaz).");
    }
    println!(
        "UYARI: OpenPGP yolu klasik OpenPGP kriptografisi kullanır; Sable hibrit PQ şifrelemesi veya Sable gönderen imzası yoktur."
    );
    Ok(())
}

fn print_openpgp_verification(info: &sable::openpgp::OpenPgpVerifyInfo, output: Option<&Path>) {
    let kind = match info.kind {
        sable::openpgp::OpenPgpVerifyKind::SignedMessage => "imzalı mesaj",
        sable::openpgp::OpenPgpVerifyKind::Clearsigned => "clearsigned mesaj",
        sable::openpgp::OpenPgpVerifyKind::Detached => "ayrık imza",
    };
    println!("OpenPGP {kind} doğrulandı: {}", info.verified_by.join(", "));
    if let Some(path) = output {
        println!("Doğrulanan düz metin yazıldı: {}", path.display());
    }
    println!(
        "Doğrulama açıkça verilen sertifikalarla yapıldı; güven ağı, iptal veya son kullanma politikası uygulanmadı."
    );
}

fn cmd_openpgp_verify(args: OpenPgpVerifyArgs) -> CliResult<()> {
    if !args.input.is_file() {
        return Err(CliError::msg(format!(
            "girdi dosyası bulunamadı veya normal bir dosya değil: {}",
            args.input.display()
        )));
    }
    let mut verify_keys = Vec::new();
    for path in &args.keys {
        let bytes = read_openpgp_key_file(path, "OpenPGP doğrulama sertifikası")?;
        let parsed = sable::openpgp::OpenPgpRecipient::parse(&bytes).map_err(|e| {
            CliError::msg(format!(
                "OpenPGP doğrulama sertifikası kullanılamadı ({}): {e}",
                path.display()
            ))
        })?;
        verify_keys.push(parsed);
    }
    if verify_keys.is_empty() {
        return Err(CliError::msg(
            "en az bir --key <SERTİFİKA> gerekli (OpenPGP açık anahtarı)",
        ));
    }
    if let Some(signature_path) = &args.signature {
        if args.output.is_some() {
            return Err(CliError::msg(
                "ayrık imza doğrulamasında düz metin çıktısı yoktur (--output kullanılamaz)",
            ));
        }
        let signature_bytes = read_openpgp_key_file(signature_path, "OpenPGP ayrık imzası")?;
        let file = File::open(&args.input)
            .map_err(|e| CliError::msg(format!("veri dosyası açılamadı: {e}")))?;
        let mut data = file;
        let info =
            sable::openpgp::verify_detached_openpgp(&mut data, &signature_bytes, &verify_keys)
                .map_err(|e| {
                    CliError::msg(format!("OpenPGP ayrık imza doğrulaması başarısız: {e}"))
                })?;
        print_openpgp_verification(&info, None);
        return Ok(());
    }

    let mut prefix = [0u8; 128];
    let file = File::open(&args.input)
        .map_err(|e| CliError::msg(format!("girdi dosyası açılamadı: {e}")))?;
    let mut probe = BufReader::new(file);
    let read = probe
        .read(&mut prefix)
        .map_err(|e| CliError::msg(format!("girdi okunamadı: {e}")))?;
    let bytes = &prefix[..read];
    let start = bytes
        .iter()
        .position(|byte| !byte.is_ascii_whitespace())
        .unwrap_or(bytes.len());
    let clearsigned = bytes[start..].starts_with(b"-----BEGIN PGP SIGNED MESSAGE-----");
    if clearsigned {
        if args.output.is_some() {
            return Err(CliError::msg(
                "clearsigned OpenPGP mesajında --output desteklenmiyor; düz metni çıkarmak için GnuPG kullanın",
            ));
        }
        let text = fs::read_to_string(&args.input)
            .map_err(|e| CliError::msg(format!("clearsigned mesaj UTF-8 olarak okunamadı: {e}")))?;
        let info =
            sable::openpgp::verify_clearsigned_openpgp(&text, &verify_keys).map_err(|e| {
                CliError::msg(format!("OpenPGP clearsigned doğrulaması başarısız: {e}"))
            })?;
        print_openpgp_verification(&info, None);
        return Ok(());
    }

    if let Some(output) = args.output.clone() {
        ensure_distinct(&args.input, &output, "girdi ve çıktı aynı dosya olamaz")?;
        for key in &args.keys {
            ensure_distinct(
                key,
                &output,
                "çıktı dosyası OpenPGP doğrulama sertifikasının üzerine yazamaz",
            )?;
        }
        ensure_output_replaceable(&output)?;
        if output.exists() && !args.force {
            return Err(CliError::msg(format!(
                "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
                output.display()
            )));
        }
        let parent = output
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let tmp = tempfile::Builder::new()
            .prefix(".sable-pgp-")
            .tempfile_in(parent)
            .map_err(|e| CliError::msg(format!("geçici dosya oluşturulamadı: {e}")))?;
        #[cfg(windows)]
        if let Err(e) = sable::winacl::restrict_to_owner(tmp.path()) {
            eprintln!("UYARI: geçici düz metin dosyası ACL'si sıkılaştırılamadı: {e}");
        }
        let info = {
            let file = File::open(&args.input)
                .map_err(|e| CliError::msg(format!("girdi açılamadı: {e}")))?;
            let mut reader = BufReader::new(file);
            let mut writer = BufWriter::new(tmp.as_file());
            let info =
                sable::openpgp::verify_signed_openpgp(&mut reader, &mut writer, &verify_keys)
                    .map_err(|e| {
                        CliError::msg(format!("OpenPGP imza doğrulaması başarısız: {e}"))
                    })?;
            writer.flush()?;
            info
        };
        persist_age_output(tmp, &output, args.force)?;
        print_openpgp_verification(&info, Some(&output));
    } else {
        let file =
            File::open(&args.input).map_err(|e| CliError::msg(format!("girdi açılamadı: {e}")))?;
        let mut reader = BufReader::new(file);
        let mut sink = std::io::sink();
        let info = sable::openpgp::verify_signed_openpgp(&mut reader, &mut sink, &verify_keys)
            .map_err(|e| CliError::msg(format!("OpenPGP imza doğrulaması başarısız: {e}")))?;
        print_openpgp_verification(&info, None);
    }
    Ok(())
}

fn cmd_openpgp_sign(args: OpenPgpSignArgs) -> CliResult<()> {
    let output = args.output.clone().unwrap_or_else(|| {
        let suffix = if args.clearsign {
            ".asc"
        } else if args.inline {
            if args.armor {
                ".signed.asc"
            } else {
                ".signed"
            }
        } else if args.armor {
            ".sig.asc"
        } else {
            ".sig"
        };
        PathBuf::from(format!("{}{suffix}", args.input.display()))
    });
    ensure_distinct(&args.input, &output, "girdi ve çıktı aynı dosya olamaz")?;
    ensure_distinct(
        &args.key,
        &output,
        "çıktı dosyası OpenPGP gizli anahtarının üzerine yazamaz",
    )?;
    ensure_output_replaceable(&output)?;
    if output.exists() && !args.force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            output.display()
        )));
    }
    if !args.input.is_file() {
        return Err(CliError::msg(format!(
            "girdi dosyası bulunamadı veya normal bir dosya değil: {}",
            args.input.display()
        )));
    }
    let key_bytes = read_openpgp_key_file(&args.key, "OpenPGP gizli anahtarı")?;
    let identity = sable::openpgp::OpenPgpIdentity::parse(&key_bytes).map_err(|e| {
        CliError::msg(format!(
            "OpenPGP gizli anahtarı kullanılamadı ({}): {e}",
            args.key.display()
        ))
    })?;
    let use_passphrase = args.passphrase || args.passphrase_file.is_some();
    let passphrase = if use_passphrase {
        Some(obtain_passphrase(args.passphrase_file.as_deref(), false)?)
    } else {
        None
    };
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let tmp = tempfile::Builder::new()
        .prefix(".sable-pgp-sign-")
        .tempfile_in(parent)
        .map_err(|e| CliError::msg(format!("geçici dosya oluşturulamadı: {e}")))?;
    let info = {
        let mut writer = BufWriter::new(tmp.as_file());
        let result = if args.clearsign {
            let text = fs::read_to_string(&args.input).map_err(|e| {
                CliError::msg(format!(
                    "clearsigned OpenPGP girdisi UTF-8 metin olarak okunamadı: {e}"
                ))
            })?;
            sable::openpgp::sign_openpgp_clearsigned(
                &text,
                &mut writer,
                &identity,
                passphrase.as_ref().map(|p| p.as_str()),
            )
        } else {
            let file = File::open(&args.input)
                .map_err(|e| CliError::msg(format!("girdi açılamadı: {e}")))?;
            let mut reader = BufReader::new(file);
            if args.inline {
                sable::openpgp::sign_openpgp_inline(
                    &mut reader,
                    &mut writer,
                    &identity,
                    passphrase.as_ref().map(|p| p.as_str()),
                    args.armor,
                )
            } else {
                sable::openpgp::sign_openpgp_detached(
                    &mut reader,
                    &mut writer,
                    &identity,
                    passphrase.as_ref().map(|p| p.as_str()),
                    args.armor,
                )
            }
        };
        let info = result.map_err(|e| {
            CliError::msg(format!(
                "OpenPGP imzası üretilemedi: {e}. İPUCU: gizli anahtar parola korumalıysa --passphrase-file veya --passphrase kullanın."
            ))
        })?;
        writer.flush()?;
        info
    };
    persist_age_output(tmp, &output, args.force)?;
    let kind = match info.kind {
        sable::openpgp::OpenPgpSignKind::Detached => "ayrık imza",
        sable::openpgp::OpenPgpSignKind::Clearsigned => "clearsigned mesaj",
        sable::openpgp::OpenPgpSignKind::SignedMessage => "imzalı mesaj",
    };
    println!("OpenPGP {kind} yazıldı: {}", output.display());
    println!(
        "İmzalayan: {} ({})",
        info.signer_fingerprint,
        if info.signer_is_subkey {
            "imzalama alt anahtarı"
        } else {
            "birincil anahtar"
        }
    );
    println!("Özet algoritması: SHA-256");
    println!(
        "İmza yalnızca açıkça verilen gizli anahtarla üretildi; güven ağı, iptal veya son kullanma politikası uygulanmadı."
    );
    println!(
        "UYARI: OpenPGP yolu klasik OpenPGP kriptografisidir; Sable hibrit PQ şifrelemesi veya Sable gönderen imzası yoktur."
    );
    Ok(())
}

fn cmd_tpm_seal(args: TpmSealArgs) -> CliResult<()> {
    let output = args
        .output
        .clone()
        .unwrap_or_else(|| PathBuf::from(format!("{}.tpm", args.key.display())));
    ensure_distinct(
        &args.key,
        &output,
        "gizli anahtar ve TPM parola dosyası aynı dosya olamaz",
    )?;
    ensure_output_replaceable(&output)?;
    if output.exists() && !args.force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            output.display()
        )));
    }
    if !args.key.is_file() {
        return Err(CliError::msg(format!(
            "gizli anahtar dosyası bulunamadı veya normal bir dosya değil: {}",
            args.key.display()
        )));
    }
    let passphrase = obtain_passphrase(args.passphrase_file.as_deref(), false)?;
    let identity = read_identity_file(&args.key, &passphrase).map_err(|e| {
        CliError::msg(format!(
            "gizli anahtar mevcut parola ile açılamadı ({}): {e}",
            args.key.display()
        ))
    })?;
    let public = identity.recipient_public();
    let label = sable::tpm::label_for_identity(&public.recipient_id_hex())?;
    let sealed = sable::tpm::seal_passphrase(&label, &passphrase)
        .map_err(|e| CliError::msg(format!("TPM ile mühürleme başarısız: {e}")))?;

    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut tmp = tempfile::Builder::new()
        .prefix(".sable-tpm-")
        .tempfile_in(parent)
        .map_err(|e| CliError::msg(format!("geçici dosya oluşturulamadı: {e}")))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        tmp.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| CliError::msg(format!("geçici dosya izinleri ayarlanamadı: {e}")))?;
    }
    tmp.write_all(sealed.as_bytes())
        .map_err(|e| CliError::msg(format!("TPM parola dosyası yazılamadı: {e}")))?;
    tmp.as_file()
        .sync_all()
        .map_err(|e| CliError::msg(format!("TPM parola dosyası diske yazılamadı: {e}")))?;
    #[cfg(windows)]
    if let Err(e) = sable::winacl::restrict_to_owner(tmp.path()) {
        eprintln!("UYARI: TPM parola dosyası ACL'si sıkılaştırılamadı: {e}");
    }
    persist_age_output(tmp, &output, args.force)?;
    println!("TPM mühürlü parola yazıldı: {}", output.display());
    println!("  Alıcı kimliği : {}", public.recipient_id_hex());
    println!("  Parmak izi    : {}", public.fingerprint_hex());
    println!("  TPM etiketi   : {label}");
    println!("Bu dosyayı --passphrase-file olarak kullanabilirsiniz (aynı TPM ve makinede).");
    println!(
        "UYARI: TPM mührü makineye bağlıdır; TPM temizlenir/değişirse veya dosya başka makineye kopyalanırsa açılamaz. Yedek parolanızı güvenli tutun."
    );
    println!(
        "UYARI: bu mod donanım varlığına dayanır; kullanıcı varlığı/biyometrik doğrulama istemez. Aynı makinede sizin kullanıcınız olarak çalışan kötü amaçlı yazılım mührü açabilir."
    );
    Ok(())
}

fn write_private_file(out: &Path, bytes: &[u8], force: bool, prefix: &str) -> CliResult<()> {
    ensure_output_replaceable(out)?;
    if out.exists() && !force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            out.display()
        )));
    }
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut tmp = tempfile::Builder::new()
        .prefix(prefix)
        .tempfile_in(parent)
        .map_err(|e| {
            CliError::msg(format!(
                "geçici dosya oluşturulamadı ({}): {e}",
                parent.display()
            ))
        })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        tmp.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| CliError::msg(format!("geçici dosya izinleri ayarlanamadı: {e}")))?;
    }
    tmp.write_all(bytes)
        .map_err(|e| CliError::msg(format!("dosya yazılamadı: {e}")))?;
    tmp.as_file()
        .sync_all()
        .map_err(|e| CliError::msg(format!("dosya diske yazılamadı: {e}")))?;
    #[cfg(windows)]
    if let Err(e) = sable::winacl::restrict_to_owner(tmp.path()) {
        eprintln!("UYARI: geçici dosya ACL'si sıkılaştırılamadı: {e}");
    }
    persist_age_output(tmp, out, force)
}

fn cmd_recovery_split(args: RecoverySplitArgs) -> CliResult<()> {
    let _ = args.passphrase;
    if !args.key.is_file() {
        return Err(CliError::msg(format!(
            "gizli anahtar dosyası bulunamadı veya normal bir dosya değil: {}",
            args.key.display()
        )));
    }
    if args.out_dir.exists() && !args.out_dir.is_dir() {
        return Err(CliError::msg(format!(
            "--out-dir mevcut bir dizin değil: {}",
            args.out_dir.display()
        )));
    }
    let passphrase = obtain_passphrase(args.passphrase_file.as_deref(), false)?;
    let identity = read_identity_file(&args.key, &passphrase).map_err(|e| {
        CliError::msg(format!(
            "gizli anahtar mevcut parola ile açılamadı ({}): {e}",
            args.key.display()
        ))
    })?;
    let public = identity.recipient_public();
    let recipient_id = public.recipient_id_hex();
    let encoded =
        sable::recovery::split_passphrase(&passphrase, &recipient_id, args.shares, args.threshold)
            .map_err(|e| CliError::msg(format!("kurtarma paylaşımları oluşturulamadı: {e}")))?;

    let target_paths: Vec<PathBuf> = (1..=args.shares)
        .map(|index| {
            args.out_dir
                .join(format!("share-{index}-of-{}.sable-recovery", args.shares))
        })
        .collect();
    for path in &target_paths {
        ensure_distinct(
            &args.key,
            path,
            "paylaşım dosyası gizli anahtarın üzerine yazamaz",
        )?;
        ensure_output_replaceable(path)?;
        if path.exists() && !args.force {
            return Err(CliError::msg(format!(
                "paylaşım dosyası zaten var: {} (üzerine yazmak için --force)",
                path.display()
            )));
        }
    }
    if !args.out_dir.exists() {
        fs::create_dir_all(&args.out_dir).map_err(|e| {
            CliError::msg(format!(
                "paylaşım dizini oluşturulamadı ({}): {e}",
                args.out_dir.display()
            ))
        })?;
    }
    let mut written: Vec<PathBuf> = Vec::new();
    for (path, text) in target_paths.iter().zip(encoded.iter()) {
        if let Err(e) = write_private_file(path, text.as_bytes(), args.force, ".sable-recovery-") {
            for done in &written {
                let _ = fs::remove_file(done);
            }
            return Err(e);
        }
        written.push(path.clone());
    }

    println!(
        "Kurtarma paylaşımları yazıldı: {} paylaşım, eşik {}",
        args.shares, args.threshold
    );
    for path in &target_paths {
        println!("  {}", path.display());
    }
    println!("  Alıcı kimliği : {recipient_id}");
    println!("  Parmak izi    : {}", public.fingerprint_hex());
    println!("Kurtarma için eşik sayıda paylaşım ve aynı .sdrk dosyası gerekir.");
    println!(
        "UYARI: Eşik sayıda paylaşımı ele geçiren kişi parolayı ve kimliği ele geçirebilir; paylaşımları birbirinden ayrı, güvenli konumlarda saklayın."
    );
    println!(
        "UYARI: Bu çevrimdışı bir kurtarma yardımcısıdır; kurtarma servisi, escrow veya doğrulanabilir paylaşım değildir. Parolayı `sable passwd` ile değiştirirseniz eski paylaşımlar geçersiz olur."
    );
    Ok(())
}

fn cmd_recovery_combine(args: RecoveryCombineArgs) -> CliResult<()> {
    if !args.key.is_file() {
        return Err(CliError::msg(format!(
            "gizli anahtar dosyası bulunamadı veya normal bir dosya değil: {}",
            args.key.display()
        )));
    }
    ensure_distinct(
        &args.key,
        &args.output,
        "çıktı dosyası gizli anahtarın üzerine yazamaz",
    )?;
    ensure_output_replaceable(&args.output)?;
    if args.output.exists() && !args.force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            args.output.display()
        )));
    }
    let mut texts: Vec<Vec<u8>> = Vec::with_capacity(args.shares.len());
    for path in &args.shares {
        ensure_distinct(
            path,
            &args.output,
            "çıktı dosyası bir kurtarma paylaşımının üzerine yazamaz",
        )?;
        if !path.is_file() {
            return Err(CliError::msg(format!(
                "kurtarma paylaşımı bulunamadı veya normal bir dosya değil: {}",
                path.display()
            )));
        }
        let size = fs::metadata(path)
            .map_err(|e| {
                CliError::msg(format!(
                    "kurtarma paylaşımı incelenemedi ({}): {e}",
                    path.display()
                ))
            })?
            .len();
        if size > sable::recovery::SHARE_FILE_LIMIT as u64 {
            return Err(CliError::msg(format!(
                "kurtarma paylaşımı 16 KiB sınırından büyük: {}",
                path.display()
            )));
        }
        let bytes = fs::read(path).map_err(|e| {
            CliError::msg(format!(
                "kurtarma paylaşımı okunamadı ({}): {e}",
                path.display()
            ))
        })?;
        texts.push(bytes);
    }
    let combined = sable::recovery::combine_share_texts(&texts)
        .map_err(|e| CliError::msg(format!("kurtarma paylaşımları birleştirilemedi: {e}")))?;
    let identity = read_identity_file(&args.key, combined.passphrase.as_str()).map_err(|_| {
        CliError::msg(
            "birleştirilen parola bu gizli anahtarı açmıyor; yanlış veya bozuk paylaşımlar ya da parola sonradan değiştirilmiş olabilir",
        )
    })?;
    write_private_file(
        &args.output,
        combined.passphrase.as_bytes(),
        args.force,
        ".sable-recovered-",
    )?;
    let public = identity.recipient_public();
    println!("Kurtarılan parola yazıldı: {}", args.output.display());
    println!("  Alıcı kimliği : {}", public.recipient_id_hex());
    println!("  Parmak izi    : {}", public.fingerprint_hex());
    println!(
        "  Paylaşım seti : {} (eşik {}/{})",
        combined.set_id_hex, combined.threshold, combined.shares
    );
    println!("  Kullanılan paylaşım: {}", combined.used_shares);
    println!(
        "Parola bu gizli anahtarla doğrulandı. Çıktı dosyası özel izinlerle yazıldı; işiniz bitince güvenli biçimde silin."
    );
    println!(
        "UYARI: Bu dosya kimlik parolanızdır. Paylaşımları ve parolayı aynı yerde saklamayın; kurtarma sonrası paylaşımları yeniden oluşturmayı değerlendirin."
    );
    Ok(())
}

fn cmd_passwd(args: PasswdArgs) -> CliResult<()> {
    if !args.key.is_file() {
        return Err(CliError::msg(format!(
            "gizli anahtar dosyası bulunamadı veya normal bir dosya değil: {}",
            args.key.display()
        )));
    }
    if args.argon_mem_kib < 19_456 || args.argon_t < 2 {
        eprintln!(
            "UYARI: Argon2id parametreleri OWASP asgarisinin (19 MiB, t=2, p=1) altında; çevrimdışı parola tahminine direnç düşer."
        );
    }
    let old_passphrase = obtain_passphrase(args.old_passphrase_file.as_deref(), false)?;
    let identity = read_identity_file(&args.key, &old_passphrase)
        .map_err(|e| CliError::msg(format!("mevcut parola ile kimlik açılamadı: {e}")))?;
    let new_passphrase = obtain_passphrase(
        args.new_passphrase_file.as_deref(),
        args.new_passphrase_file.is_none(),
    )?;
    if new_passphrase.chars().count() < 8 {
        return Err(CliError::msg("yeni parola en az 8 karakter olmalı"));
    }
    let params = IdentityFileParams {
        m_cost_kib: args.argon_mem_kib,
        t_cost: args.argon_t,
        p_cost: args.argon_p,
    };
    let sealed = seal_identity(&identity, &new_passphrase, params)?;
    let parent = args
        .key
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut tmp = tempfile::Builder::new()
        .prefix(".sable-passwd-")
        .tempfile_in(parent)
        .map_err(|e| CliError::msg(format!("geçici anahtar dosyası oluşturulamadı: {e}")))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        tmp.as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    tmp.write_all(&sealed)?;
    tmp.as_file().sync_all()?;
    #[cfg(windows)]
    if let Err(e) = sable::winacl::restrict_to_owner(tmp.path()) {
        eprintln!("UYARI: yeni anahtar dosyası ACL'si sıkılaştırılamadı: {e}");
    }
    tmp.persist(&args.key)
        .map_err(|e| CliError::msg(format!("anahtar dosyası güncellenemedi: {}", e.error)))?;
    let public = identity.recipient_public();
    println!("Parola değiştirildi: {}", args.key.display());
    println!("  Alıcı kimliği : {}", public.recipient_id_hex());
    println!("  Parmak izi    : {}", public.fingerprint_hex());
    println!("Eski parola artık çalışmaz; açık anahtar dosyaları değişmedi.");
    Ok(())
}

fn cmd_inspect(input: &Path, json: bool) -> CliResult<()> {
    let (mut reader, _armor_tmp) = open_container(input)?;
    let info = inspect(&mut reader)?;
    if json {
        // This output is intentionally assembled by hand: all interpolated
        // strings are validated hex identifiers, and avoiding a JSON runtime
        // dependency keeps the release binary small.
        println!("{{");
        println!("  \"version\": {},", info.version);
        println!("  \"suite\": {},", info.suite);
        println!("  \"chunk_size\": {},", info.chunk_size);
        println!("  \"file_id_hex\": \"{}\",", info.file_id_hex);
        print!("  \"recipients\": [");
        for (i, recipient) in info.recipients.iter().enumerate() {
            if i > 0 {
                print!(", ");
            }
            print!(
                "{{\"recipient_id_hex\": \"{}\"}}",
                recipient.recipient_id_hex
            );
        }
        println!("],");
        println!(
            "  \"signature_present\": {},",
            info.version == SIGNED_FORMAT_VERSION
        );
        // inspect imza doğrulaması yapmaz; null = kontrol edilmedi (otomasyon verify --json kullanmalı)
        println!("  \"signature_verified\": null");
        println!("}}");
        return Ok(());
    }
    println!("Sable konteyneri");
    println!("  Biçim sürümü   : {}", info.version);
    let suite_desc = if info.suite == SUITE_X25519_SSH_ED25519_AES256GCM {
        "X25519 (SSH Ed25519, classical-only; no ML-KEM)"
    } else {
        "X25519 + ML-KEM-768 / HKDF-SHA-256 / AES-256-GCM"
    };
    println!("  Suite          : {} ({suite_desc})", info.suite);
    println!("  Parça boyutu   : {} bayt", info.chunk_size);
    println!("  Dosya kimliği  : {}", info.file_id_hex);
    println!("  Alıcı sayısı   : {}", info.recipients.len());
    for (i, recipient) in info.recipients.iter().enumerate() {
        println!(
            "    {}. alıcı kimliği: {}",
            i + 1,
            recipient.recipient_id_hex
        );
    }
    if info.version == sable::FORMAT_VERSION {
        println!("  İmza           : yok (v1 imzasız konteyner)");
    } else {
        println!(
            "  İmza           : v2 imza footer'ı (Ed25519 + ML-DSA-65); inspect imzayı doğrulamaz"
        );
    }
    println!("Not: başlık yalnızca AEAD anahtarıyla birlikte doğrulanır; inspect kimlik doğrulaması yapmaz.");
    Ok(())
}

fn cmd_verify(args: VerifyArgs) -> CliResult<()> {
    let (mut reader, _armor_tmp) = open_container(&args.input)?;
    let signer = verify_signature(&mut reader).map_err(|e| {
        let message = e.to_string();
        let message = if message.starts_with("gönderen imzası doğrulanamadı: ") {
            message
        } else {
            format!("gönderen imzası doğrulanamadı: {message}")
        };
        CliError::msg(message)
    })?;

    let expected = if let Some(expected_path) = args.from {
        let expected = read_signer_public_file(&expected_path).map_err(|e| {
            CliError::msg(format!(
                "imza açık anahtarı okunamadı ({}): {e}",
                expected_path.display()
            ))
        })?;
        if expected.fingerprint() != signer.fingerprint() {
            return Err(CliError::msg("imzalayan beklenen anahtar değil"));
        }
        Some(expected)
    } else {
        None
    };
    if args.trusted && !is_trusted(signer.fingerprint_hex().as_str())? {
        return Err(CliError::msg(
            "imzalayan yerel güven deposunda değil; önce `sable trust add <sigpub>` kullanın",
        ));
    }
    let pinned = expected.is_some() || args.trusted;

    if args.json {
        println!("{{");
        println!("  \"format_version\": {},", SIGNED_FORMAT_VERSION);
        println!("  \"signature_verified\": true,");
        println!(
            "  \"signer_fingerprint_hex\": \"{}\",",
            signer.fingerprint_hex()
        );
        println!("  \"signer_pinned\": {}", pinned);
        println!("}}");
        return Ok(());
    }

    println!("Gönderen imzası doğrulandı (Ed25519 + ML-DSA-65).");
    println!("İmza parmak izi: {}", signer.fingerprint_hex());
    if expected.is_some() {
        println!("Beklenen imza anahtarıyla eşleşiyor.");
    } else if args.trusted {
        println!("İmzalayan yerel güven deposunda.");
    } else {
        println!("Güvenilir kanaldan doğrulayın veya --from <sigpub> kullanın.");
    }
    Ok(())
}

fn cmd_identity(key: &Path, json: bool) -> CliResult<()> {
    let mut text = String::new();
    File::open(key)?.take(16 * 1024).read_to_string(&mut text)?;
    if text.trim_start().starts_with(SIGNER_PUBLIC_TEXT_PREFIX) {
        let signer = SignerPublic::decode_text(&text)
            .map_err(|e| CliError::msg(format!("imza açık anahtarı okunamadı: {e}")))?;
        if json {
            println!("{{");
            println!("  \"kind\": \"signer\",");
            println!("  \"fingerprint_hex\": \"{}\",", signer.fingerprint_hex());
            println!("  \"size_bytes\": {SIGNER_PUBLIC_LEN}");
            println!("}}");
            return Ok(());
        }
        println!("İmza açık anahtarı (Ed25519 + ML-DSA-65)");
        println!("İmza parmak izi (SHA-256)  : {}", signer.fingerprint_hex());
        println!("İmza açık anahtar boyutu   : {SIGNER_PUBLIC_LEN} bayt");
        return Ok(());
    }
    let public = read_public_key_file(key)
        .map_err(|e| CliError::msg(format!("açık anahtar okunamadı ({}): {e}", key.display())))?;
    if json {
        println!("{{");
        println!("  \"kind\": \"recipient\",");
        println!("  \"recipient_id_hex\": \"{}\",", public.recipient_id_hex());
        println!("  \"fingerprint_hex\": \"{}\",", public.fingerprint_hex());
        println!("  \"size_bytes\": {RECIPIENT_PUBLIC_LEN}");
        println!("}}");
        return Ok(());
    }
    println!(
        "Alıcı kimliği (recipient id): {}",
        public.recipient_id_hex()
    );
    println!("Parmak izi (SHA-256)        : {}", public.fingerprint_hex());
    println!(
        "Açık anahtar boyutu         : {} bayt",
        RECIPIENT_PUBLIC_LEN
    );
    Ok(())
}

fn json_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn cmd_doctor(args: DoctorArgs) -> CliResult<()> {
    let mut checks: Vec<(&str, bool, String)> = Vec::new();
    checks.push((
        "version",
        true,
        format!("sable {} ({STATUS})", env!("CARGO_PKG_VERSION")),
    ));
    checks.push((
        "platform",
        true,
        format!("{}/{}", std::env::consts::OS, std::env::consts::ARCH),
    ));
    let temp_result = (|| -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let probe = dir.path().join("write-test");
        fs::write(&probe, b"sable-doctor")?;
        if fs::read(&probe)? != b"sable-doctor" {
            return Err(std::io::Error::other("okuma doğrulaması başarısız"));
        }
        Ok(())
    })();
    match temp_result {
        Ok(()) => checks.push(("temp_dir", true, "geçici dizin yazılabilir".to_string())),
        Err(e) => checks.push((
            "temp_dir",
            false,
            format!("geçici dizin kullanılamıyor: {e}"),
        )),
    }
    if let Some(path) = args.passphrase_file.as_deref() {
        match read_passphrase_file(path) {
            Ok(_) => checks.push((
                "passphrase_file",
                true,
                "okunabilir; izinler uygun; içerik gösterilmez".to_string(),
            )),
            Err(e) => checks.push(("passphrase_file", false, format!("geçersiz: {e}"))),
        }
    }
    let all_ok = checks.iter().all(|(_, ok, _)| *ok);
    if args.json {
        println!("{{");
        println!("  \"command\": \"doctor\",");
        println!("  \"version\": \"{}\",", env!("CARGO_PKG_VERSION"));
        println!("  \"status\": \"{STATUS}\",");
        println!("  \"ok\": {all_ok},");
        println!("  \"checks\": [");
        for (index, (name, ok, detail)) in checks.iter().enumerate() {
            let comma = if index + 1 == checks.len() { "" } else { "," };
            println!(
                "    {{\"name\": \"{}\", \"ok\": {ok}, \"detail\": \"{}\"}}{comma}",
                name,
                json_escape(detail)
            );
        }
        println!("  ]");
        println!("}}");
    } else {
        println!(
            "Sable doctor — sable {} ({STATUS})",
            env!("CARGO_PKG_VERSION")
        );
        for (name, ok, detail) in &checks {
            println!("[{}] {name}: {detail}", if *ok { "OK" } else { "HATA" });
        }
        println!(
            "{}",
            if all_ok {
                "Tüm kontroller geçti."
            } else {
                "Bir veya daha fazla kontrol başarısız."
            }
        );
    }
    if all_ok {
        Ok(())
    } else {
        Err(CliError::msg(
            "doctor: bir veya daha fazla kontrol başarısız",
        ))
    }
}

fn cmd_quickstart() -> CliResult<()> {
    let temp = tempfile::tempdir()
        .map_err(|e| CliError::msg(format!("quickstart: geçici klasör oluşturulamadı: {e}")))?;
    let dir = temp.path();
    let passphrase = dir.join("quickstart-passphrase.txt");
    fs::write(&passphrase, "sable-quickstart-demo-not-a-secret\n")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&passphrase, fs::Permissions::from_mode(0o600))?;
    }

    let key = dir.join("quickstart.sdrk");
    let public = dir.join("quickstart.sdrpub");
    let signer_public = dir.join("quickstart.sigpub");
    let plain = dir.join("message.txt");
    let container = dir.join("message.txt.sdr");
    let restored = dir.join("restored.txt");
    let original = b"Sable quickstart: temporary demo data, not a real secret.\n";
    fs::write(&plain, original)?;

    println!("Sable quickstart — geçici demo klasörü: {}", dir.display());
    println!("Bu demo gerçek sırlar için değildir; geçici klasör sonunda silinir.");
    cmd_keygen(KeygenArgs {
        out: key.clone(),
        public_out: None,
        signer_public_out: None,
        passphrase_file: Some(passphrase.clone()),
        argon_mem_kib: 19_456,
        argon_t: 2,
        argon_p: 1,
    })?;
    cmd_encrypt(EncryptArgs {
        input: plain,
        recipients: vec![public],
        ssh_recipients: Vec::new(),
        output: Some(container.clone()),
        force: false,
        sign: Some(key.clone()),
        passphrase_file: Some(passphrase.clone()),
        armor: false,
    })?;
    cmd_verify(VerifyArgs {
        input: container.clone(),
        from: Some(signer_public.clone()),
        trusted: false,
        json: false,
    })?;
    cmd_decrypt(DecryptArgs {
        input: container,
        key: Some(key),
        ssh_key: None,
        output: Some(restored.clone()),
        force: false,
        passphrase_file: Some(passphrase),
        from: Some(signer_public),
        trusted: false,
        require_signature: true,
        json: false,
    })?;
    if fs::read(&restored)? != original {
        return Err(CliError::msg(
            "quickstart: geri okunan içerik özgün dosyayla eşleşmiyor",
        ));
    }
    println!("Quickstart tamamlandı: şifrele → imzala → doğrula → çöz turu başarılı.");
    Ok(())
}

fn trust_store_path() -> CliResult<PathBuf> {
    if let Some(path) = std::env::var_os("SABLE_TRUST_STORE") {
        return Ok(PathBuf::from(path));
    }
    #[cfg(windows)]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return Ok(PathBuf::from(appdata)
                .join("sable")
                .join("trusted_signers.tsv"));
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            return Ok(PathBuf::from(xdg).join("sable").join("trusted_signers.tsv"));
        }
        if let Some(home) = std::env::var_os("HOME") {
            return Ok(PathBuf::from(home)
                .join(".config")
                .join("sable")
                .join("trusted_signers.tsv"));
        }
    }
    Err(CliError::msg(
        "güven deposu yolu belirlenemedi; SABLE_TRUST_STORE ayarlayın",
    ))
}

fn read_trust_store() -> CliResult<Vec<(String, String)>> {
    let path = trust_store_path()?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(&path)
        .map_err(|e| CliError::msg(format!("güven deposu okunamadı ({}): {e}", path.display())))?;
    let mut entries = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (fingerprint, label) = line.split_once('\t').unwrap_or((line, ""));
        let fingerprint = fingerprint.trim().to_ascii_lowercase();
        if fingerprint.len() != 64 || !fingerprint.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(CliError::msg(format!(
                "güven deposu bozuk: satır {} geçerli parmak izi değil",
                index + 1
            )));
        }
        entries.push((fingerprint, label.trim().to_string()));
    }
    Ok(entries)
}

fn write_trust_store(entries: &[(String, String)]) -> CliResult<()> {
    let path = trust_store_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut sorted = entries.to_vec();
    sorted.sort();
    sorted.dedup();
    let mut text = String::from("# Sable local trusted signer fingerprints (tab-separated)\n");
    for (fingerprint, label) in sorted {
        text.push_str(&fingerprint);
        text.push('\t');
        text.push_str(&label);
        text.push('\n');
    }
    fs::write(&path, text)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(windows)]
    {
        if let Err(e) = sable::winacl::restrict_to_owner(&path) {
            eprintln!("UYARI: güven deposu ACL'si sıkılaştırılamadı: {e}");
        }
    }
    Ok(())
}

fn is_trusted(fingerprint: &str) -> CliResult<bool> {
    let wanted = fingerprint.to_ascii_lowercase();
    Ok(read_trust_store()?.iter().any(|(fp, _)| *fp == wanted))
}

fn cmd_trust(args: TrustArgs) -> CliResult<()> {
    match args.command {
        TrustCommand::Add { key, label } => {
            let signer = read_signer_public_file(&key).map_err(|e| {
                CliError::msg(format!(
                    "imza açık anahtarı okunamadı ({}): {e}",
                    key.display()
                ))
            })?;
            let fingerprint = signer.fingerprint_hex();
            let default_label = key
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("signer")
                .to_string();
            let label: String = label
                .unwrap_or(default_label)
                .chars()
                .map(|c| if c.is_control() { ' ' } else { c })
                .collect::<String>()
                .trim()
                .chars()
                .take(200)
                .collect();
            let mut entries = read_trust_store()?;
            if let Some(entry) = entries.iter_mut().find(|(fp, _)| *fp == fingerprint) {
                entry.1 = label;
            } else {
                entries.push((fingerprint.clone(), label));
            }
            write_trust_store(&entries)?;
            println!("Güven deposuna eklendi: {fingerprint}");
            Ok(())
        }
        TrustCommand::List { json } => {
            let entries = read_trust_store()?;
            if json {
                println!("{{\"trusted\": [");
                for (index, (fingerprint, label)) in entries.iter().enumerate() {
                    let comma = if index + 1 == entries.len() { "" } else { "," };
                    println!(
                        "  {{\"fingerprint_hex\": \"{}\", \"label\": \"{}\"}}{comma}",
                        fingerprint,
                        json_escape(label)
                    );
                }
                println!("]}}");
            } else if entries.is_empty() {
                println!("Güven deposu boş.");
            } else {
                for (fingerprint, label) in entries {
                    if label.is_empty() {
                        println!("{fingerprint}");
                    } else {
                        println!("{fingerprint}\t{label}");
                    }
                }
            }
            Ok(())
        }
        TrustCommand::Remove { fingerprint } => {
            let wanted = fingerprint.trim().to_ascii_lowercase();
            let mut entries = read_trust_store()?;
            let before = entries.len();
            entries.retain(|(fp, _)| *fp != wanted);
            if entries.len() == before {
                return Err(CliError::msg("parmak izi güven deposunda bulunamadı"));
            }
            write_trust_store(&entries)?;
            println!("Güven deposundan kaldırıldı: {wanted}");
            Ok(())
        }
        TrustCommand::Check { key, json } => {
            let signer = read_signer_public_file(&key).map_err(|e| {
                CliError::msg(format!(
                    "imza açık anahtarı okunamadı ({}): {e}",
                    key.display()
                ))
            })?;
            let fingerprint = signer.fingerprint_hex();
            let trusted = is_trusted(&fingerprint)?;
            if json {
                println!("{{\"trusted\": {trusted}, \"fingerprint_hex\": \"{fingerprint}\"}}");
            } else if trusted {
                println!("Güvenilir imzalayan: {fingerprint}");
            } else {
                println!("Güvenilir değil: {fingerprint}");
                println!("Eklemek için: sable trust add <sigpub>");
            }
            Ok(())
        }
    }
}

const _: () = {
    assert!(CHUNK_SIZE == 64 * 1024);
    assert!(SUITE_HYBRID_X25519_MLKEM768_AES256GCM == 1);
};
