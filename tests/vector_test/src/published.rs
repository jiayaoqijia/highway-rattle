// Copyright 2026 The highway-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Results that others published.

use crate::api;

fn same(what: &str, got: &[u64], wanted: &[u64]) -> usize {
    if got == wanted {
        0
    } else {
        println!("wrong: {}", what);
        1
    }
}

/// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    let mut wrong = 0;

    // The examples in the Rust crate's README: the byte 255 under the key 1, 2, 3, 4
    let key = [1, 2, 3, 4];
    wrong += same("64 bits of [255]", &[api::hash64(api::new(key), &[255])], &[0x7858f24d2d79b2b2]);
    wrong += same("128 bits of [255]", &api::hash128(api::new(key), &[255]), &[0xbb007d2462e77f3c, 0x224508f916b3991f]);
    wrong += same(
        "256 bits of [255]",
        &api::hash256(api::new(key), &[255]),
        &[0x7161cadbf7cd70e1, 0xaac4905de62b2f5e, 0x07b02b936933faa7, 0xc8efcfc45b239f8d],
    );

    // The first results of 64 bits in the reference implementation's tests: the bytes 0, 1, ... i - 1 under the key
    // whose bytes are 0 to 31
    let key = [0x0706050403020100, 0x0f0e0d0c0b0a0908, 0x1716151413121110, 0x1f1e1d1c1b1a1918];
    let expected = [0x907a56de22c26e53, 0x7eab43aac7cddd78, 0xb8d0569ab0b53d62, 0x5c6befab8a463d80];
    let data = [0u8, 1, 2];
    for i in 0..4 {
        wrong += same("reference", &[api::hash64(api::new(key), &data[..i])], &[expected[i]]);
    }
    (wrong, 7)
}
