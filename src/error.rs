//! Sable hata türleri.
//!
//! Hata mesajları saldırgana ayırt edici bilgi vermeyecek şekilde genel tutulur.
//! Özellikle kimlik doğrulama hatalarında "hangi alan bozuk" veya "hangi alıcı
//! eşleşti" bilgisi paylaşılmaz.

use std::fmt;

/// Sable için ortak sonuç türü.
pub type Result<T> = std::result::Result<T, Error>;

/// Tüm Sable hataları.
#[derive(Debug)]
pub enum Error {
    /// Girdi/çıktı hatası.
    Io(std::io::Error),
    /// Bozuk, kesilmiş veya beklenmeyen biçimdeki veri.
    Format(&'static str),
    /// Bu sürümün desteklemediği sürüm, suite, parametre veya özellik.
    Unsupported(&'static str),
    /// Geçersiz anahtar kodlaması.
    Key(&'static str),
    /// Kimlik doğrulama başarısız: yanlış anahtar/parola ya da bozulmuş veri.
    Authentication,
    /// Parola politikası veya parola okuma hatası.
    Passphrase(&'static str),
    /// İşletim sisteminin kriptografik rastgele sayı üreteci başarısız oldu.
    Random,
    /// Beklenmedik bir kriptografik işlem hatası (normalde oluşmamalıdır).
    Crypto(&'static str),
    /// Gönderen imzası (Ed25519 + ML-DSA-65) doğrulanamadı.
    Signature(&'static str),
    /// Donanım destekli işlem (TPM) bu ortamda kullanılamıyor veya başarısız.
    Hardware(&'static str),
    /// OpenPGP köprüsü hatası (imza doğrulama veya mesaj biçimi).
    OpenPgp(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "G/Ç hatası: {e}"),
            Error::Format(msg) => write!(f, "geçersiz veya bozuk Sable verisi: {msg}"),
            Error::Unsupported(msg) => write!(f, "desteklenmeyen Sable özelliği: {msg}"),
            Error::Key(msg) => write!(f, "geçersiz anahtar: {msg}"),
            Error::Authentication => write!(
                f,
                "kimlik doğrulama başarısız: yanlış anahtar, yanlış parola veya bozulmuş veri"
            ),
            Error::Passphrase(msg) => write!(f, "parola hatası: {msg}"),
            Error::Random => write!(f, "işletim sistemi rastgele sayı üreteci başarısız oldu"),
            Error::Crypto(msg) => write!(f, "kriptografik işlem başarısız: {msg}"),
            Error::Signature(msg) => write!(f, "gönderen imzası doğrulanamadı: {msg}"),
            Error::Hardware(msg) => write!(f, "donanım hatası: {msg}"),
            Error::OpenPgp(msg) => write!(f, "OpenPGP hatası: {msg}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Error::Io(value)
    }
}
