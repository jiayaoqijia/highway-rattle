// Copyright 2026 The highway-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The library, by the names that `times.rs` calls. rust/src/api.rs has the same names over the Rust crate.

use std::hash::BuildHasher;
pub use highway::{HighwayBuildHasher, HighwayHasher, Key};

pub fn new(key: [u64; 4]) -> HighwayHasher {
    HighwayHasher::new(Key(key))
}
pub fn builder(key: [u64; 4]) -> HighwayBuildHasher {
    HighwayBuildHasher::new(Key(key))
}
pub fn build(builder: &HighwayBuildHasher) -> HighwayHasher {
    builder.build_hasher()
}
pub fn append(hasher: &mut HighwayHasher, data: &[u8]) {
    hasher.append(data)
}
pub fn hash64(hasher: HighwayHasher, data: &[u8]) -> u64 {
    hasher.hash64(data)
}
pub fn hash256(hasher: HighwayHasher, data: &[u8]) -> [u64; 4] {
    hasher.hash256(data)
}
