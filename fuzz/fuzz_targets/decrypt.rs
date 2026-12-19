#![no_main]

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;

static IDENTITY: OnceLock<sable::Identity> = OnceLock::new();

fuzz_target!(|data: &[u8]| {
    let identity = IDENTITY.get_or_init(|| sable::Identity::generate().expect("generate identity"));
    let _ = sable::decrypt_with_info(&mut &data[..], &mut std::io::sink(), identity);
});
