// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The sm3-rattle Authors
// Copyright 2026 The highway-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `highway` 1.3.0 gives.
//!
//! A line is `KIND PATTERN SEED LENGTH` in base 10, and then the bytes of `cases.rs` in hexadecimal. PATTERN, SEED and
//! LENGTH name the message and its pieces (`bytes.rs`). The kinds are:
//!
//! - `w`: one message at once, with results of 64, 128 and 256 bits
//! - `p`: the message in pieces, with copies of the hasher that go on in another way
//! - `h`: the message in pieces by the standard library's `Hasher`, from the builder and by default
//! - `s`: the message in pieces of one length from 1 to 40 bytes
//!
//! The key comes from the seed.

mod api;
#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    if let Some(folder) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261223 };

    let mut lengths: Vec<usize> = (0..=700).collect();
    lengths.extend([65_535, 65_536, 65_537, (1 << 20) - 1, 1 << 20, 3_000_001]);
    for _ in 0..200 {
        lengths.push((700 + random.next() % 20_000) as usize);
    }
    for len in lengths {
        for pattern in 0..5 {
            for kind in [b'w', b'p', b'h', b's'] {
                let seed = random.next();
                write!(out, "{} {pattern} {seed} {len} ", kind as char).unwrap();
                for byte in cases::digests(kind, pattern, seed, len) {
                    write!(out, "{byte:02x}").unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
}
