# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Every function computes what [`highway/specs`](highway/specs) defines**, for every key and message:

- `HighwayHasher::new` starts from the state of the key, and holds no bytes.
- `append` does what `write` of the definition says: the bytes go after those that the hasher kept, each whole packet
  of 32 bytes goes through `update`, and fewer than 32 bytes stay. So a message in pieces gives the state of the whole
  message: `write-append` in [`Lemmas.antt`](highway/specs/Lemmas.antt) proves that.
- `finalize64`, `finalize128` and `finalize256` take the bytes that are left through `remainder`, then 4, 6 or 10
  permutations, and give `out64`, `out128` or `out256`. `hash64`, `hash128` and `hash256` append and then finalize.
- The packets and the permutations go through vectors of four words, and their contracts are the same `update` of
  the definition. `zippered` in [`Highway.antt`](highway/specs/Highway.antt) is the zipper merge of both pairs, and
  [`Lanes.antt`](highway/proofs/Lanes.antt) proves that the shuffle of bytes in the code gives it.
- `Default` is a hasher with the key of zeros, and `Clone` gives an equal hasher.
- The impls of `std::hash::Hasher` and `BuildHasher` give the standard library's contracts a real state: the state and
  the bytes kept as one number, and a step that is `write`. `finish` gives `finalize64` of a copy, and the hasher stays
  as it is. So a proof about a key in a map can say which number its hash is.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is the definition HighwayHash? | Tested only. It is written from the crate's portable code, and the tests compare it with the crate, with the three examples of its README and with the first four results of the reference code's tests |
| Is the hash good, or hard to attack? | No claim. HighwayHash is meant to be hard to attack when the key is secret, but nothing here proves that |
| Does the time depend on the key or the message? | Nothing is proved about time. Don't count on it being constant |
| Does it behave as the Rust crate does? | 18,140 cases give the same results. The contracts say nothing of the crate |
| `checkpoint`, `from_checkpoint`, `io::Write`, the crate's hashers for SSE, NEON and WebAssembly | Not here |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** If it copied the crate wrongly, the code would compute something else, and the proofs would
  hold. Against that, the vector test compares the code with the Rust crate.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of the language**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
