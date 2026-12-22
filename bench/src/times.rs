// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The sm3-rattle Authors
// Copyright 2026 The highway-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the hash function. This file also compiles against the Rust crate `highway`, through another `api`, with
// which it compares: see README.md.

use crate::api;
use std::hash::Hasher;
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let data = black_box(vec![7u8; 1 << 20]);
    let key = black_box([1, 2, 3, 4]);

    println!("hash64 of one message");
    for (name, len, rounds) in [
        ("  0 bytes", 0, 200_000),
        ("  8 bytes", 8, 200_000),
        ("  31 bytes", 31, 200_000),
        ("  64 bytes", 64, 200_000),
        ("  256 bytes", 256, 100_000),
        ("  1024 bytes", 1024, 20_000),
        ("  16384 bytes", 16384, 2_000),
        ("  1048576 bytes", 1 << 20, 20),
    ] {
        time!(name, rounds, {
            black_box(api::hash64(api::new(key), black_box(&data[..len])));
        });
    }
    time!("hash256 of 1024 bytes", 20_000, {
        black_box(api::hash256(api::new(key), black_box(&data[..1024])));
    });
    let mut hasher = api::new(key);
    time!("append 13 bytes", 500_000, {
        api::append(&mut hasher, black_box(&data[..13]));
    });
    time!("append 100 bytes", 200_000, {
        api::append(&mut hasher, black_box(&data[..100]));
    });
    let builder = api::builder(key);
    time!("Hasher: write 8 bytes, finish", 200_000, {
        let mut one = api::build(&builder);
        one.write(black_box(&data[..8]));
        black_box(one.finish());
    });
}
