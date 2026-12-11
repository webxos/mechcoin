# ⚙️ Mechcoin (MECH)

**A Post-Quantum, Hybrid-Cryptographic, ML-Hardened Decentralized Currency Reference Implementation.**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Build: Reproducible](https://img.shields.io/badge/Build-Reproducible-green.svg)](#reproducible-builds)
[![Cryptography: Hybrid PQC](https://img.shields.io/badge/Cryptography-Hybrid%20PQC-purple.svg)](#cryptographic-architecture)
[![Consensus: Deterministic PoUW](https://img.shields.io/badge/Consensus-Deterministic%20PoUW-orange.svg)](#deterministic-ml-layer)

Mechcoin is a security-first, GitHub-native cryptocurrency specification and reference client. Designed to surpass Bitcoin's classical security guarantees while remaining resilient against quantum adversaries, Mechcoin combines **4096-bit RSA-PSS** with **NIST-standardized Post-Quantum signatures (ML-DSA)**, **BLAKE3 hashing**, and a **deterministic `INT8` Machine Learning perimeter**.

**Copyright © 2026 webxos** — Released under the MIT License.

---

## 🛡️ Core Architecture

| Layer | Bitcoin Baseline | Mechcoin Specification |
| :--- | :--- | :--- |
| **Digital Signatures** | 256-bit ECDSA / Schnorr | **Dual-Signature Hybrid:** RSA-4096-PSS + ML-DSA-65 |
| **Hash Function** | Double SHA-256 | **BLAKE3-256 / SHA3-512** |
| **Address Format** | Base58 / Bech32 (Hash160) | **Bech32m-MECH** (BLAKE3 double-hash commitment) |
| **Mempool Security** | Static fee & size rules | **Deterministic `INT8` Anomaly & Sybil Filter** |
| **Consensus** | Hashcash Proof-of-Work | **Hybrid BLAKE3 + Quantized Matrix PoUW** |
| **Runtime** | C++ Native Node | **Memory-Safe Rust Core + Browser WASM Client** |

---

## 📁 Repository Structure

```text
mechcoin/
├── README.md                 # Project overview and quickstart
├── WHITEPAPER.md              # Formal protocol and cryptographic specification
├── LICENSE                   # MIT License (webxos)
├── genesis.json              # Cryptographically signed genesis block parameters
├── Cargo.toml                # Rust workspace configuration
├── Dockerfile                # Reproducible build environment
├── src/
│   ├── lib.rs                # Library root
│   ├── crypto/               # Hybrid RSA-4096-PSS + ML-DSA-65 implementation
│   ├── consensus/            # Block validation and difficulty adjustment
│   ├── ml_shield/            # Deterministic INT8 mempool anomaly model
│   └── wasm/                 # Zero-dependency browser wallet & light verifier
└── tests/
    └── fuzz/                 # Property-based and fuzzing suites for parsers
```

---

## 🚀 Quickstart (Local Reference Node)

### Prerequisites
* Rust `1.82+` (`rustup target add wasm32-unknown-unknown`)
* `wasm-pack` (optional, for browser node compilation)

### Build & Run Tests
```bash
git clone https://github.com/webxos/mechcoin.git
cd mechcoin
cargo test --release
```

### Compile Browser-Native WASM Client
```bash
wasm-pack build --target web src/wasm
```

---

## 🔒 Reproducible Builds

To verify that compiled binaries match the exact source code in this repository without trusting third-party releases:

```bash
docker build --no-cache -t mechcoin-builder .
docker run --rm -v $(pwd)/dist:/out mechcoin-builder
sha256sum dist/mechcoind
```

---

## 📄 Documentation

* Read the full technical specification in **[WHITEPAPER.md](WHITEPAPER.md)**.
* Review security disclosures and fuzzing targets in `/tests/fuzz`.

## 📜 License

Released under the **MIT License**.  
Copyright (c) 2026 **webxos**.

Open-source, verifiable, and permissionless.  
Use code with caution.
