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

mod fractional_indexing;

pub use fractional_indexing::BASE_62_DIGITS;

/// Default number of jitter bits (matches the TS default of 30).
pub const DEFAULT_JITTER_BITS: u32 = 30;

static RNG: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x9e3779b97f4a7c15);

fn default_random_bit() -> bool {
    let mut x = RNG.load(std::sync::atomic::Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    RNG.store(x, std::sync::atomic::Ordering::Relaxed);
    x & 1 == 1
}

/// Configuration options — mirrors the `opts` parameter of the TypeScript API.
///
/// All fields are optional; the defaults match the TypeScript defaults.
pub struct Options<F: FnMut() -> bool = fn() -> bool> {
    /// Digit alphabet. Defaults to [`BASE_62_DIGITS`].
    pub digits: Option<String>,
    /// Bits of jitter per key. Defaults to [`DEFAULT_JITTER_BITS`] (30).
    pub jitter_bits: u32,
    /// Random bit source. Must return `true`/`false` with equal probability.
    /// Defaults to an Xorshift64 PRNG. For cryptographic use, supply
    /// `crypto::getRandomValues`-backed logic here.
    pub get_random_bit: F,
}

impl Default for Options<fn() -> bool> {
    fn default() -> Self {
        Options {
            digits: None,
            jitter_bits: DEFAULT_JITTER_BITS,
            get_random_bit: default_random_bit,
        }
    }
}

/// Errors returned by this crate.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidKey(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidKey(s) => write!(f, "invalid key: {}", s),
        }
    }
}

impl std::error::Error for Error {}

impl From<fractional_indexing::Error> for Error {
    fn from(e: fractional_indexing::Error) -> Self {
        Error::InvalidKey(e.to_string())
    }
}

fn jittered_key_between(
    a: Option<&str>,
    b: Option<&str>,
    digits: &str,
    jitter_bits: u32,
    get_random_bit: &mut dyn FnMut() -> bool,
) -> Result<String, Error> {
    let mut low = a.map(str::to_owned);
    let mut high = b.map(str::to_owned);
    let mut mid = fractional_indexing::generate_key_between_unchecked(
        low.as_deref(),
        high.as_deref(),
        digits,
    )?;

    for _ in 0..jitter_bits {
        let bit = get_random_bit();
        let (new_low, new_high) = if bit {
            (Some(mid.clone()), high.clone())
        } else {
            (low.clone(), Some(mid.clone()))
        };
        if let (Some(l), Some(h)) = (&new_low, &new_high)
            && l < h
        {
            low = new_low;
            high = new_high;
        }
        mid = fractional_indexing::generate_key_between_unchecked(
            low.as_deref(),
            high.as_deref(),
            digits,
        )?;
    }

    Ok(mid)
}

/// Generate a single key between `a` and `b`, with random jitter.
///
/// Mirrors `generateKeyBetween` from the TypeScript package.
///
/// # Arguments
///
/// * `a` – lower bound (exclusive). `None` means no lower bound.
/// * `b` – upper bound (exclusive). `None` means no upper bound.
/// * `opts` – see [`Options`].
///
/// # Examples
///
/// ```rust
/// use jittered_fractional_indexing::{generate_key_between, Options};
///
/// let first = generate_key_between(None, None, Options::default()).unwrap();
/// let second = generate_key_between(Some(&first), None, Options::default()).unwrap();
/// let zeroth = generate_key_between(None, Some(&first), Options::default()).unwrap();
/// assert!(zeroth < first && first < second);
/// ```
pub fn generate_key_between<F: FnMut() -> bool>(
    a: Option<&str>,
    b: Option<&str>,
    mut opts: Options<F>,
) -> Result<String, Error> {
    let digits = opts.digits.as_deref().unwrap_or(BASE_62_DIGITS);
    jittered_key_between(a, b, digits, opts.jitter_bits, &mut opts.get_random_bit)
}

/// Generate `n` keys between `a` and `b`, all distinct and in sorted order,
/// each with random jitter.
///
/// Mirrors `generateNKeysBetween` from the TypeScript package.
///
/// Prefer this over calling [`generate_key_between`] in a loop when inserting
/// multiple items at the same position — it spaces the keys more evenly and
/// produces shorter strings.
///
/// # Examples
///
/// ```rust
/// use jittered_fractional_indexing::{generate_n_keys_between, Options};
///
/// let keys = generate_n_keys_between(None, None, 3, Options::default()).unwrap();
/// assert_eq!(keys.len(), 3);
/// for i in 1..keys.len() {
///     assert!(keys[i] > keys[i - 1]);
/// }
/// ```
pub fn generate_n_keys_between<F: FnMut() -> bool>(
    a: Option<&str>,
    b: Option<&str>,
    n: usize,
    mut opts: Options<F>,
) -> Result<Vec<String>, Error> {
    if n == 0 {
        return Ok(vec![]);
    }

    let digits = opts.digits.as_deref().unwrap_or(BASE_62_DIGITS);

    if opts.jitter_bits == 0 {
        return Ok(fractional_indexing::generate_n_keys_between(
            a, b, n, digits,
        )?);
    }

    let fences = fractional_indexing::generate_n_keys_between(a, b, n + 1, digits)?;

    let mut result = Vec::with_capacity(n);
    for i in 0..n {
        let key = jittered_key_between(
            Some(&fences[i]),
            Some(&fences[i + 1]),
            digits,
            opts.jitter_bits,
            &mut opts.get_random_bit,
        )?;
        result.push(key);
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn zero_jitter() -> Options<fn() -> bool> {
        Options {
            jitter_bits: 0,
            ..Options::default()
        }
    }

    fn jitter(bits: u32) -> Options<fn() -> bool> {
        Options {
            jitter_bits: bits,
            ..Options::default()
        }
    }

    #[test]
    fn jitter_bits_zero_accepted() {
        generate_key_between(Some("a0"), Some("a1"), zero_jitter()).unwrap();
    }

    #[test]
    fn jitter_bits_positive_accepted() {
        generate_key_between(Some("a0"), Some("a1"), jitter(5)).unwrap();
    }

    #[test]
    fn key_between_basic() {
        let key = generate_key_between(Some("a0"), Some("a1"), jitter(5)).unwrap();
        assert!(key.as_str() > "a0");
        assert!(key.as_str() < "a1");
    }

    #[test]
    fn key_between_null_lower() {
        let k = generate_key_between(None, Some("a1"), jitter(5)).unwrap();
        assert!(k.as_str() < "a1");
    }

    #[test]
    fn key_between_null_upper() {
        let k = generate_key_between(Some("a0"), None, jitter(5)).unwrap();
        assert!(k.as_str() > "a0");
    }

    #[test]
    fn key_between_null_both() {
        let k = generate_key_between(None, None, jitter(5)).unwrap();
        assert!(!k.is_empty());
    }

    #[test]
    fn key_between_zero_jitter_is_deterministic() {
        let k1 = generate_key_between(Some("a0"), Some("a1"), zero_jitter()).unwrap();
        let k2 = generate_key_between(Some("a0"), Some("a1"), zero_jitter()).unwrap();
        assert_eq!(k1, k2);
    }

    #[test]
    fn key_between_30_bit_jitter_differs() {
        let k1 = generate_key_between(Some("a0"), Some("a1"), jitter(30)).unwrap();
        let k2 = generate_key_between(Some("a0"), Some("a1"), jitter(30)).unwrap();
        assert_ne!(k1, k2);
    }

    #[test]
    fn key_between_calls_get_random_bit_jitter_bits_times() {
        let mut calls = 0usize;
        let opts = Options {
            jitter_bits: 3,
            digits: None,
            get_random_bit: || {
                calls += 1;
                true
            },
        };
        generate_key_between(Some("a0"), Some("a1"), opts).unwrap();
        assert_eq!(calls, 3);
    }

    #[test]
    fn key_between_custom_digits() {
        let opts = Options {
            jitter_bits: 1,
            digits: Some("0123456789".into()),
            get_random_bit: default_random_bit,
        };
        let k = generate_key_between(Some("a0"), Some("a1"), opts).unwrap();
        assert!(k.as_str() > "a0");
        assert!(k.as_str() < "a1");
    }

    #[test]
    fn key_between_deterministic_rng_reproduces() {
        let make = || {
            let mut toggle = false;
            Options {
                jitter_bits: 5,
                digits: None,
                get_random_bit: move || {
                    toggle = !toggle;
                    toggle
                },
            }
        };
        let k1 = generate_key_between(Some("a0"), Some("a1"), make()).unwrap();
        let k2 = generate_key_between(Some("a0"), Some("a1"), make()).unwrap();
        assert_eq!(k1, k2);
    }

    #[test]
    fn key_between_10_bit_jitter_produces_variety() {
        let keys: HashSet<String> = (0..10)
            .map(|_| generate_key_between(Some("a0"), Some("a1"), jitter(10)).unwrap())
            .collect();
        assert!(keys.len() > 1);
    }

    #[test]
    fn key_between_large_jitter_bits() {
        let k = generate_key_between(Some("a0"), Some("a1"), jitter(100)).unwrap();
        assert!(k.as_str() > "a0");
        assert!(k.as_str() < "a1");
    }

    #[test]
    fn n_keys_count_and_range() {
        let keys = generate_n_keys_between(Some("a0"), Some("a1"), 5, jitter(5)).unwrap();
        assert_eq!(keys.len(), 5);
        for k in &keys {
            assert!(k.as_str() > "a0");
            assert!(k.as_str() < "a1");
        }
    }

    #[test]
    fn n_keys_sorted_order() {
        let keys = generate_n_keys_between(Some("a0"), Some("a1"), 5, zero_jitter()).unwrap();
        for i in 1..keys.len() {
            assert!(keys[i] > keys[i - 1], "out of order at index {}", i);
        }
    }

    #[test]
    fn n_keys_null_bounds() {
        assert_eq!(
            generate_n_keys_between(None, Some("a1"), 3, jitter(5))
                .unwrap()
                .len(),
            3
        );
        assert_eq!(
            generate_n_keys_between(Some("a0"), None, 3, jitter(5))
                .unwrap()
                .len(),
            3
        );
        assert_eq!(
            generate_n_keys_between(None, None, 3, jitter(5))
                .unwrap()
                .len(),
            3
        );
    }

    #[test]
    fn n_keys_zero_jitter_deterministic() {
        let k1 = generate_n_keys_between(Some("a0"), Some("a1"), 3, zero_jitter()).unwrap();
        let k2 = generate_n_keys_between(Some("a0"), Some("a1"), 3, zero_jitter()).unwrap();
        assert_eq!(k1, k2);
    }

    #[test]
    fn n_keys_zero_returns_empty() {
        let k = generate_n_keys_between(Some("a0"), Some("a1"), 0, jitter(5)).unwrap();
        assert!(k.is_empty());
    }

    #[test]
    fn n_keys_one() {
        let k = generate_n_keys_between(Some("a0"), Some("a1"), 1, jitter(5)).unwrap();
        assert_eq!(k.len(), 1);
        assert!(k[0].as_str() > "a0");
        assert!(k[0].as_str() < "a1");
    }

    #[test]
    fn n_keys_unique_with_jitter() {
        let keys = generate_n_keys_between(Some("a0"), Some("a1"), 10, jitter(20)).unwrap();
        let unique: HashSet<_> = keys.iter().collect();
        assert_eq!(unique.len(), keys.len());
    }

    #[test]
    fn n_keys_30_bit_two_batches_no_intersection() {
        let s1: HashSet<_> = generate_n_keys_between(Some("a0"), Some("a1"), 3, jitter(30))
            .unwrap()
            .into_iter()
            .collect();
        let s2: HashSet<_> = generate_n_keys_between(Some("a0"), Some("a1"), 3, jitter(30))
            .unwrap()
            .into_iter()
            .collect();
        assert!(s1.is_disjoint(&s2));
    }

    #[test]
    fn n_keys_large_n_ordered() {
        let keys = generate_n_keys_between(Some("a0"), Some("a1"), 100, jitter(1)).unwrap();
        assert_eq!(keys.len(), 100);
        for i in 1..keys.len() {
            assert!(keys[i] > keys[i - 1]);
        }
    }

    #[test]
    fn n_keys_sorted_with_jitter() {
        let keys = generate_n_keys_between(Some("a0"), Some("a1"), 5, jitter(5)).unwrap();
        for i in 1..keys.len() {
            assert!(keys[i] > keys[i - 1]);
        }
    }

    #[test]
    fn deep_keys_stay_short() {
        let mut high = generate_key_between(Some("a0"), Some("a1"), jitter(30)).unwrap();
        for _ in 0..49 {
            high = generate_key_between(Some("a0"), Some(&high), jitter(30)).unwrap();
        }
        assert!(high.len() <= 30, "key grew unexpectedly long: {}", high);
    }
}
