//! Mechcoin — Post-Quantum Hybrid Cryptographic Reference Implementation
//!
//! Copyright (c) 2026 webxos
//! Licensed under the MIT License.

#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod crypto;
pub mod consensus;
pub mod ml_shield;
pub mod wasm;

pub use crypto::{MechKeypair, MechAddress, HybridSignature};
pub use consensus::{BlockHeader, validate_block};
pub use ml_shield::{AnomalyScore, MempoolShield};

/// Protocol constants
pub mod constants {
    /// Target block interval in seconds (5 minutes)
    pub const BLOCK_INTERVAL_SECS: u64 = 300;
    /// Asymptotic supply cap in base units (21_000_000 MECH * 1e8)
    pub const SUPPLY_CAP: u64 = 2_100_000_000_000_000;
    /// Maximum block weight (4 MB)
    pub const MAX_BLOCK_WEIGHT: u64 = 4_000_000;
    /// Human-readable part for Bech32m addresses
    pub const ADDRESS_HRP: &str = "mech";
    /// Signature scheme identifier
    pub const SIG_SCHEME: &str = "MECH-HYBRID-V1";
}

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
