# nanoid-guru

**NanoID-style compact ID generation for Rust** — URL-safe and custom alphabets, configurable sizes, deterministic xorshift PRNG for reproducible IDs. Zero dependencies.

## Install

```toml
[dependencies]
nanoid-guru = "0.1"
```

## Generate

```rust,ignore
use nanoid_guru::{nanoid, nanoid_with, Xorshift};

let id = nanoid();
let reproducible = nanoid_with(10, nanoid_guru::ALPHABET, &mut Xorshift::seeded(42));
```

## What is covered

- Standard 21-char URL-safe NanoID; custom sizes and alphabets.
- Deterministic xorshift64* PRNG with seeded reproducibility and rejection-free modulo.
- Bit-mask computation covering any alphabet size.
