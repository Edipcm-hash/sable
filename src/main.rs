//! Sable komut satırı arayüzü (MVP).

#![forbid(unsafe_code)]

use std::fmt;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use sable::container::{encrypt, inspect, CHUNK_SIZE, SUITE_HYBRID_X25519_MLKEM768_AES256GCM};
use sable::identity::{
    read_identity_file, read_public_key_file, write_identity_file, write_public_key_file, Identity,
    IdentityFileParams, RecipientPublic, RECIPIENT_PUBLIC_LEN,
};
use zeroize::Zeroizing;

const WARNING: &str = concat!(
    "UYARI: Sable v",
    env!("CARGO_PKG_VERSION"),
    " bir ALPHA/MVP'dir; bağımsız denetimden geçmemiştir, üretimde kullanmayın."
);

#[derive(Parser)]
#[command(
    name = "sable",
    version,
    about = "Sable — hibrit kuantum sonrası dosya şifreleme (MVP)",
    long_about = "Sable: X25519 + ML-KEM-768 hibrit anahtar kapsülleme, HKDF-SHA-256, \
                  AES-256-GCM parçalı akış şifreleme ve Argon2id korumalı kimlikler.\n\n\
                  UYARI: Bu bir MVP'dir; bağımsız denetimden geçmemiştir, üretimde kullanmayın."
)]
#[command(
    after_help = "Örnekler:\n  sable keygen --out alice.sdrk\n  sable encrypt belge.txt --to alice.sdrpub\n  sable decrypt belge.txt.sdr --key alice.sdrk\n  sable inspect belge.txt.sdr"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Yeni bir kimlik üretir (gizli .sdrk + açık .sdrpub)
    Keygen(KeygenArgs),
    /// Bir dosyayı bir veya daha fazla alıcı için şifreler
    Encrypt(EncryptArgs),
    /// Bir Sable konteynerini kimliğinizle çözer
    Decrypt(DecryptArgs),
    /// Bir konteynerin parola gerektirmeyen başlık özetini gösterir
    Inspect {
        /// İncelenecek .sdr dosyası
        input: PathBuf,
    },
    /// Bir açık anahtar dosyasının alıcı kimliğini ve parmak izini gösterir
    Identity {
        /// Açık anahtar dosyası (.sdrpub)
        key: PathBuf,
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
struct EncryptArgs {
    /// Şifrelenecek düz metin dosyası
    #[arg(value_name = "DOSYA")]
    input: PathBuf,
    /// Alıcı açık anahtar dosyası (.sdrpub); birden fazla alıcı için tekrarlayın
    #[arg(long = "to", value_name = "PUBKEY", required = true)]
    recipients: Vec<PathBuf>,
    /// Çıktı dosyası (varsayılan: <girdi>.sdr)
    #[arg(long, short = 'o', value_name = "DOSYA")]
    output: Option<PathBuf>,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct DecryptArgs {
    /// Çözülecek Sable konteyneri (.sdr)
    #[arg(value_name = "DOSYA")]
    input: PathBuf,
    /// Gizli anahtar dosyası (.sdrk)
    #[arg(long, short = 'k', value_name = "ANAHTAR")]
    key: PathBuf,
    /// Çıktı dosyası (varsayılan: .sdr uzantısı kaldırılmış ad)
    #[arg(long, short = 'o', value_name = "DOSYA")]
    output: Option<PathBuf>,
    /// Var olan çıktının üzerine yaz
    #[arg(long)]
    force: bool,
    /// Parolayı etkileşimsiz okumak için dosya yolu (otomasyon/test)
    #[arg(long, value_name = "DOSYA")]
    passphrase_file: Option<PathBuf>,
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
        Command::Keygen(args) => cmd_keygen(args),
        Command::Encrypt(args) => cmd_encrypt(args),
        Command::Decrypt(args) => cmd_decrypt(args),
        Command::Inspect { input } => cmd_inspect(&input),
        Command::Identity { key } => cmd_identity(&key),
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
        if first.as_str() != second.as_str() {
            return Err(CliError::msg("parolalar eşleşmiyor"));
        }
    }
    Ok(first)
}

fn read_passphrase_file(path: &Path) -> CliResult<Zeroizing<String>> {
    let mut bytes = Zeroizing::new(fs::read(path)?);
    while matches!(bytes.last(), Some(b'\n' | b'\r')) {
        bytes.pop();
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

fn default_encrypt_output(input: &Path) -> PathBuf {
    let mut os = input.as_os_str().to_os_string();
    os.push(".sdr");
    PathBuf::from(os)
}

fn default_decrypt_output(input: &Path) -> Option<PathBuf> {
    let name = input.file_name()?.to_str()?;
    let stripped = name.strip_suffix(".sdr")?;
    if stripped.is_empty() {
        return None;
    }
    Some(input.with_file_name(stripped))
}

fn cmd_keygen(args: KeygenArgs) -> CliResult<()> {
    let public_out = args
        .public_out
        .clone()
        .unwrap_or_else(|| default_public_path(&args.out));
    ensure_distinct(
        &args.out,
        &public_out,
        "gizli ve açık anahtar yolları aynı olamaz",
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

    let passphrase = obtain_passphrase(args.passphrase_file.as_deref(), true)?;
    if passphrase.chars().count() < 8 {
        return Err(CliError::msg("parola en az 8 karakter olmalı"));
    }

    let params = IdentityFileParams {
        m_cost_kib: args.argon_mem_kib,
        t_cost: args.argon_t,
        p_cost: args.argon_p,
    };
    let identity = Identity::generate()?;
    let public = identity.recipient_public();

    // Önce açık anahtarı yaz; gizli anahtar yazımı başarısız olursa geri al.
    write_public_key_file(&public_out, &public)?;
    if let Err(e) = write_identity_file(&args.out, &identity, &passphrase, params) {
        let _ = fs::remove_file(&public_out);
        return Err(e.into());
    }

    eprintln!("{WARNING}");
    println!("Kimlik oluşturuldu.");
    println!("  Gizli anahtar : {}", args.out.display());
    println!("  Açık anahtar  : {}", public_out.display());
    println!("  Alıcı kimliği : {}", public.recipient_id_hex());
    println!("  Parmak izi    : {}", public.fingerprint_hex());
    println!("  Açık anahtar boyutu: {RECIPIENT_PUBLIC_LEN} bayt");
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

fn commit_temp(tmp: tempfile::NamedTempFile, out: &Path, force: bool) -> CliResult<()> {
    if out.exists() {
        if !force {
            return Err(CliError::msg(format!(
                "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
                out.display()
            )));
        }
        fs::remove_file(out)?;
    }
    tmp.persist(out)
        .map_err(|e| CliError::msg(format!("çıktı dosyası yazılamadı: {}", e.error)))?;
    Ok(())
}

fn cmd_encrypt(args: EncryptArgs) -> CliResult<()> {
    let output = args
        .output
        .clone()
        .unwrap_or_else(|| default_encrypt_output(&args.input));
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
    if output.exists() && !args.force {
        return Err(CliError::msg(format!(
            "çıktı dosyası zaten var: {} (üzerine yazmak için --force)",
            output.display()
        )));
    }

    let recipients = load_recipients(&args.recipients)?;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    let mut tmp = tempfile::Builder::new()
        .prefix(".sable-out-")
        .tempfile_in(parent)
        .map_err(|e| CliError::msg(format!("çıktı klasörüne geçici dosya yazılamadı: {e}")))?;

    {
        let input_file = File::open(&args.input)?;
        let mut reader = BufReader::new(input_file);
        let mut writer = BufWriter::new(tmp.as_file_mut());
        encrypt(&mut reader, &mut writer, &recipients)?;
        writer.flush()?;
    }
    tmp.as_file().sync_all()?;
    commit_temp(tmp, &output, args.force)?;

    eprintln!("{WARNING}");
    println!("Şifrelendi: {}", output.display());
    println!("Alıcı sayısı: {}", recipients.len());
    for (i, recipient) in recipients.iter().enumerate() {
        println!("  Alıcı {}: {}", i + 1, recipient.recipient_id_hex());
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
    ensure_distinct(
        &args.key,
        &output,
        "çıktı dosyası gizli anahtar dosyasının üzerine yazamaz",
    )?;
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

    let passphrase = obtain_passphrase(args.passphrase_file.as_deref(), false)?;
    let identity = read_identity_file(&args.key, &passphrase)
        .map_err(|e| CliError::msg(format!("kimlik açılamadı ({}): {e}", args.key.display())))?;

    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut tmp = tempfile::Builder::new()
        .prefix(".sable-out-")
        .tempfile_in(parent)
        .map_err(|e| CliError::msg(format!("çıktı klasörüne geçici dosya yazılamadı: {e}")))?;

    {
        let input_file = File::open(&args.input)?;
        let mut reader = BufReader::new(input_file);
        let mut writer = BufWriter::new(tmp.as_file_mut());
        sable::decrypt(&mut reader, &mut writer, &identity)?;
        writer.flush()?;
    }
    tmp.as_file().sync_all()?;
    commit_temp(tmp, &output, args.force)?;

    eprintln!("{WARNING}");
    println!("Çözüldü: {}", output.display());
    Ok(())
}

fn cmd_inspect(input: &Path) -> CliResult<()> {
    let file = File::open(input)
        .map_err(|e| CliError::msg(format!("konteyner açılamadı ({}): {e}", input.display())))?;
    let mut reader = BufReader::new(file);
    let info = inspect(&mut reader)?;
    println!("Sable konteyneri");
    println!("  Biçim sürümü   : {}", info.version);
    println!(
        "  Suite          : {} (X25519 + ML-KEM-768 / HKDF-SHA-256 / AES-256-GCM)",
        info.suite
    );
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
    println!("Not: başlık yalnızca AEAD anahtarıyla birlikte doğrulanır; inspect kimlik doğrulaması yapmaz.");
    Ok(())
}

fn cmd_identity(key: &Path) -> CliResult<()> {
    let public = read_public_key_file(key)
        .map_err(|e| CliError::msg(format!("açık anahtar okunamadı ({}): {e}", key.display())))?;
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

const _: () = {
    assert!(CHUNK_SIZE == 64 * 1024);
    assert!(SUITE_HYBRID_X25519_MLKEM768_AES256GCM == 1);
};
