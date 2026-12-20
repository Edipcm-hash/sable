//! In-memory encrypt/decrypt throughput probe for Sable containers.
//!
//! Run:
//!     cargo run --release --example transform_bench -- 4 32
//!
//! The numbers are a quick local smoke measurement, not a benchmark suite or a
//! security claim. Reported times include the public API and in-memory output
//! buffers; filesystem and CLI overhead are excluded.

use std::time::Instant;

use sable::{decrypt, encrypt, Identity};

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = values.len();
    if n % 2 == 1 {
        values[n / 2]
    } else {
        (values[n / 2 - 1] + values[n / 2]) / 2.0
    }
}

fn throughput_mib_s(bytes: usize, seconds: f64) -> f64 {
    (bytes as f64 / (1024.0 * 1024.0)) / seconds
}

fn main() {
    let sizes_mib: Vec<usize> = {
        let values: Vec<usize> = std::env::args()
            .skip(1)
            .filter_map(|arg| arg.parse::<usize>().ok())
            .collect();
        if values.is_empty() {
            vec![4, 32]
        } else {
            values
        }
    };
    let iterations = 4usize;
    let identity = Identity::generate().expect("generate identity");
    let recipient = identity.recipient_public();
    let recipients = std::slice::from_ref(&recipient);

    for size_mib in sizes_mib {
        let bytes = size_mib * 1024 * 1024;
        let data: Vec<u8> = (0..bytes).map(|i| (i % 251) as u8).collect();
        let mut encrypted = Vec::with_capacity(bytes + 4096);
        let mut decrypted = Vec::with_capacity(bytes);

        // Warm up buffers and the CPU path.
        encrypt(&mut &data[..], &mut encrypted, recipients).expect("encrypt warmup");
        decrypt(&mut &encrypted[..], &mut decrypted, &identity).expect("decrypt warmup");
        assert_eq!(decrypted.len(), data.len());

        let mut enc_secs = Vec::with_capacity(iterations);
        let mut dec_secs = Vec::with_capacity(iterations);
        for _ in 0..iterations {
            encrypted.clear();
            decrypted.clear();
            let start = Instant::now();
            encrypt(&mut &data[..], &mut encrypted, recipients).expect("encrypt");
            enc_secs.push(start.elapsed().as_secs_f64());

            let start = Instant::now();
            decrypt(&mut &encrypted[..], &mut decrypted, &identity).expect("decrypt");
            dec_secs.push(start.elapsed().as_secs_f64());
            std::hint::black_box(&decrypted);
        }
        let enc = median(enc_secs);
        let dec = median(dec_secs);
        println!(
            "{size_mib} MiB | encrypt {:7.1} MiB/s | decrypt {:7.1} MiB/s | ciphertext {} B",
            throughput_mib_s(bytes, enc),
            throughput_mib_s(bytes, dec),
            encrypted.len()
        );
    }
}
