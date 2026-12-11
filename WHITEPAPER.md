# Mechcoin: A Hybrid Post-Quantum & Deterministic ML-Hardened Decentralized Ledger

**Version 1.0 — Reference Specification**  
**Copyright © 2026 webxos** — MIT License

---

## Abstract

Existing proof-of-work cryptocurrencies rely on 256-bit Elliptic Curve Cryptography (secp256k1) and double SHA-256 hashing. While secure against current classical hardware, single-primitive elliptic curve systems remain vulnerable to quantum computers executing Shor’s algorithm and lack native defenses against adversarial network-layer flooding. 

Mechcoin introduces a defense-in-depth, GitHub-native reference architecture. It combines **4096-bit RSA-PSS** with **ML-DSA-65 (CRYSTALS-Dilithium)** in a mandatory dual-signature scheme, replaces SHA-256 with **BLAKE3**, and embeds a strictly deterministic, integer-quantized (`INT8`) machine learning perimeter to mitigate Sybil and mempool dust attacks without introducing floating-point consensus divergence.

---

## 1. Threat Model & Design Goals

1. **Quantum & Cryptanalytic Resilience:** Breaking a Mechcoin wallet must require simultaneously breaking both integer factorization at 4096 bits and Module-Lattice Learning With Errors (MLWE).
2. **Bit-Exact Determinism:** Every node architecture (x86_64, ARM64, WASM) must evaluate block validity and ML-assisted mempool/work proofs with zero floating-point variance.
3. **Verifiable Minimalism:** The entire protocol, genesis state, and browser light-client must be auditable and reproducible from a single open-source repository.

---

## 2. Hybrid Cryptographic Specification

### 2.1 Dual-Signature Wallet Scheme (`MECH-HYBRID-V1`)
A standard Mechcoin keypair consists of two independent asymmetric keypairs generated from a unified 512-bit CSPRNG seed:
* **Classical Component ($K_{\text{RSA}}$):** 4096-bit RSA keypair using Probabilistic Signature Scheme (**RSA-PSS**) with MGF1-SHA3-512 padding (~152 bits of classical security).
* **Post-Quantum Component ($K_{\text{PQC}}$):** **ML-DSA-65** (NIST FIPS 204), offering NIST Security Level 3 (~192-bit equivalent lattice security).

A transaction input spending an Unspent Transaction Output (UTXO) is valid **if and only if** both signatures verify against the transaction digest $H$:

$$\text{Verify}_{\text{MECH}}(PK, H, \sigma) = \text{Verify}_{\text{RSA-4096-PSS}}(PK_{\text{RSA}}, H, \sigma_{\text{RSA}}) \land \text{Verify}_{\text{ML-DSA-65}}(PK_{\text{PQC}}, H, \sigma_{\text{PQC}})$$

### 2.2 Hash-Commitment Addressing (`mech1...`)
To prevent public key exposure prior to spending, Mechcoin addresses are encoded using Bech32m over a 256-bit BLAKE3 commitment:

$$\text{AddressPayload} = \text{BLAKE3}\Big(\text{BLAKE3}(PK_{\text{RSA}} \parallel PK_{\text{PQC}})\Big)$$

Public keys remain completely hidden on-chain until the moment the UTXO is spent.

### 2.3 Hashing Primitive
All Merkle trees, block headers, and transaction identifiers use **BLAKE3** (256-bit output for consensus headers, 512-bit keyed mode for internal state commitments), eliminating length-extension vulnerabilities and accelerating verification on modern SIMD hardware.

---

## 3. Deterministic Machine Learning Security Perimeter

### 3.1 Strict Integer-Only Execution (`INT8` / `INT32`)
Standard floating-point (`FP32`/`FP16`) neural networks introduce non-deterministic rounding errors across different CPU/GPU instruction sets, which can cause catastrophic blockchain forks. All ML models in Mechcoin execute strictly using **quantized 8-bit integer weights (`INT8`)** and **32-bit integer accumulators (`INT32`)** with deterministic bit-shift scaling.

### 3.2 Adversarial Mempool Shield
Each node runs an embedded, lightweight `INT8` gradient-boosted decision tree / multilayer perceptron (~48 KB model weights stored in `/src/ml_shield/weights.bin`). 
* **Inputs:** Transaction byte size, input/output ratio, fee-per-byte delta, UTXO age, and peer propagation velocity.
* **Action:** Assigns an integer anomaly score $S \in [0, 255]$. Transactions exceeding threshold $\tau$ are dynamically rate-limited or require elevated proof-of-work fee multipliers, neutralizing spam floods and dust attacks without altering ledger consensus rules.

---

## 4. Consensus & Proof-of-Useful-Work (PoUW)

Mechcoin uses a hybrid **BLAKE3 + Deterministic Matrix-Challenge** consensus mechanism with a target block interval of **5 minutes** and an asymptotic supply cap of **21,000,000 MECH**.

1. **Challenge Seed:** Derived from `BLAKE3(PrevBlockHeader || MerkleRoot || Nonce)`.
2. **Deterministic Matrix Step:** The miner expands the seed into a deterministic $64 \times 64$ `INT8` matrix $A$ and vector $x$, computing $y = A \cdot x \pmod{2^{32}}$.
3. **Final Hash Check:** The block is valid when:

$$\text{BLAKE3}(\text{Header} \parallel y) < \text{Target}_{\text{Difficulty}}$$

Verification requires a single matrix-vector integer multiplication and one BLAKE3 hash, taking **< 0.2 milliseconds** even inside a browser-based WASM light client.

---

## 5. Signature & Transaction Size Trade-offs

| Component | Size (Bytes) | Security Assumption |
| :--- | :--- | :--- |
| `PK_RSA` (4096-bit modulus) | 512 | Integer Factorization |
| `PK_PQC` (ML-DSA-65) | 1,952 | Module-LWE Lattice |
| `Sig_RSA` (RSA-4096-PSS) | 512 | Integer Factorization |
| `Sig_PQC` (ML-DSA-65) | 3,309 | Module-LWE Lattice |
| **Total Witness Overhead** | **6,285** | **Dual-Hardness Hybrid** |

To prevent witness bloat from degrading block propagation, Mechcoin separates signature witnesses from the base transaction tree (Segregated Witness architecture) and enforces a **4 MB dynamic block weight limit**.

---

## 6. Reference Implementation & Auditability

Mechcoin rejects opaque binary distributions. All protocol constants, model weights, and genesis parameters are committed as plaintext or verifiable binary artifacts in the canonical GitHub repository, compiled into memory-safe Rust binaries and client-side WebAssembly modules.

**Copyright © 2026 webxos.**  
Released under the MIT License. Use code with caution.
