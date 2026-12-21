#![no_main]

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;

/// Fixed generated identity and valid signed v2 container. The fuzz input selects a
/// *structural* mutation (truncate / insert / delete / duplicate / reorder / XOR)
/// plus its position, length and byte value, so the length-changing corruption
/// classes that the XOR-only `valid_mutations` target cannot produce are covered.
static FIXTURE: OnceLock<(sable::Identity, Vec<u8>)> = OnceLock::new();

fn fixture() -> &'static (sable::Identity, Vec<u8>) {
    FIXTURE.get_or_init(|| {
        let identity = sable::Identity::generate().expect("generate identity");
        let signer = identity.signing_identity().expect("signing identity");
        let mut container = Vec::new();
        sable::encrypt_signed(
            &mut &b"valid_structural fuzz fixture payload"[..],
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

    // Byte 0 selects the operation; the remaining bytes derive a two-byte
    // position and a two-byte length plus a byte value. Every endpoint is
    // clamped with `min` / `saturating_add`, so this can never panic.
    let op = data[0] % 6;
    let rest = &data[1..];
    let pos = (rest.first().copied().unwrap_or(0) as usize)
        | ((rest.get(1).copied().unwrap_or(0) as usize) << 8);
    let len = (rest.get(2).copied().unwrap_or(0) as usize)
        | ((rest.get(3).copied().unwrap_or(0) as usize) << 8);
    let byte = rest.get(4).copied().unwrap_or(0);

    let mut mutated = base.clone();
    let n = mutated.len();
    match op {
        // 0: truncate the container to `pos` bytes.
        0 => mutated.truncate(pos.min(n)),
        // 1: insert one byte at `pos` (appends when pos >= len).
        1 => mutated.insert(pos.min(n), byte),
        // 2: delete the range [pos, pos+len).
        2 => {
            let start = pos.min(n);
            let end = start.saturating_add(len).min(n);
            mutated.drain(start..end);
        }
        // 3: duplicate the range [pos, pos+len) right after itself.
        3 => {
            let start = pos.min(n);
            let end = start.saturating_add(len).min(n);
            let copy: Vec<u8> = mutated[start..end].to_vec();
            mutated.splice(end..end, copy);
        }
        // 4: reorder by swapping the two adjacent regions [a, b) and [b, c).
        4 => {
            let a = pos.min(n);
            let b = a.saturating_add(len).min(n);
            let c = b.saturating_add(len.max(1)).min(n);
            if a < b && b < c {
                let first = mutated[a..b].to_vec();
                let second = mutated[b..c].to_vec();
                mutated.splice(a..c, second.into_iter().chain(first));
            }
        }
        // 5: XOR every byte of the range [pos, pos+len) with `byte`.
        5 => {
            let start = pos.min(n);
            let end = start.saturating_add(len).min(n);
            for b in &mut mutated[start..end] {
                *b ^= byte;
            }
        }
        _ => {}
    }

    // Same post-mutation checks as valid_mutations; all results are swallowed.
    let _ = sable::inspect(&mut &mutated[..]);
    let _ = sable::container::verify_signature(&mut &mutated[..]);
    let _ = sable::decrypt_with_info(&mut &mutated[..], &mut std::io::sink(), identity);
});
