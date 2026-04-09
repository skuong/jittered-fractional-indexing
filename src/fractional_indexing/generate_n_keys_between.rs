use super::error::Error;
use super::generate_key_between::generate_key_between;

/// Generate `n` keys between `a` and `b`, in sorted order.
pub fn generate_n_keys_between(
    a: Option<&str>,
    b: Option<&str>,
    n: usize,
    digits: &str,
) -> Result<Vec<String>, Error> {
    if n == 0 {
        return Ok(vec![]);
    }
    if n == 1 {
        return Ok(vec![generate_key_between(a, b, digits)?]);
    }
    if b.is_none() {
        let mut result = Vec::with_capacity(n);
        let mut c = generate_key_between(a, b, digits)?;
        result.push(c.clone());
        for _ in 0..n - 1 {
            c = generate_key_between(Some(&c), b, digits)?;
            result.push(c.clone());
        }
        return Ok(result);
    }
    if a.is_none() {
        let mut result = Vec::with_capacity(n);
        let mut c = generate_key_between(a, b, digits)?;
        result.push(c.clone());
        for _ in 0..n - 1 {
            c = generate_key_between(a, Some(&c), digits)?;
            result.push(c.clone());
        }
        result.reverse();
        return Ok(result);
    }
    let mid = n / 2;
    let mid_key = generate_key_between(a, b, digits)?;
    let mut left = generate_n_keys_between(a, Some(&mid_key), mid, digits)?;
    let right = generate_n_keys_between(Some(&mid_key), b, n - mid - 1, digits)?;
    left.push(mid_key);
    left.extend(right);
    Ok(left)
}
