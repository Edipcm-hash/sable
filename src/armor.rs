//! ASCII armor for Sable containers.
//!
//! Armor is a text envelope around an ordinary binary Sable container. It is
//! meant for pasting into mail, chat or tickets; it does not change the
//! container bytes or their cryptographic verification. Decoders accept only
//! the exact begin/end markers, base64 lines and optional blank lines.
//!
//! ```text
//! -----BEGIN SABLE MESSAGE-----
//! <base64, 64 columns per line>
//! -----END SABLE MESSAGE-----
//! ```

use std::io::{self, BufRead, Read, Write};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;

/// Opening marker of an armored Sable message.
pub const ARMOR_BEGIN: &str = "-----BEGIN SABLE MESSAGE-----";
/// Closing marker of an armored Sable message.
pub const ARMOR_END: &str = "-----END SABLE MESSAGE-----";

/// Number of binary input bytes encoded per output line (48 bytes → 64 chars).
const RAW_BYTES_PER_LINE: usize = 48;

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// Returns true when the next buffered bytes start with the armor marker.
///
/// The reader is only peeked, so it can be passed to [`decode`] afterwards.
/// A UTF-8 BOM and leading ASCII whitespace/blank lines are tolerated.
pub fn is_armored<R: BufRead>(reader: &mut R) -> io::Result<bool> {
    let mut rest = reader.fill_buf()?;
    if rest.starts_with(&[0xEF, 0xBB, 0xBF]) {
        rest = &rest[3..];
    }
    let Ok(text) = std::str::from_utf8(rest) else {
        return Ok(false);
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        return Ok(line == ARMOR_BEGIN);
    }
    Ok(false)
}

/// Encodes a binary Sable container into a PEM-like armored block.
pub fn encode<R: Read, W: Write>(input: R, mut output: W) -> io::Result<()> {
    writeln!(output, "{ARMOR_BEGIN}")?;
    let mut reader = input;
    let mut raw = [0u8; RAW_BYTES_PER_LINE];
    loop {
        let mut filled = 0;
        while filled < raw.len() {
            let n = reader.read(&mut raw[filled..])?;
            if n == 0 {
                break;
            }
            filled += n;
        }
        if filled == 0 {
            break;
        }
        let encoded = STANDARD.encode(&raw[..filled]);
        output.write_all(encoded.as_bytes())?;
        output.write_all(b"\n")?;
        if filled < raw.len() {
            break;
        }
    }
    writeln!(output, "{ARMOR_END}")?;
    output.flush()
}

/// Decodes an armored Sable block into the original binary container bytes.
///
/// Blank lines before/after the block and between base64 lines are ignored.
/// Anything other than the markers, blank lines and valid base64 is rejected.
pub fn decode<R: BufRead, W: Write>(mut input: R, mut output: W) -> io::Result<()> {
    let mut line = String::new();
    let mut started = false;
    let mut ended = false;

    loop {
        line.clear();
        let n = input.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed == ARMOR_BEGIN {
            if started {
                return Err(invalid("iç içe veya yinelenen ASCII armor başlığı"));
            }
            started = true;
            continue;
        }
        if trimmed == ARMOR_END {
            if !started {
                return Err(invalid("ASCII armor bitişi başlıktan önce geldi"));
            }
            if ended {
                return Err(invalid("yinelenen ASCII armor bitişi"));
            }
            ended = true;
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        if !started {
            return Err(invalid(
                "ASCII armor başlığı '-----BEGIN SABLE MESSAGE-----' bulunamadı",
            ));
        }
        if ended {
            return Err(invalid("ASCII armor bitişinden sonra beklenmeyen veri var"));
        }
        let decoded = STANDARD
            .decode(trimmed.as_bytes())
            .map_err(|_| invalid("ASCII armor gövdesi geçerli base64 değil"))?;
        output.write_all(&decoded)?;
    }

    if !started {
        return Err(invalid("ASCII armor başlığı bulunamadı"));
    }
    if !ended {
        return Err(invalid(
            "ASCII armor bitişi '-----END SABLE MESSAGE-----' eksik",
        ));
    }
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn roundtrips_and_peeks() {
        let data: Vec<u8> = (0u8..=255).cycle().take(4097).collect();
        let mut armored = Vec::new();
        encode(Cursor::new(&data), &mut armored).unwrap();
        let text = String::from_utf8(armored.clone()).unwrap();
        assert!(text.starts_with(ARMOR_BEGIN));
        assert!(text.trim_end().ends_with(ARMOR_END));
        assert!(text
            .lines()
            .all(|l| l.len() <= 64 || l.starts_with("-----")));

        let mut reader = Cursor::new(&armored);
        assert!(is_armored(&mut reader).unwrap());
        let mut decoded = Vec::new();
        decode(reader, &mut decoded).unwrap();
        assert_eq!(decoded, data);
    }

    #[test]
    fn rejects_wrong_or_truncated_armor() {
        let mut out = Vec::new();
        assert!(decode(Cursor::new(b"not armor\n".as_slice()), &mut out).is_err());
        let truncated = format!("{ARMOR_BEGIN}\nAAAA\n");
        assert!(decode(Cursor::new(truncated.as_bytes()), &mut Vec::new()).is_err());
        let bad = format!("{ARMOR_BEGIN}\n!!!!\n{ARMOR_END}\n");
        assert!(decode(Cursor::new(bad.as_bytes()), &mut Vec::new()).is_err());
        let trailing = format!("{ARMOR_BEGIN}\nAAAA\n{ARMOR_END}\njunk\n");
        assert!(decode(Cursor::new(trailing.as_bytes()), &mut Vec::new()).is_err());
    }
}
