# Jittered fractional indexing

[![Crates.io](https://img.shields.io/crates/v/jittered-fractional-indexing.svg)](https://crates.io/crates/jittered-fractional-indexing)

Rust port of [`nathanhleung/jittered-fractional-indexing`](https://github.com/nathanhleung/jittered-fractional-indexing).

Fractional indexing with random jitter for collision avoidance. Extends
[`rocicorp/fractional-indexing`](https://github.com/rocicorp/fractional-indexing)
(bundled, since no Rust crate exists yet) with the same binary-splitting
jitter strategy as the TypeScript original.

## Usage

```toml
[dependencies]
jittered-fractional-indexing = "0.1.1"
```

```rust
use jittered_fractional_indexing::{generate_key_between, generate_n_keys_between, Options};

// Insert after last item
let first  = generate_key_between(None, None, Options::default()).unwrap();
let second = generate_key_between(Some(&first), None, Options::default()).unwrap();

// Insert before first item
let zeroth = generate_key_between(None, Some(&first), Options::default()).unwrap();
assert!(zeroth < first);

// Insert between first and second
let mid = generate_key_between(Some(&first), Some(&second), Options::default()).unwrap();
assert!(mid > first && mid < second);

// Insert multiple keys at once (more efficient + shorter keys)
let keys = generate_n_keys_between(None, None, 3, Options::default()).unwrap();
assert_eq!(keys.len(), 3);
for i in 1..keys.len() { assert!(keys[i] > keys[i-1]); }
```

## API

### `generate_key_between`

```rust
pub fn generate_key_between<RandomBitSource: FnMut() -> bool>(
    lower_bound: Option<&str>, // None = no lower bound
    upper_bound: Option<&str>, // None = no upper bound
    options: Options<RandomBitSource>,
) -> Result<String, Error>
```

### `generate_n_keys_between`

```rust
pub fn generate_n_keys_between<RandomBitSource: FnMut() -> bool>(
    lower_bound: Option<&str>,
    upper_bound: Option<&str>,
    count: usize,
    options: Options<RandomBitSource>,
) -> Result<Vec<String>, Error>
```

### `Options`

| Field | Type | Default | Description |
|---|---|---|---|
| `digits` | `Option<String>` | `BASE_62_DIGITS` | Character alphabet |
| `jitter_bits` | `u32` | `30` | Bits of entropy per key |
| `get_random_bit` | `FnMut() -> bool` | SplitMix64, randomly seeded | Random bit source |

### Cryptographic randomness

```rust
use jittered_fractional_indexing::{generate_key_between, Options};

let key = generate_key_between(
    Some("a0"),
    Some("a2"),
    Options {
        get_random_bit: || {
            let mut buf = [0u8; 1];
            getrandom::getrandom(&mut buf).unwrap();
            buf[0] & 1 == 1
        },
        ..Options::default()
    },
).unwrap();
```

## Jitter probability

With `k` keys and `b` bits of jitter, the birthday-bound collision probability is:

```
1 - (2^b)! / ((2^b - k)! * (2^b)^k)
```

At `b = 30`, `k = 10_000`: ~4.5% chance of collision at the same `(a, b)`.

## License

CC0 — no rights reserved.
