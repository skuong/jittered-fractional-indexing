use crate::error::Error;
use crate::fractional_indexing;

pub fn jittered_key_between(
    a: Option<&str>,
    b: Option<&str>,
    digits: &str,
    jitter_bits: u32,
    get_random_bit: &mut dyn FnMut() -> bool,
) -> Result<String, Error> {
    let mut low = a.map(str::to_owned);
    let mut high = b.map(str::to_owned);
    // Validate the caller's keys (as upstream does via `fractional-indexing`).
    // Every later bound is a key generated here, so the loop skips validation.
    let mut mid = fractional_indexing::generate_key_between(a, b, digits)?;

    for _ in 0..jitter_bits {
        // Always narrow the range, even when one bound is open (`None`):
        // `low < mid < high` holds by construction.
        let keep_upper_half = get_random_bit();
        if keep_upper_half {
            low = Some(mid);
        } else {
            high = Some(mid);
        }
        mid = fractional_indexing::generate_key_between_unchecked(
            low.as_deref(),
            high.as_deref(),
            digits,
        )?;
    }

    Ok(mid)
}
