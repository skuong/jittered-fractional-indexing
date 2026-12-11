use crate::error::Error;
use crate::fractional_indexing;

/// Generates one key between `lower_bound` and `upper_bound` with
/// `jitter_bits` bits of randomness.
///
/// It starts from the plain midpoint, then halves the range once per jitter
/// bit, keeping either the lower or the upper half at random, and returns the
/// midpoint of the final range. Two callers with the same bounds therefore
/// land on different keys unless they draw the same random bits.
pub fn generate_jittered_key_between(
    lower_bound: Option<&str>,
    upper_bound: Option<&str>,
    digits: &str,
    jitter_bits: u32,
    random_bit_source: &mut dyn FnMut() -> bool,
) -> Result<String, Error> {
    // This first call validates the caller's keys. Every later bound is a key
    // generated here, so the loop can skip validation.
    let mut midpoint = fractional_indexing::generate_key_between(lower_bound, upper_bound, digits)?;
    let mut current_lower = lower_bound.map(str::to_owned);
    let mut current_upper = upper_bound.map(str::to_owned);

    for _ in 0..jitter_bits {
        let keep_upper_half = random_bit_source();
        if keep_upper_half {
            current_lower = Some(midpoint);
        } else {
            current_upper = Some(midpoint);
        }
        midpoint = fractional_indexing::generate_key_between_unchecked(
            current_lower.as_deref(),
            current_upper.as_deref(),
            digits,
        )?;
    }

    Ok(midpoint)
}
