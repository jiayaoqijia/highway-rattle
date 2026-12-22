# Security

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

**Nothing is proved about time.** HighwayHash takes a secret key, but whether this code takes the same time for every
key and message isn't proved or measured. Don't use it where the time of a hash could tell an attacker something. The
proofs also say nothing about how hard the hash is to attack.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/highway-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the key, the bytes or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside a slice.
- A result that breaks a function's contract, or a number that the Rust crate doesn't give.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- Differences in time between keys or messages.
- A program can end because it has no stack or heap left.

[RustSec](https://rustsec.org) lists no advisory for the Rust crate `highway` (looked up on 2026-12-23).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
