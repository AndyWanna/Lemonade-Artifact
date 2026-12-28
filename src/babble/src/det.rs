//! Deterministic hash collections.
//!
//! `std::collections::HashMap` seeds its hasher randomly in every process, so
//! anything that iterates one -- candidate patterns, beam tables, tie-breaks --
//! can visit entries in a different order on every run, and learning then
//! returns different libraries for the same input (Polybench matrix-vector
//! flipped between two results run to run). egg already uses a fixed hasher
//! (fxhash); the learning code uses these aliases for the same reason.
pub type HashMap<K, V> = std::collections::HashMap<K, V, fxhash::FxBuildHasher>;
pub type HashSet<K> = std::collections::HashSet<K, fxhash::FxBuildHasher>;
