//! internal: Windows ACL sertleştirme yardımcıları (B-001, B-005).
//!
//! Bu modül yalnızca Windows'ta derlenir ve ACL işlemleri için `windows-acl`
//! kütüphanesinin güvenli (safe) public API'sini kullanır: DACL okuma ve
//! değiştirme [`windows_acl::acl::ACL`], SID çevrimleri ise
//! [`windows_acl::helper`] üzerinden yapılır. Unsafe kod yalnızca o
//! kütüphanenin içindedir; bu modül `#![forbid(unsafe_code)]` altında derlenir.
//!
//! İşlevler best-effort'tur: DACL okunamazsa [`is_private_file`] güvenli
//! tarafta kalıp `false` (reddet) döner; [`restrict_to_owner`] hatayı
//! çağırana `Err` olarak iletir, çağıran uyarı basıp yutar (mlock gibi).

#![cfg(windows)]

use std::io;
use std::path::Path;

use windows_acl::acl::{AceType, ACL};
use windows_acl::helper::{current_user, name_to_sid, sid_to_string, string_to_sid};

/// Everyone (herkes) SID'i.
const SID_EVERYONE: &str = "S-1-1-0";
/// Authenticated Users (kimliği doğrulanmış kullanıcılar) SID'i.
const SID_AUTHENTICATED_USERS: &str = "S-1-5-11";
/// Users (yerel kullanıcılar grubu) SID'i.
const SID_USERS: &str = "S-1-5-32-545";
/// Guests (misafirler) SID'i.
const SID_GUESTS: &str = "S-1-5-32-546";
/// SYSTEM hesabı SID'i (ACL sıkılaştırmasında erişimi korunur).
const SID_SYSTEM: &str = "S-1-5-18";

/// Geniş kitlelere erişim veren iyi bilinen SID'ler. Bunlardan birine
/// okuma/yürütme izni veren Allow ACE içeren dosya "özel" sayılmaz.
const BROAD_SIDS: [&str; 4] = [SID_EVERYONE, SID_AUTHENTICATED_USERS, SID_USERS, SID_GUESTS];

// WinNT dosya erişim maskesi bitleri (bağımlılık eklememek için sabit).
const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_EXECUTE: u32 = 0x2000_0000;
const GENERIC_ALL: u32 = 0x1000_0000;
const FILE_READ_DATA: u32 = 0x0000_0001;
const FILE_EXECUTE: u32 = 0x0000_0020;
const FILE_READ_EA: u32 = 0x0000_0008;
const FILE_READ_ATTRIBUTES: u32 = 0x0000_0080;

/// "Okuma veya yürütme erişimi verir" sayılan izin bitleri.
const READ_OR_EXEC_MASK: u32 = GENERIC_READ
    | GENERIC_EXECUTE
    | GENERIC_ALL
    | FILE_READ_DATA
    | FILE_EXECUTE
    | FILE_READ_EA
    | FILE_READ_ATTRIBUTES;

fn acl_error(code: u32) -> io::Error {
    io::Error::other(format!("Windows ACL işlemi başarısız (hata kodu: {code})"))
}

fn path_str(path: &Path) -> io::Result<&str> {
    path.to_str().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "dosya yolu geçerli UTF-8 değil",
        )
    })
}

/// Geçerli kullanıcının SID'sini dize biçiminde çözer.
fn current_user_sid_string() -> io::Result<String> {
    let name = current_user().ok_or_else(|| io::Error::other("geçerli kullanıcı adı alınamadı"))?;
    let sid = name_to_sid(&name, None).map_err(acl_error)?;
    // PSID, winapi'nin kendi `c_void` türüdür; doğrudan bağımlılığımız
    // olmadığı için türü adlandırmayız, cast'i `as _` ile çıkarırız.
    sid_to_string(sid.as_ptr() as _).map_err(acl_error)
}

/// Dosyanın DACL'sine bakarak özel (private) olup olmadığını söyler.
///
/// İyi bilinen geniş SID'lerden birine (Everyone, Authenticated Users,
/// Users, Guests) okuma veya yürütme erişimi veren bir Allow ACE varsa
/// `false` döner. DACL okunamazsa güvenli tarafta kalır: `false` (reddet).
pub fn is_private_file(path: &Path) -> bool {
    let Ok(path) = path_str(path) else {
        return false;
    };
    match ACL::from_file_path(path, false).and_then(|acl| acl.all()) {
        Ok(entries) => !entries.iter().any(|entry| {
            entry.entry_type == AceType::AccessAllow
                && (entry.mask & READ_OR_EXEC_MASK) != 0
                && BROAD_SIDS.contains(&entry.string_sid.as_str())
        }),
        // DACL okunamadı: dosya özel kabul edilemez, reddet.
        Err(_) => false,
    }
}

/// Dosyanın DACL'sini yalnızca geçerli kullanıcı (owner) ve SYSTEM için
/// Tam Denetim (GENERIC_ALL) Allow ACE'leriyle değiştirir; kalıtım
/// kapatılır (PROTECTED).
///
/// Best-effort bir sertleştirmedir: hata durumunda `Err` döner; çağıran
/// taraf uyarı basıp yutmalıdır (mlock gibi).
pub fn restrict_to_owner(path: &Path) -> io::Result<()> {
    let path = path_str(path)?;
    let mut acl = ACL::from_file_path(path, false).map_err(acl_error)?;
    let entries = acl.all().map_err(acl_error)?;
    let user_sid = current_user_sid_string()?;

    // Sahip veya SYSTEM dışındaki tüm SID'lerin tüm ACE'lerini kaldır
    // (kalıtımla gelenler dahil). `windows-acl` her DACL uygulamasını
    // PROTECTED bayrağıyla yazar, yani kalıtım da kapanır.
    let mut targets: Vec<&str> = entries
        .iter()
        .map(|entry| entry.string_sid.as_str())
        .filter(|sid| !sid.is_empty() && *sid != user_sid.as_str() && *sid != SID_SYSTEM)
        .collect();
    targets.sort_unstable();
    targets.dedup();
    for target in targets {
        let sid = string_to_sid(target).map_err(acl_error)?;
        acl.remove(sid.as_ptr() as _, None, None)
            .map_err(acl_error)?;
    }

    // Sahip ve SYSTEM için açık Tam Denetim Allow ACE'leri ekle (varsa aynı
    // türdeki mevcut girişin yerini alır; yoksa DACL'ye eklenir).
    let owner_sid = string_to_sid(&user_sid).map_err(acl_error)?;
    let system_sid = string_to_sid(SID_SYSTEM).map_err(acl_error)?;
    acl.allow(owner_sid.as_ptr() as _, false, GENERIC_ALL)
        .map_err(acl_error)?;
    acl.allow(system_sid.as_ptr() as _, false, GENERIC_ALL)
        .map_err(acl_error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restrict_then_private() {
        let dir = tempfile::tempdir().expect("geçici klasör oluşturulamadı");
        let path = dir.path().join("sable-acl-test.bin");
        std::fs::write(&path, b"sable winacl testi").expect("dosya yazılamadı");
        restrict_to_owner(&path).expect("ACL sıkılaştırılamadı");
        assert!(
            is_private_file(&path),
            "sıkılaştırılmış dosya özel (private) olmalı"
        );
    }
}
