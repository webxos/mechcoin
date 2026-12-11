//! Browser / WASM light client stubs
//!
//! Copyright (c) 2026 webxos — MIT License.
//!
//! Compile with:
//!   wasm-pack build --target web --out-dir pkg
//!
//! This module is intentionally minimal. Full wallet & light-client logic
//! lives in a dedicated wasm crate or feature-gated build.

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

/// Placeholder for future WASM exports
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn mechcoin_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Non-WASM stub so the module compiles on native targets
#[cfg(not(target_arch = "wasm32"))]
pub fn mechcoin_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
