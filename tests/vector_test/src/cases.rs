// Copyright 2026 The sm3-rattle Authors
// Copyright 2026 The highway-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The results of one line of the test file, as bytes, one after the other. tests/oracle compiles this file too, with
// an `api` over the Rust crate, so both programs make the same calls.

use crate::api;
use crate::bytes;
use std::hash::{BuildHasher, Hasher};

pub fn digests(kind: u8, pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let data = bytes::bytes(pattern, seed, len);
    let key = key_of(seed);
    match kind {
        b'w' => whole(key, &data),
        b'p' => pieces(key, &data, &bytes::cuts(seed, len), seed),
        b'h' => standard(key, &data, &bytes::cuts(seed, len)),
        _ => small(key, &data, (seed % 40 + 1) as usize),
    }
}

/// A key from the seed, with some keys of zeros and ones
fn key_of(seed: u64) -> [u64; 4] {
    let mut random = bytes::Random { state: seed ^ 0x5851f42d4c957f2d };
    match seed % 8 {
        0 => [0, 0, 0, 0],
        1 => [u64::MAX, u64::MAX, u64::MAX, u64::MAX],
        _ => [random.next(), random.next(), random.next(), random.next()],
    }
}

fn put(out: &mut Vec<u8>, words: &[u64]) {
    for word in words {
        out.extend_from_slice(&word.to_le_bytes());
    }
}

/// One message at once, in each length of result
fn whole(key: [u64; 4], data: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut hasher = api::new(key);
    api::append(&mut hasher, data);
    put(&mut out, &[api::finalize64(hasher.clone())]);
    put(&mut out, &api::finalize128(hasher.clone()));
    put(&mut out, &api::finalize256(hasher));
    put(&mut out, &[api::hash64(api::new(key), data)]);
    put(&mut out, &api::hash128(api::new(key), data));
    put(&mut out, &api::hash256(api::new(key), data));
    out
}

/// The message in pieces, with copies of the hasher that go on in another way
fn pieces(key: [u64; 4], data: &[u8], cuts: &[usize], seed: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut hasher = api::new(key);
    let mut from = 0;
    for (i, &to) in cuts.iter().enumerate() {
        api::append(&mut hasher, &data[from..to]);
        from = to;
        if (seed >> i) % 3 == 0 {
            let mut other = hasher.clone();
            api::append(&mut other, &data[..to / 2]);
            put(&mut out, &api::finalize256(other));
        }
    }
    put(&mut out, &[api::finalize64(hasher.clone())]);
    put(&mut out, &api::finalize128(hasher.clone()));
    put(&mut out, &api::hash256(hasher, b"another ending"));
    out
}

/// By the standard library's traits: a hasher from the builder, and the default hasher
fn standard(key: [u64; 4], data: &[u8], cuts: &[usize]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut hasher = api::builder(key).build_hasher();
    let mut from = 0;
    for &to in cuts {
        hasher.write(&data[from..to]);
        from = to;
        put(&mut out, &[hasher.finish()]);
    }
    hasher.write(data);
    put(&mut out, &[hasher.finish()]);
    let mut plain = api::default();
    plain.write(data);
    put(&mut out, &[plain.finish()]);
    out
}

/// Pieces of one length
fn small(key: [u64; 4], data: &[u8], piece: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut hasher = api::new(key);
    for chunk in data.chunks(piece) {
        api::append(&mut hasher, chunk);
    }
    put(&mut out, &api::finalize128(hasher.clone()));
    put(&mut out, &[api::finalize64(hasher)]);
    out
}
