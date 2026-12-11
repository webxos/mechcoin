//! Fuzzing and property-based test targets
//!
//! Copyright (c) 2026 webxos — MIT License.
//!
//! These are placeholders for cargo-fuzz / proptest integration.
//! Real fuzz targets should cover:
//! - Address parsing / Bech32m decoding
//! - Transaction deserialization
//! - Block header parsing
//! - Matrix challenge edge cases

#[cfg(test)]
mod address_fuzz {
    use mechcoin::crypto::{MechKeypair, MechAddress};

    #[test]
    fn address_from_zero_seed() {
        let seed = [0u8; 64];
        let kp = MechKeypair::generate_from_seed(&seed).expect("keygen");
        let addr = MechAddress::from_public_key(&kp.public).expect("address");
        let s = addr.to_string().expect("encode");
        assert!(s.starts_with("mech1"));
    }
}
