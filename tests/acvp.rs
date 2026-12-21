//! Official NIST ACVP known-answer checks for Sable's ML-KEM-768 and ML-DSA-65 dependencies.
//!
//! Vectors: <https://github.com/usnistgov/ACVP-Server> commit
//! `c719d09ba78c58c8a2083f0967c23fafb2e088bc`; see `tests/vectors/README.md`.
//! These tests validate the upstream primitives against ACVP internal-projection vectors;
//! Sable integration tests validate the surrounding format and protocol.

use ml_dsa::{
    EncodedSignature, EncodedVerifyingKey, ExpandedSigningKey, ExpandedSigningKeyBytes, KeyExport,
    Keypair, MlDsa65, Signature, SigningKey, VerifyingKey,
};
use ml_kem::kem::Decapsulate;
use ml_kem::{Ciphertext, DecapsulationKey, EncapsulationKey, FromSeed, MlKem768, Seed};
use serde_json::Value;

fn hex_bytes(value: &Value, field: &str) -> Vec<u8> {
    let text = value[field]
        .as_str()
        .unwrap_or_else(|| panic!("missing hex field {field}"));
    hex::decode(text).unwrap_or_else(|e| panic!("bad hex in {field}: {e}"))
}

fn b32(value: &Value, field: &str) -> ml_kem::B32 {
    let bytes = hex_bytes(value, field);
    bytes
        .as_slice()
        .try_into()
        .unwrap_or_else(|_| panic!("{field} is not 32 bytes"))
}

fn groups<'a>(root: &'a Value, section: &str) -> &'a [Value] {
    root["sections"][section]["testGroups"]
        .as_array()
        .unwrap_or_else(|| panic!("missing section {section}"))
        .as_slice()
}

fn tests(group: &Value) -> &[Value] {
    group["tests"].as_array().expect("tests array").as_slice()
}

#[test]
#[allow(deprecated)] // ACVP, FIPS 203 genişletilmiş dk kodlamasını taşır; ml-kem 0.3 bu biçimi legacy ilan etti.
fn ml_kem_768_keygen_matches_nist_acvp() {
    let root: Value = serde_json::from_str(include_str!("vectors/ml_kem_768_acvp.json")).unwrap();
    let mut checked = 0usize;

    for group in groups(&root, "keyGen") {
        assert_eq!(group["parameterSet"], "ML-KEM-768");
        for test in tests(group) {
            let d = b32(test, "d");
            let z = b32(test, "z");
            let mut seed_bytes = [0u8; 64];
            seed_bytes[..32].copy_from_slice(d.as_slice());
            seed_bytes[32..].copy_from_slice(z.as_slice());
            let seed: Seed = seed_bytes.as_slice().try_into().unwrap();
            let (dk, ek) = MlKem768::from_seed(&seed);

            assert_eq!(
                ml_kem::ExpandedKeyEncoding::to_expanded_bytes(&dk).as_slice(),
                hex_bytes(test, "dk").as_slice(),
                "ACVP tcId {} dk mismatch",
                test["tcId"]
            );
            assert_eq!(
                ek.to_bytes().as_slice(),
                hex_bytes(test, "ek").as_slice(),
                "ACVP tcId {} ek mismatch",
                test["tcId"]
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 25);
}

#[test]
#[allow(deprecated)] // ACVP decapsulation vektörleri FIPS 203 genişletilmiş dk taşır.
fn ml_kem_768_encapsulation_and_decapsulation_match_nist_acvp() {
    let root: Value = serde_json::from_str(include_str!("vectors/ml_kem_768_acvp.json")).unwrap();
    let mut encapsulated = 0usize;
    let mut decapsulated = 0usize;

    for group in groups(&root, "encapDecap") {
        assert_eq!(group["parameterSet"], "ML-KEM-768");
        match group["function"].as_str().expect("function") {
            "encapsulation" => {
                for test in tests(group) {
                    let ek_bytes = hex_bytes(test, "ek");
                    let key: ml_kem::Key<EncapsulationKey<MlKem768>> =
                        ek_bytes.as_slice().try_into().unwrap();
                    let ek = EncapsulationKey::<MlKem768>::new(&key).unwrap();
                    let m = b32(test, "m");
                    let (ct, shared) = ek.encapsulate_deterministic(&m);

                    assert_eq!(
                        ct.as_slice(),
                        hex_bytes(test, "c").as_slice(),
                        "ACVP tcId {} ciphertext mismatch",
                        test["tcId"]
                    );
                    assert_eq!(
                        shared.as_slice(),
                        hex_bytes(test, "k").as_slice(),
                        "ACVP tcId {} shared secret mismatch",
                        test["tcId"]
                    );
                    encapsulated += 1;
                }
            }
            "decapsulation" => {
                for test in tests(group) {
                    let dk_bytes = hex_bytes(test, "dk");
                    let expanded: ml_kem::ExpandedDecapsulationKey<MlKem768> =
                        dk_bytes.as_slice().try_into().unwrap();
                    let dk: DecapsulationKey<MlKem768> =
                        ml_kem::ExpandedKeyEncoding::from_expanded_bytes(&expanded).unwrap();
                    let c_bytes = hex_bytes(test, "c");
                    let c: Ciphertext<MlKem768> = c_bytes.as_slice().try_into().unwrap();
                    let shared = dk.decapsulate(&c);

                    // Invalid ciphertexts must follow implicit rejection and still match
                    // the ACVP expected key.
                    assert_eq!(
                        shared.as_slice(),
                        hex_bytes(test, "k").as_slice(),
                        "ACVP tcId {} decapsulation mismatch (testPassed={})",
                        test["tcId"],
                        test["testPassed"]
                    );
                    decapsulated += 1;
                }
            }
            other => panic!("unexpected ML-KEM function {other}"),
        }
    }
    assert_eq!(encapsulated, 25);
    assert_eq!(decapsulated, 10);
}

#[test]
fn ml_dsa_65_keygen_matches_nist_acvp() {
    let root: Value = serde_json::from_str(include_str!("vectors/ml_dsa_65_acvp.json")).unwrap();
    let mut checked = 0usize;

    for group in groups(&root, "keyGen") {
        assert_eq!(group["parameterSet"], "ML-DSA-65");
        for test in tests(group) {
            let seed_bytes = hex_bytes(test, "seed");
            let seed: ml_dsa::Seed = seed_bytes.as_slice().try_into().unwrap();
            let signing_key = SigningKey::<MlDsa65>::from_seed(&seed);
            let verifying_key = signing_key.verifying_key();

            assert_eq!(
                verifying_key.encode().as_slice(),
                hex_bytes(test, "pk").as_slice(),
                "ACVP tcId {} pk mismatch",
                test["tcId"]
            );
            assert_eq!(
                signing_key.to_bytes().as_slice(),
                seed_bytes.as_slice(),
                "ACVP tcId {} seed roundtrip mismatch",
                test["tcId"]
            );
            #[allow(deprecated)] // Encoding the expanded key is the test-only FIPS sk check.
            let expanded = signing_key.expanded_key().to_expanded();
            assert_eq!(
                expanded.as_slice(),
                hex_bytes(test, "sk").as_slice(),
                "ACVP tcId {} sk mismatch",
                test["tcId"]
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 25);
}

#[allow(deprecated)] // ACVP sigGen vectors carry expanded sk; decoding is test-only.
fn expanded_signing_key(sk_bytes: &[u8]) -> ExpandedSigningKey<MlDsa65> {
    let encoded: ExpandedSigningKeyBytes<MlDsa65> = sk_bytes.try_into().unwrap();
    ExpandedSigningKey::<MlDsa65>::from_expanded(&encoded)
}

#[test]
fn ml_dsa_65_siggen_matches_nist_acvp() {
    let root: Value = serde_json::from_str(include_str!("vectors/ml_dsa_65_acvp.json")).unwrap();
    let mut checked = 0usize;

    for group in groups(&root, "sigGen") {
        assert_eq!(group["parameterSet"], "ML-DSA-65");
        assert_eq!(group["signatureInterface"], "external");
        assert_eq!(group["preHash"], "pure");
        assert_eq!(group["deterministic"], true);
        for test in tests(group) {
            let sk_bytes = hex_bytes(test, "sk");
            let signing_key = expanded_signing_key(&sk_bytes);
            let pk_expected = hex_bytes(test, "pk");
            assert_eq!(
                signing_key.verifying_key().encode().as_slice(),
                pk_expected.as_slice(),
                "ACVP tcId {} pk mismatch",
                test["tcId"]
            );

            let message = hex_bytes(test, "message");
            let context = hex_bytes(test, "context");
            let signature = signing_key
                .sign_deterministic(&message, &context)
                .expect("ML-DSA deterministic signing");
            assert_eq!(
                signature.encode().as_slice(),
                hex_bytes(test, "signature").as_slice(),
                "ACVP tcId {} signature mismatch",
                test["tcId"]
            );
            assert!(signing_key
                .verifying_key()
                .verify_with_context(&message, &context, &signature));
            checked += 1;
        }
    }
    assert_eq!(checked, 15);
}

#[test]
fn ml_dsa_65_sigver_matches_nist_acvp() {
    let root: Value = serde_json::from_str(include_str!("vectors/ml_dsa_65_acvp.json")).unwrap();
    let mut checked = 0usize;
    let mut valid = 0usize;

    for group in groups(&root, "sigVer") {
        assert_eq!(group["parameterSet"], "ML-DSA-65");
        assert_eq!(group["signatureInterface"], "external");
        assert_eq!(group["preHash"], "pure");
        for test in tests(group) {
            let pk_bytes = hex_bytes(test, "pk");
            let pk_encoded: EncodedVerifyingKey<MlDsa65> = pk_bytes.as_slice().try_into().unwrap();
            let verifying_key = VerifyingKey::<MlDsa65>::decode(&pk_encoded);

            let sig_bytes = hex_bytes(test, "signature");
            let sig_encoded: EncodedSignature<MlDsa65> = sig_bytes.as_slice().try_into().unwrap();
            let message = hex_bytes(test, "message");
            let context = hex_bytes(test, "context");
            let actually_valid = Signature::<MlDsa65>::decode(&sig_encoded)
                .map(|sig| verifying_key.verify_with_context(&message, &context, &sig))
                .unwrap_or(false);
            let expected = test["testPassed"].as_bool().expect("testPassed");

            assert_eq!(
                actually_valid, expected,
                "ACVP tcId {} verification result mismatch ({})",
                test["tcId"], test["reason"]
            );
            checked += 1;
            valid += usize::from(expected);
        }
    }
    assert_eq!(checked, 15);
    assert_eq!(valid, 3);
}
