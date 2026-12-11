use super::error::Error;
use super::generate_key_between::generate_key_between;

/// Generates `count` keys between `lower_bound` and `upper_bound`, in
/// ascending order.
pub fn generate_n_keys_between(
    lower_bound: Option<&str>,
    upper_bound: Option<&str>,
    count: usize,
    digits: &str,
) -> Result<Vec<String>, Error> {
    match (count, lower_bound, upper_bound) {
        (0, _, _) => Ok(vec![]),
        (1, _, _) => Ok(vec![generate_key_between(
            lower_bound,
            upper_bound,
            digits,
        )?]),
        (_, _, None) => keys_counting_upwards(lower_bound, count, digits),
        (_, None, Some(upper)) => keys_counting_downwards(upper, count, digits),
        (_, Some(_), Some(_)) => keys_by_splitting_in_half(lower_bound, upper_bound, count, digits),
    }
}

/// Each key is the next one above the previous, starting above `lower_bound`.
fn keys_counting_upwards(
    lower_bound: Option<&str>,
    count: usize,
    digits: &str,
) -> Result<Vec<String>, Error> {
    let mut keys = Vec::with_capacity(count);
    let mut previous_key = generate_key_between(lower_bound, None, digits)?;
    keys.push(previous_key.clone());
    for _ in 1..count {
        previous_key = generate_key_between(Some(&previous_key), None, digits)?;
        keys.push(previous_key.clone());
    }
    Ok(keys)
}

/// Each key is the next one below the previous, starting below `upper_bound`;
/// the result is then put back in ascending order.
fn keys_counting_downwards(
    upper_bound: &str,
    count: usize,
    digits: &str,
) -> Result<Vec<String>, Error> {
    let mut keys = Vec::with_capacity(count);
    let mut previous_key = generate_key_between(None, Some(upper_bound), digits)?;
    keys.push(previous_key.clone());
    for _ in 1..count {
        previous_key = generate_key_between(None, Some(&previous_key), digits)?;
        keys.push(previous_key.clone());
    }
    keys.reverse();
    Ok(keys)
}

/// Picks the middle key, then fills each half recursively, which keeps the
/// keys evenly spread and short.
fn keys_by_splitting_in_half(
    lower_bound: Option<&str>,
    upper_bound: Option<&str>,
    count: usize,
    digits: &str,
) -> Result<Vec<String>, Error> {
    let count_below_middle = count / 2;
    let count_above_middle = count - count_below_middle - 1;
    let middle_key = generate_key_between(lower_bound, upper_bound, digits)?;

    let mut keys =
        generate_n_keys_between(lower_bound, Some(&middle_key), count_below_middle, digits)?;
    let keys_above_middle =
        generate_n_keys_between(Some(&middle_key), upper_bound, count_above_middle, digits)?;
    keys.push(middle_key);
    keys.extend(keys_above_middle);
    Ok(keys)
}
