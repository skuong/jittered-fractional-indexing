use crate::error::Error;
use crate::fractional_indexing::{self, BASE_62_DIGITS};
use crate::jitter::jittered_key_between;
use crate::options::Options;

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
