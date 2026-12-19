#![no_main]

use libfuzzer_sys::fuzz_target;
use sable::{RecipientPublic, SignerPublic};

fuzz_target!(|data: &[u8]| {
    let _ = RecipientPublic::from_bytes(data);
    let _ = SignerPublic::from_bytes(data);
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = RecipientPublic::decode_text(text);
        let _ = SignerPublic::decode_text(text);
    }
});
