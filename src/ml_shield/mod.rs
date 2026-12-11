//! Deterministic INT8 Machine Learning Security Perimeter
//!
//! Copyright (c) 2026 webxos — MIT License.
//!
//! All scoring is performed with pure integer arithmetic (INT8 weights, INT32
//! accumulators) to guarantee bit-exact consensus across architectures.

use serde::{Deserialize, Serialize};

/// Anomaly score in [0, 255]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AnomalyScore(pub u8);

impl AnomalyScore {
    pub const MAX: AnomalyScore = AnomalyScore(255);
    pub const MIN: AnomalyScore = AnomalyScore(0);
}

/// Transaction features used by the mempool shield
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TxFeatures {
    /// Serialized transaction size in bytes
    pub size: u32,
    /// Number of inputs
    pub input_count: u16,
    /// Number of outputs
    pub output_count: u16,
    /// Fee per byte (integer, scaled)
    pub fee_per_byte: u32,
    /// Age of the oldest spent UTXO in blocks
    pub utxo_age: u32,
    /// Peer propagation velocity proxy (integer)
    pub propagation_score: u16,
}

/// Lightweight deterministic INT8 anomaly detector
///
/// Reference implementation uses a fixed decision-tree style scoring function.
/// Production deployments replace the weight tables with the committed
/// `weights.bin` artifact while preserving the exact integer arithmetic.
pub struct MempoolShield {
    /// Threshold above which transactions are rate-limited
    pub threshold: AnomalyScore,
}

impl Default for MempoolShield {
    fn default() -> Self {
        Self {
            threshold: AnomalyScore(180),
        }
    }
}

impl MempoolShield {
    /// Compute anomaly score using only integer operations.
    ///
    /// This reference function is intentionally simple and fully deterministic.
    /// A full gradient-boosted / MLP model with INT8 weights would live here
    /// and be loaded from the committed weights.bin file.
    pub fn score(&self, features: &TxFeatures) -> AnomalyScore {
        // Deterministic integer scoring (placeholder for full INT8 model)
        let mut score: i32 = 0;

        // Size penalty (larger txs more suspicious under spam)
        if features.size > 10_000 {
            score += 40;
        } else if features.size > 2_000 {
            score += 15;
        }

        // High input/output ratio (possible dust aggregation)
        let ratio = if features.output_count > 0 {
            (features.input_count as i32 * 100) / features.output_count as i32
        } else {
            200
        };
        if ratio > 150 {
            score += 35;
        }

        // Very low fee
        if features.fee_per_byte < 5 {
            score += 50;
        } else if features.fee_per_byte < 20 {
            score += 20;
        }

        // Very young UTXOs (possible chain analysis resistance or spam)
        if features.utxo_age < 6 {
            score += 25;
        }

        // Low propagation score (possible Sybil origin)
        if features.propagation_score < 10 {
            score += 30;
        }

        // Clamp to [0, 255]
        let clamped = score.clamp(0, 255) as u8;
        AnomalyScore(clamped)
    }

    /// Returns true if the transaction should be rate-limited or require
    /// elevated fee / PoW multiplier.
    pub fn is_anomalous(&self, features: &TxFeatures) -> bool {
        self.score(features) > self.threshold
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_is_deterministic() {
        let shield = MempoolShield::default();
        let f = TxFeatures {
            size: 500,
            input_count: 1,
            output_count: 2,
            fee_per_byte: 50,
            utxo_age: 100,
            propagation_score: 50,
        };
        let s1 = shield.score(&f);
        let s2 = shield.score(&f);
        assert_eq!(s1, s2);
    }

    #[test]
    fn high_size_raises_score() {
        let shield = MempoolShield::default();
        let normal = TxFeatures {
            size: 300,
            input_count: 1,
            output_count: 1,
            fee_per_byte: 50,
            utxo_age: 100,
            propagation_score: 50,
        };
        let large = TxFeatures {
            size: 15_000,
            ..normal.clone()
        };
        assert!(shield.score(&large) > shield.score(&normal));
    }
}
