//! Mechcoin reference node binary (mechcoind)
//!
//! Copyright (c) 2026 webxos
//! Licensed under the MIT License.

use mechcoin::{constants, VERSION};

fn main() {
    println!("Mechcoin (MECH) reference node v{}", VERSION);
    println!("Copyright (c) 2026 webxos — MIT License");
    println!();
    println!("Protocol constants:");
    println!("  Block interval : {} s", constants::BLOCK_INTERVAL_SECS);
    println!("  Supply cap     : {} base units", constants::SUPPLY_CAP);
    println!("  Max block weight: {} bytes", constants::MAX_BLOCK_WEIGHT);
    println!("  Address HRP    : {}", constants::ADDRESS_HRP);
    println!("  Signature scheme: {}", constants::SIG_SCHEME);
    println!();
    println!("This is a reference implementation skeleton.");
    println!("See WHITEPAPER.md for the full protocol specification.");
    println!("Use --help for available commands (not yet implemented).");
}
