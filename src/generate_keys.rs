use crate::error::Error;
use crate::fractional_indexing::{self, BASE_62_DIGITS};
use crate::jittered_key_between::generate_jittered_key_between;
use crate::options::Options;

/// Generate a single key between `lower_bound` and `upper_bound`, with random
/// jitter.
///
/// Mirrors `generateKeyBetween` from the TypeScript package.
///
/// # Arguments
///
/// * `lower_bound` – the new key sorts after this one. `None` means no lower
///   bound.
/// * `upper_bound` – the new key sorts before this one. `None` means no upper
///   bound.
/// * `options` – see [`Options`].
///
/// # Errors
///
/// Returns [`Error::InvalidKey`] if a bound is not a valid order key, or if
/// `lower_bound` is not below `upper_bound`.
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
pub fn generate_key_between<RandomBitSource: FnMut() -> bool>(
    lower_bound: Option<&str>,
    upper_bound: Option<&str>,
    mut options: Options<RandomBitSource>,
) -> Result<String, Error> {
    let digits = options.digits.as_deref().unwrap_or(BASE_62_DIGITS);
    generate_jittered_key_between(
        lower_bound,
        upper_bound,
        digits,
        options.jitter_bits,
        &mut options.get_random_bit,
    )
}

/// Generate `count` keys between `lower_bound` and `upper_bound`, all distinct
/// and in ascending order, each with random jitter.
///
/// Mirrors `generateNKeysBetween` from the TypeScript package.
///
/// Prefer this over calling [`generate_key_between`] in a loop when inserting
/// multiple items at the same position — it spaces the keys more evenly and
/// produces shorter strings.
///
/// # Errors
///
/// Same as [`generate_key_between`].
///
/// # Examples
///
/// ```rust
/// use jittered_fractional_indexing::{generate_n_keys_between, Options};
///
/// let keys = generate_n_keys_between(None, None, 3, Options::default()).unwrap();
/// assert_eq!(keys.len(), 3);
/// assert!(keys.is_sorted());
/// ```
pub fn generate_n_keys_between<RandomBitSource: FnMut() -> bool>(
    lower_bound: Option<&str>,
    upper_bound: Option<&str>,
    count: usize,
    mut options: Options<RandomBitSource>,
) -> Result<Vec<String>, Error> {
    if count == 0 {
        return Ok(vec![]);
    }

    let digits = options.digits.as_deref().unwrap_or(BASE_62_DIGITS);

    if options.jitter_bits == 0 {
        return Ok(fractional_indexing::generate_n_keys_between(
            lower_bound,
            upper_bound,
            count,
            digits,
        )?);
    }

    // `count + 1` evenly spaced keys leave `count` gaps; put one jittered key
    // in each gap.
    let gap_edges =
        fractional_indexing::generate_n_keys_between(lower_bound, upper_bound, count + 1, digits)?;

    gap_edges
        .windows(2)
        .map(|gap| {
            generate_jittered_key_between(
                Some(&gap[0]),
                Some(&gap[1]),
                digits,
                options.jitter_bits,
                &mut options.get_random_bit,
            )
        })
        .collect()
}
