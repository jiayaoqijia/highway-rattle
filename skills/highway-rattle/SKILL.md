---
name: highway-rattle
description: "Use highway-rattle, the keyed hash HighwayHash (the crate highway 1.3.0) with proofs, for Rattle. Use when Rattle code (.rt files) hashes byte strings or map keys with HighwayHash, uses `HighwayHasher`, `HighwayBuildHasher` or `Key`, needs 64, 128 or 256-bit checksums, when porting Rust code that uses the `highway` crate, or when a proof has to say which number a key hashes to."
license: GPL-3.0-only
---

# highway-rattle

HighwayHash with the interface of the Rust crate `highway` 1.3.0: the hasher `HighwayHasher` with a key of four words,
results of 64, 128 and 256 bits, and the builder `HighwayBuildHasher` for maps. Its contracts are proved from a
definition, so your proofs can build on them.

Before you use it, know what it doesn't give:

- **Nothing is proved about time**, nor about how hard the hash is to attack. Tell the user so if the key is a secret
  that the time of a hash must not show.
- **The definition follows the crate's portable code.** It is tested against the crate and the reference code's first
  results, but no standard defines HighwayHash.
- **Not here:** `checkpoint`, `from_checkpoint`, `io::Write`, the trait `HighwayHash`, and the hashers that use SSE,
  AVX2, NEON or WebAssembly by name. `HighwayHasher` does the packets on vectors of four words, as the AVX2 one does. `append`, `finalize64` and the others are methods of `HighwayHasher` itself.
- This is research code that nobody has audited.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `highway-rattle`. If there is none, clone `https://github.com/jiayaoqijia/highway-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "highway_rattle")
   local_path_override(module_name = "highway_rattle", path = "../highway-rattle")
   ```

3. Add `"@highway_rattle//highway"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use highway::{HighwayBuildHasher, HighwayHasher, Key};

let key = Key([1, 2, 3, 4]);
let h: u64 = HighwayHasher::new(key).hash64(data);        // or hash128, hash256
let mut hasher = HighwayHasher::new(key);
hasher.append(name);
hasher.append(value);                                     // the same as one append of both
let both: [u64; 4] = hasher.clone().finalize256();        // finalize64, finalize128; they take the hasher
let builder = HighwayBuildHasher::new(key);               // for maps, through BuildHasher
```

## Prove with it

A contract sees a `Key` as a list of four words and a `HighwayHasher` as `specs.Hasher`, a record of `value` (the state
of 16 words) and `rest` (the bytes kept). `Rattle.highway.specs` has the words:

| Word | Meaning |
|:--|:--|
| `hash64 key message`, `hash128`, `hash256` | The hash of a byte string |
| `begin key` | A new hasher |
| `write bytes it` | A hasher after an append |
| `finalize64 it`, `finalize128`, `finalize256` | Its results |
| `write-twice key xs ys` | A lemma: two writes to a new hasher are one write of `xs ++ ys` |

| After | The fact is |
|:--|:--|
| `let mut h = HighwayHasher::new(k)` | `h ≡ begin k` |
| `h.append(b)` | `h.new ≡ write b.now h.old` |
| `h.finalize64()` | `result ≡ finalize64 h` |
| `h.hash64(b)` | `result ≡ finalize64 (write b.now h)` |

So a function has a contract such as this one, from the example:

```rattle
ghost { from Rattle.highway.specs use hash64 };

#[total]
pub fn record_sum(key: Key, name: &[u8], value: &[u8]) -> u64
    ensures { result ≡ hash64 key (name.now ++ value.now) }
{
    let mut hasher = HighwayHasher::new(key);
    hasher.append(name);
    hasher.append(value);
    hasher.finalize64()
}
```

Its proof joins the facts with `write-twice`.
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) has it, in five lines.

`std::hash::Hasher` sees a `HighwayHasher` through `specs.state`, so the standard library's contracts on maps and
hashing say what a key hashes to with `HighwayBuildHasher`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
