// License: CC0 (no rights reserved).
// Rust port of https://github.com/nathanhleung/jittered-fractional-indexing
//
// The jittered implementation wraps the `fractional-indexing` crate
// (rocicorp/fractional-indexing). The base logic has been extracted into the
// `fractional_indexing` module for reusability.

//! # Jittered Fractional Indexing
//!
//! Fractional indexing with random jitter for collision avoidance. Rust port
//! of [`nathanhleung/jittered-fractional-indexing`](https://github.com/nathanhleung/jittered-fractional-indexing).
//!
//! ## Quick start
//!
//! ```rust
//! use jittered_fractional_indexing::{generate_key_between, generate_n_keys_between, Options};
//!
//! // Generate a key with no bounds
//! let key = generate_key_between(None, None, Options::default()).unwrap();
//! assert!(!key.is_empty());
//!
//! // Generate keys relative to an existing key
//! let first = generate_key_between(None, None, Options::default()).unwrap();
//! let second = generate_key_between(Some(&first), None, Options::default()).unwrap();
//! assert!(second > first);
//!
//! let zeroth = generate_key_between(None, Some(&first), Options::default()).unwrap();
//! assert!(zeroth < first);
//!
//! // Generate multiple keys at once
//! let keys = generate_n_keys_between(None, None, 3, Options::default()).unwrap();
//! assert_eq!(keys.len(), 3);
//! assert!(keys[0] < keys[1] && keys[1] < keys[2]);
//! ```
//!
//! ## Jitter
//!
//! With `jitter_bits = 30` (default) and `k = 10_000` concurrent insertions
//! at the same `(a, b)`, the birthday-bound collision probability is ~4.5%.
//! Reduce it by increasing `jitter_bits`, or supply a cryptographic RNG via
//! [`Options::get_random_bit`].

mod default_random_bit;
mod error;
mod fractional_indexing;
mod generate_keys;
mod jittered_key_between;
mod options;

pub use default_random_bit::default_random_bit;
pub use error::Error;
pub use fractional_indexing::{BASE_62_DIGITS, validate_order_key};
pub use generate_keys::{generate_key_between, generate_n_keys_between};
pub use options::{DEFAULT_JITTER_BITS, Options};
