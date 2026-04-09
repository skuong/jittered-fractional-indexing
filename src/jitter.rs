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
