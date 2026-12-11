# ⚙️ Mechcoin (UNDER DEVELOPMENT)

**A Post-Quantum, Hybrid-Cryptographic, ML-Hardened Decentralized Currency Reference Implementation.**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Build: Reproducible](https://img.shields.io/badge/Build-Reproducible-green.svg)](#reproducible-builds)
[![Cryptography: Hybrid PQC](https://img.shields.io/badge/Cryptography-Hybrid%20PQC-purple.svg)](#cryptographic-architecture)
[![Consensus: Deterministic PoUW](https://img.shields.io/badge/Consensus-Deterministic%20PoUW-orange.svg)](#deterministic-ml-layer)

Mechcoin is a security-first, GitHub-native cryptocurrency specification and reference client. Designed to surpass Bitcoin's classical security guarantees while remaining resilient against quantum adversaries, Mechcoin combines **4096-bit RSA-PSS** with **NIST-standardized Post-Quantum signatures (ML-DSA)**, **BLAKE3 hashing**, and a **deterministic `INT8` Machine Learning perimeter**.

**Copyright © 2026 webxos** — Released under the MIT License.

| Use case | Fit today | Notes |
| --- | --- | --- |
| Learn hybrid PQC + PoUW design | Excellent | Whitepaper + readable Rust |
| Teach / document protocol ideas | Excellent | Self-contained repo |
| Prototype dual-sig / INT8 logic | Good | Stubs need real crypto crates |
| Browser / WASM light verifier | Early | Structure present, logic thin |
| Live money / production network | Not suitable | Research reference only |

---
## Setup

1. Download the full repo to a folder on your system.

2. Bash
   
```bash
cd /folder/ (The folder you have the files in)
cargo test --release
```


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

## 📄 Documentation

* Read the full technical specification in **[WHITEPAPER.md](WHITEPAPER.md)**.
* Review security disclosures and fuzzing targets in `/tests/fuzz`.

## GUIDE


Bash Script: Launch Local Mechcoin Devnet & Miner

Save and run this script inside your ~/folder/ directory that you downloaded the app into. It inspects the compiled node binary, verifies genesis.json, sets up a local data directory, and boots your node (or runs a local mining/test loop if mechcoind is currently a minimal stub).

```#!/usr/bin/env bash
set -euo pipefail

REPO_DIR="$HOME/folder"
DATA_DIR="$HOME/.mechcoin-devnet"
BIN="$REPO_DIR/target/release/mechcoind"

echo "=== 1. Checking Mechcoin Environment ==="
if [ ! -f "$BIN" ]; then
    echo "Binary not found. Building release binary..."
    cd "$REPO_DIR" && cargo build --release
fi

mkdir -p "$DATA_DIR"
cp -n "$REPO_DIR/genesis.json" "$DATA_DIR/genesis.json" 2>/dev/null || true

echo "=== 2. Inspecting Genesis Parameters ==="
cat "$DATA_DIR/genesis.json"
echo ""

echo "=== 3. Checking Node CLI Capabilities ==="
"$BIN" --help 2>/dev/null || echo "No --help flags defined yet; inspecting default execution..."

echo "=== 4. Booting Local Mechcoin Node ==="
cd "$REPO_DIR"
"$BIN"
```


Bash Script: Upgrade mechcoind to an Interactive Local Node

Run this inside ~/folder/. It first prints the exact function signatures inside src/ so we know the library API, or you can paste them here if you want a custom patch—or run the inspection block first:

```
#!/usr/bin/env bash
set -euo pipefail

cd "$HOME/folder

echo "=== Inspecting Library Public APIs ==="
for f in src/lib.rs src/crypto/mod.rs src/consensus/mod.rs src/ml_shield/mod.rs src/main.rs; do
    if [ -f "$f" ]; then
        echo "--- $f ---"
        cat "$f"
    fi
done
```

To wire wallet, mine, and mempool-check directly into src/main.rs without hitting type errors, run this one-liner in ~/folder/ to print the struct and function definitions from your three library modules:

```
cd ~/folder/ && head -n 120 src/lib.rs src/crypto/mod.rs src/consensus/mod.rs src/ml_shield/mod.rs
```


## 📜 License

Released under the **MIT License**.  
Copyright (c) 2026 **webxos**.

Open-source, verifiable, and permissionless.  
Use code with caution.
