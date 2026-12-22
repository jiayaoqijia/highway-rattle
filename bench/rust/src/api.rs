// Copyright 2026 The highway-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The Rust crate, by the names that `times.rs` calls. Its `HighwayHasher` picks AVX2 or SSE 4.1 when the processor has
// them. With the feature `portable` this uses its `PortableHash` instead, which is written without vector
// instructions.

use highway::{HighwayHash, Key};
#[cfg(not(feature = "portable"))]
use std::hash::BuildHasher;

#[cfg(not(feature = "portable"))]
pub use highway::{HighwayBuildHasher as Builder, HighwayHasher as Hash};
#[cfg(feature = "portable")]
pub use highway::PortableHash as Hash;

#[cfg(feature = "portable")]
pub struct Builder(Key);

pub fn new(key: [u64; 4]) -> Hash {
    Hash::new(Key(key))
}
#[cfg(not(feature = "portable"))]
pub fn builder(key: [u64; 4]) -> Builder {
    Builder::new(Key(key))
}
#[cfg(not(feature = "portable"))]
pub fn build(builder: &Builder) -> Hash {
    builder.build_hasher()
}
#[cfg(feature = "portable")]
pub fn builder(key: [u64; 4]) -> Builder {
    Builder(Key(key))
}
#[cfg(feature = "portable")]
pub fn build(builder: &Builder) -> Hash {
    Hash::new(builder.0)
}
pub fn append(hasher: &mut Hash, data: &[u8]) {
    hasher.append(data)
}
pub fn hash64(hasher: Hash, data: &[u8]) -> u64 {
    hasher.hash64(data)
}
pub fn hash256(hasher: Hash, data: &[u8]) -> [u64; 4] {
    hasher.hash256(data)
}
