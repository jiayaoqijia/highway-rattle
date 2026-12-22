<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">highway-rattle</h1>

<p align="center">
  <strong>The keyed hash HighwayHash, proved equal to a written definition</strong>
  <br />
  The Rust crate <a href="https://github.com/nickbabcock/highway-rs"><code>highway</code></a> rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20highway%201.3.0-18%2C140%20cases-blue" alt="tested against highway 1.3.0: 18,140 cases" /></a>
  <a href="#what-the-proofs-rest-on"><img src="https://img.shields.io/badge/constant%20time-not%20proved-red" alt="constant time: not proved" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/nickbabcock/highway-rs"><img src="https://img.shields.io/badge/port%20of-highway-dea584?logo=rust&amp;logoColor=white" alt="port of: highway" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!CAUTION]
> **Nothing is proved about time.** HighwayHash takes a secret key, but whether this code takes the same time for
> every key and message isn't proved. Nothing is proved about how hard the hash is to attack either.

> [!IMPORTANT]
> **Proved:** every hash and every write gives what the definition here says, for every key and message, and the
> packets go through vectors of four words as in the crate's AVX2 code. **Only tested:** that the definition is
> HighwayHash. It is written from the Rust crate's portable code, and the tests compare it with the crate, with the
> examples of its README and with the first results of the reference code's tests. **Missing:** the crate's code for
> SSE, NEON and WebAssembly, `checkpoint` and `io::Write`. **Limits:** nothing is proved about time, the hasher's
> state isn't erased when it is dropped, and **it is about 2.3 times slower than the crate** on long messages and two to
> three times slower on short ones; see [Benchmarks](#benchmarks).

HighwayHash is a keyed hash by Jyrki Alakuijala, Bill Cox and Jan Wassenberg. It takes a key of 256 bits and gives a
hash of 64, 128 or 256 bits. Its state is 16 words, and each packet of 32 bytes goes in through additions,
multiplications of 32-bit halves and a shuffle of bytes. This library has the interface of the Rust crate: a hasher
that takes the message in pieces, and a builder for the standard library's maps.

```rust
use highway::{HighwayHasher, Key};

let key = Key([1, 2, 3, 4]);
assert!(HighwayHasher::new(key).hash64(&[255]) == 0x7858_f24d_2d79_b2b2);

let mut hasher = HighwayHasher::new(key);
hasher.append(&[255]);
assert!(hasher.finalize128() == [0xbb00_7d24_62e7_7f3c, 0x2245_08f9_16b3_991f]);
```

| Claim | Basis |
|:--|:--|
| `hash64`, `hash128` and `hash256` give the definition's hash, for every key and message | **Proved** |
| A message in pieces gives the hash of the whole message, whatever the pieces | **Proved** |
| `std::hash::Hasher` and `BuildHasher` see the same: the standard library's contracts say what a key hashes to | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the Rust crate, in 18,140 cases, and the seven published results | **Tested** |
| It takes the same time for every key | **No claim** |
| It is as fast as the Rust crate | **No**: about 2.3 times slower than its AVX2 code on long messages, and 7 times faster than its portable code |

**Related work.** Google's [highwayhash](https://github.com/google/highwayhash) is the reference code, in C++, with code
for each kind of vector unit. The Rust crate follows it. This port has the crate's interface and proofs, and does whole
packets on vectors of four words.

## Features

- **The interface of `highway` 1.3.0**: `Key`, `HighwayHasher` with `new`, `append`, `finalize64`, `finalize128`,
  `finalize256`, `hash64`, `hash128` and `hash256`, and `HighwayBuildHasher` for maps.
- **Proved from a definition** of about 170 lines, whose parts have the names of the crate's.
- **Real contracts for `std::hash::Hasher`**, so a proof about a key in a map can say which number it hashes to.
- **Packets on vectors.** The state stays in four `u64x4` over all the packets of one `append`, and the zipper merge
  is one shuffle of bytes, proved equal to the definition's masks and shifts byte by byte.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, from a folder that has the checkout `rattle` built in it:

```bash
git clone https://github.com/jiayaoqijia/highway-rattle.git
cd highway-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/highway.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/highway.txt

# Time it, here and in Rust
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "highway_rattle")
local_path_override(module_name = "highway_rattle", path = "../highway-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@highway_rattle//highway",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of HighwayHash on numbers and lists of bytes, [`highway/specs/Highway.antt`](highway/specs/Highway.antt),
and on what a hasher holds between pieces, [`highway/specs/State.antt`](highway/specs/State.antt). These are their
main parts:

```
-- The state for a key: v0 is init0 xor the key, v1 is init1 xor the key with its halves swapped
start key = [ bit_xor (at init0 0) (at key 0), ... ] ++ init0 ++ init1

-- One packet of four words: into v1, the products of halves into mul0 and mul1, then the zipper merges
update s lanes = ...

-- The state after the first n packets
hash s _ zero = s
hash s bytes (suc n) = update (hash s bytes n) (lanes (32 * n) bytes)

-- The bytes after the packets, padded to one packet, after the size went into v0 and v1
remainder s rest = update turned (lanes 0 (padded rest))

-- A write: the bytes go after those that the hasher kept, and the whole packets go through the state
write bytes it = let all = it.rest ++ bytes in
    record { value = hash it.value all (length all / 32); rest = drop (32 * (length all / 32)) all }

finalize64 it = out64 (permute 4 (closed it))
hash64 key message = finalize64 (write message (begin key))
```

```mermaid
flowchart LR
    src["<b>highway/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>highway/specs</b><br/>HighwayHash as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>highway/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a `Key` as a list of four words, and a `HighwayHasher` as its state and the bytes it keeps.

| Function | Promise |
|:--|:--|
| `HighwayHasher::new` | `begin key`: the state of the key, and no bytes |
| `append` | `write data`: whole packets go through the state, and fewer than 32 bytes stay |
| `finalize64`, `finalize128`, `finalize256` | The bytes left through `remainder`, then 4, 6 or 10 permutations, then `out64`, `out128` or `out256` |
| `hash64`, `hash128`, `hash256` | `write`, then the same |
| `Default` | `begin` of the key of zeros |
| `Clone` | An equal hasher |
| `Hasher` and `BuildHasher` | The same, through `state`, which the standard library's contracts use. `finish` leaves the hasher as it is |

`write-append` in [`Lemmas.antt`](highway/specs/Lemmas.antt) proves that two writes are one write of both pieces, so
the [example](example/src/main.rt) proves that a record in two appends hashes as one message.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare [`Highway.antt`](highway/specs/Highway.antt) with the crate's `src/portable.rs`, and read the
  contracts of the functions that you use. No standard defines HighwayHash, and no proof computes the published
  results from the definition. The vector test checks them on the code.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**Nothing is proved about time.** The code has no branch on the key or on the bytes, only on their number, but the
compiler and the processor are free to differ. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 384 | 224 | 1,134 |

The largest part of the proofs is on `append`: a piece that fits in the buffer, one that fills it first, and one that
finds it empty, each with the lemma that packets after the first `k` are those of the bytes after them. The steps on
the state are long but plain, and `cc` joins their facts. The vector code takes the other large part: one lemma for
each byte of the zipper merge shows that the shuffle gives the definition's masks and shifts, 16 in all, and each
step on a vector comes to its four lanes through the contracts of Rattle's `Simd`.

## Design

```mermaid
flowchart LR
    key["key"] --> start["<b>start</b><br/>16 words"]
    bytes["bytes"] --> packets["<b>packets of 32</b><br/>update"]
    start --> packets
    packets --> rest["<b>the rest</b><br/>0 to 31 bytes,<br/>padded"]
    rest --> perm["<b>permute</b><br/>4, 6 or 10 times"]
    perm --> out["hash<br/>64, 128 or 256 bits"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class packets,rest,perm step
    class out done
```

The hasher keeps its state as an array of 16 words, and a buffer of 32 bytes for what a piece leaves. A piece that
fills the buffer first sends it through, then the packets of the piece go straight from the slice. Whole packets and
the permutations go through [`vector.rt`](highway/src/vector.rt), as in the crate's AVX2 code: the state is four
`u64x4`, loaded once and kept over all the packets of one `append`. The multiplications of 32 by 32 bits take the
lanes' low halves and `>> 32`, and the zipper merge is one `swizzle` of the 32 bytes that stays inside each half of
16. The bytes after the packets go through the crate's portable steps, in [`words.rt`](highway/src/words.rt).

## API

| Part | Available |
|:--|:--|
| `Key` | `Key([u64; 4])`, `Clone`, `Copy`, `Default` |
| `HighwayHasher` | `new`, `append`, `finalize64`, `finalize128`, `finalize256`, `hash64`, `hash128`, `hash256`, `Default`, `Clone`, `Hasher` |
| `HighwayBuildHasher` | `new`, `BuildHasher`, `Clone`, `Copy`, `Default` |

### What is missing

- `AvxHash`, `SseHash`, `NeonHash`, `WasmHash` and `PortableHash` by those names, and the choice between them at run
  time. `HighwayHasher` here is the one hasher, with vectors of four words for the packets. Rattle builds for
  x86-64-v3 processors, which have AVX2.
- The trait `HighwayHash`. Its methods are methods of `HighwayHasher`.
- `checkpoint` and `from_checkpoint`, `io::Write`, `Debug`, and `Key`'s conversions.

### What differs

- `append`, `finalize64` and the others aren't methods of a trait, so code that calls them through `HighwayHash`
  needs a change.

## Use it with an AI model

[`skills/highway-rattle`](skills/highway-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, what the library doesn't promise, and how to use the contracts in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/highway-rattle
/plugin install highway-rattle@highway-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/highway-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Give each record a 64-bit checksum with HighwayHash, written field by field, and prove that it is the hash of the
> fields joined.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`highway/src`](highway/src) | The code, with its contracts |
| [`highway/specs`](highway/specs) | HighwayHash as a definition, and what a hasher holds |
| [`highway/proofs`](highway/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 18,140 cases, and compares each with what the Rust crate 1.3.0 gives. They hash every
length up to 700 bytes and some longer ones up to 3,000,001 bytes, each with five kinds of bytes: random, all 0, all
255, with the high half set, or counting up. Each length has four kinds of case: the whole message with all six
results; the message in up to eight pieces, with copies of the hasher that go on in another way; the standard
library's `Hasher`, from the builder and by default, with `finish` after each piece; and pieces of one length from 1
to 40 bytes. The keys are random, all zeros or all ones.

The same program checks the three results in the crate's README and the first four results of 64 bits in the tests of
Google's reference code. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Twenty-four planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time. For each,
the build's log shows a goal that stays open, or a proof that fails over a value, not only a name that went missing:

- `new` takes the key into v1 without swapping its halves
- `new` has an init constant one off
- `append` keeps a piece that just fills the buffer, and doesn't hash it
- `append` takes the tail from the wrong place
- the rest is left out when it is one byte
- `finalize64` does three permutations
- `finalize64` adds word 5 where it should add word 4
- `finalize128` takes word 6 where it should take word 7
- `finalize256` gives its halves swapped
- `hash64` appends nothing
- `hash128` appends nothing
- `hash256` appends the data twice
- `Default` has the key of ones
- `Hasher::finish` gives the lower word of 128 bits
- `zipper_low` shifts by 8 where it should shift by 16
- `zipper_high` shifts a mask by one byte too few
- a word is read with the bytes in the other order
- `reduce` doesn't mask a3
- the high half of a word turns the other way
- the shuffle of the vector zipper takes one byte from the wrong place
- the vector update takes the low half of v0 where it should take the high one
- the vector packet starts one byte late
- one packet too few goes through the vectors
- the vector permutation takes the words of v0 in the wrong order

For nine of them, those of `finalize64`, `finalize128`, `finalize256`, `Hasher::finish` and the vector code, the proof
written by hand for that goal no longer fits the code, so it was removed for the bug, and the log shows the goal that
is left. Two more were refused, but only because a written proof no longer joins the definition: the middle byte of
the padding, and the size in `remainder`. They aren't counted.

</details>

## Benchmarks

The lower the better. `Rust` is `highway` 1.3.0, compiled by rustc 1.97 with LTO. Its `HighwayHasher` picks the AVX2
code at run time on this machine, so the last column, with AVX2 for the whole program, changes little.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `hash64`, 8 bytes | 102 ns | 47.8 ns | 38.8 ns |
| `hash64`, 64 bytes | 67.5 ns | 38.9 ns | 27.8 ns |
| `hash64`, 1 KiB | 281 ns | 131 ns | 126 ns |
| `hash64`, 1 MiB | 234 µs | 102 µs | 109 µs |
| `hash256`, 1 KiB | 330 ns | 153 ns | 151 ns |
| `append`, 100 bytes | 28.1 ns | 23.6 ns | 24.7 ns |
| `Hasher`, write 8 bytes and `finish` | 111 ns | 41.4 ns | 38.6 ns |

**This port is about 2.3 times slower than the crate on long messages, and two to three times slower on short ones.** It
hashes a long message at about 4.5 GB/s, and the crate at about 10 GB/s. Both do each packet on four words at once,
with the zipper merge as one byte shuffle. Where the rest of the time goes isn't measured. The crate's `PortableHash`
takes 1.75 ms for 1 MiB, so this port is about 7 times faster than that. Before the vector code, this port took
1.17 ms for 1 MiB.

These are the best of 5 runs, on a shared cloud machine that was busy (Intel Xeon at 2.2 GHz), so small
differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source, and
`cargo run --release --features portable` times `PortableHash`.

## FAQ

### Can I use it for a hash map whose keys come from strangers?

HighwayHash is meant for that, with a secret random key. But nothing here proves how hard it is to attack, or that
the time doesn't depend on the key, and nobody has audited this code.

### Why is it slower than the crate?

Both do the packets on vectors of four words. The crate writes them with AVX2 intrinsics by hand, and this port with
Rattle's `Simd` types under proved contracts. Where the difference comes from isn't measured. See
[Benchmarks](#benchmarks).

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `highway` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definition in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //highway:highway.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/highway-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

highway-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface and the definition follow [`highway`](https://github.com/nickbabcock/highway-rs) by Nick Babcock, under
the MIT license, which follows HighwayHash by Jyrki Alakuijala, Bill Cox and Jan Wassenberg. None of them has a part in
this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
