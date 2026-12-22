// Copyright 2026 The highway-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The Rust crate, by the names that `cases.rs` calls: the methods of its trait `HighwayHash` as functions.

use highway::HighwayHash;
pub use highway::{HighwayBuildHasher, HighwayHasher, Key};

pub fn new(key: [u64; 4]) -> HighwayHasher {
    HighwayHasher::new(Key(key))
}
pub fn default() -> HighwayHasher {
    HighwayHasher::default()
}
pub fn builder(key: [u64; 4]) -> HighwayBuildHasher {
    HighwayBuildHasher::new(Key(key))
}
pub fn append(hasher: &mut HighwayHasher, data: &[u8]) {
    hasher.append(data)
}
pub fn finalize64(hasher: HighwayHasher) -> u64 {
    hasher.finalize64()
}
pub fn finalize128(hasher: HighwayHasher) -> [u64; 2] {
    hasher.finalize128()
}
pub fn finalize256(hasher: HighwayHasher) -> [u64; 4] {
    hasher.finalize256()
}
pub fn hash64(hasher: HighwayHasher, data: &[u8]) -> u64 {
    hasher.hash64(data)
}
pub fn hash128(hasher: HighwayHasher, data: &[u8]) -> [u64; 2] {
    hasher.hash128(data)
}
pub fn hash256(hasher: HighwayHasher, data: &[u8]) -> [u64; 4] {
    hasher.hash256(data)
}
