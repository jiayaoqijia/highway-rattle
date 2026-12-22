# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## sm3-rattle, wyhash-rattle and siphasher-rattle

By the same author, under the GNU General Public License, version 3. This repository started as a copy of
[sm3-rattle](https://github.com/jiayaoqijia/sm3-rattle). These files are adapted from those ports, and have their
copyright lines:

| Files | Follow |
|:--|:--|
| `highway/src/hasher.rt`, `highway/proofs/Append.antt` | The buffer of sm3-rattle and its proof: a piece fills the buffer, whole packets go straight through, and the rest is kept |
| `highway/src/words.rt` | `put` of sm3-rattle, and the read of a word in little-endian order of wyhash-rattle |
| `highway/specs/State.antt`, `highway/specs/Lemmas.antt` | The state of the standard library's `Hasher` packed into one number, from siphasher-rattle |
| `tests`, `bench`, the pages | The tests, the benchmark and the layout of the pages |

## OpenSSL

Copyright The OpenSSL Project Authors, under the [Apache License 2.0](licenses/openssl/LICENSE). The buffer of
sm3-rattle comes from openssl-rattle, where its structure follows `include/crypto/md32_common.h`, and the buffer in
`highway/src/hasher.rt` follows it.

## The Rust crate `highway`

By Nick Babcock, under the [MIT](licenses/highway/LICENSE-MIT) license.

| Files | Follow |
|:--|:--|
| `highway/specs/Highway.antt`, `highway/src/words.rt` | The steps of its portable code, `src/portable.rs`: the update, the zipper merge, the padding of the rest, the permutation and the reductions |
| `highway/src/vector.rt` | Its AVX2 code, `src/x86/avx.rs` and `src/x86/v4x64u.rs`: the state as four vectors of four words, the multiplication of the lanes' low halves, and the zipper merge as one shuffle of bytes with its mask |
| `highway/src/hasher.rt` | The names and signatures of `HighwayHasher`, `HighwayBuildHasher`, `Key` and the methods of the trait `HighwayHash` |
| `tests/vector_test/src/published.rs` | The examples of its README |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

HighwayHash itself is by Jyrki Alakuijala, Bill Cox and Jan Wassenberg of Google. Their paper is arXiv 1612.06257.
This repository copies no code of theirs. `published.rs` compares with the first four results of 64 bits in the tests
of their reference code.
