//! Consensus and Hybrid BLAKE3 + Deterministic Matrix PoUW
//!
//! Copyright (c) 2026 webxos — MIT License.

use blake3::Hasher;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Consensus-related errors
#[derive(Debug, Error)]
pub enum ConsensusError {
    #[error("invalid block header")]
    InvalidHeader,
    #[error("proof-of-work failed")]
    PowFailed,
    #[error("matrix verification failed")]
    MatrixFailed,
}

/// Simplified block header for the reference implementation
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlockHeader {
    pub version: u32,
    pub prev_hash: [u8; 32],
    pub merkle_root: [u8; 32],
    pub timestamp: u64,
    pub bits: u32,
    pub nonce: u64,
    /// Result of the deterministic matrix challenge (y)
    pub matrix_result: [u8; 32],
}

impl BlockHeader {
    /// Serialize header fields (excluding matrix_result) for hashing
    pub fn serialize_for_pow(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(80);
        buf.extend_from_slice(&self.version.to_le_bytes());
        buf.extend_from_slice(&self.prev_hash);
        buf.extend_from_slice(&self.merkle_root);
        buf.extend_from_slice(&self.timestamp.to_le_bytes());
        buf.extend_from_slice(&self.bits.to_le_bytes());
        buf.extend_from_slice(&self.nonce.to_le_bytes());
        buf
    }
}

/// Expand a 32-byte seed into a deterministic 64×64 INT8 matrix and vector.
/// Pure integer arithmetic — no floating point.
fn expand_matrix_challenge(seed: &[u8; 32]) -> ([[i8; 64]; 64], [i8; 64]) {
    let mut state = *seed;
    let mut matrix = [[0i8; 64]; 64];
    let mut vector = [0i8; 64];

    // Simple deterministic expansion using successive BLAKE3
    for i in 0..64 {
        let mut hasher = Hasher::new();
        hasher.update(&state);
        hasher.update(&[i as u8]);
        let h = hasher.finalize();
        let bytes = h.as_bytes();
        for j in 0..64 {
            matrix[i][j] = bytes[j % 32] as i8;
        }
        state = *bytes;
    }

    let mut hasher = Hasher::new();
    hasher.update(&state);
    hasher.update(b"vector");
    let h = hasher.finalize();
    for i in 0..64 {
        vector[i] = h.as_bytes()[i % 32] as i8;
    }

    (matrix, vector)
}

/// Compute y = A · x  (mod 2^32) using INT32 accumulators.
fn matrix_vector_mul(matrix: &[[i8; 64]; 64], vector: &[i8; 64]) -> [u8; 32] {
    let mut result = [0u8; 32];
    let mut acc = [0i32; 64];

    for i in 0..64 {
        let mut sum: i32 = 0;
        for j in 0..64 {
            sum = sum.wrapping_add((matrix[i][j] as i32) * (vector[j] as i32));
        }
        acc[i] = sum;
    }

    // Fold into 32 bytes
    for i in 0..32 {
        let v = acc[i].wrapping_add(acc[i + 32]);
        result[i] = (v as u32).to_le_bytes()[0];
    }
    result
}

/// Perform the hybrid PoUW check:
/// 1. Seed = BLAKE3(prev || merkle || nonce)
/// 2. Expand to matrix A and vector x
/// 3. y = A · x
/// 4. BLAKE3(header || y) < target
pub fn check_proof_of_work(header: &BlockHeader, target: &[u8; 32]) -> Result<(), ConsensusError> {
    // Challenge seed
    let mut hasher = Hasher::new();
    hasher.update(&header.prev_hash);
    hasher.update(&header.merkle_root);
    hasher.update(&header.nonce.to_le_bytes());
    let seed = *hasher.finalize().as_bytes();

    let (matrix, vector) = expand_matrix_challenge(&seed);
    let y = matrix_vector_mul(&matrix, &vector);

    // Verify the claimed matrix_result matches
    if y != header.matrix_result {
        return Err(ConsensusError::MatrixFailed);
    }

    // Final hash
    let mut hasher = Hasher::new();
    hasher.update(&header.serialize_for_pow());
    hasher.update(&y);
    let hash = *hasher.finalize().as_bytes();

    // Compare as big-endian integer (simple byte-wise for reference)
    if hash.as_slice() >= target.as_slice() {
        return Err(ConsensusError::PowFailed);
    }

    Ok(())
}

/// Basic block validation skeleton
pub fn validate_block(header: &BlockHeader, target: &[u8; 32]) -> Result<(), ConsensusError> {
    if header.version == 0 {
        return Err(ConsensusError::InvalidHeader);
    }
    check_proof_of_work(header, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_expansion_is_deterministic() {
        let seed = [42u8; 32];
        let (m1, v1) = expand_matrix_challenge(&seed);
        let (m2, v2) = expand_matrix_challenge(&seed);
        assert_eq!(m1, m2);
        assert_eq!(v1, v2);
    }
}
