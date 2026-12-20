#![no_main]

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;

/// Fixed generated identity and valid signed v2 container. Fuzz input is applied as
/// an XOR mutation over the valid bytes so libFuzzer gets past the header/KEM/AEAD
/// checks that random bytes rarely reach.
static FIXTURE: OnceLock<(sable::Identity, Vec<u8>)> = OnceLock::new();

fn fixture() -> &'static (sable::Identity, Vec<u8>) {
    FIXTURE.get_or_init(|| {
        let identity = sable::Identity::generate().expect("generate identity");
        let signer = identity.signing_identity().expect("signing identity");
        let mut container = Vec::new();
        sable::encrypt_signed(
            &mut &b"valid_mutations fuzz fixture payload"[..],
            &mut container,
            &[identity.recipient_public()],
            signer,
        )
        .expect("encrypt fixture");
        (identity, container)
    })
}

fuzz_target!(|data: &[u8]| {
    if data.is_empty() {
        return;
    }
    let (identity, base) = fixture();
    let mut mutated = base.clone();
    for (dst, src) in mutated.iter_mut().zip(data.iter()) {
        *dst ^= *src;
    }
    let _ = sable::inspect(&mut &mutated[..]);
    let _ = sable::container::verify_signature(&mut &mutated[..]);
    let _ = sable::decrypt_with_info(&mut &mutated[..], &mut std::io::sink(), identity);
});
