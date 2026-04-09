// License: CC0 (no rights reserved).
// Port of https://github.com/rocicorp/fractional-indexing

//! # Fractional Indexing
//!
//! Fractional indexing is a technique to create an ordering that can be used for
//! realtime editing of ordered sequences. Keys are generated to sort between two
//! other keys without requiring database modifications.
//!
//! See the root crate [`jittered_fractional_indexing`](jittered_fractional_indexing)
//! for the jittered version with collision avoidance.

/// Default digit alphabet (base-62).
pub const BASE_62_DIGITS: &str =
    "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidOrderKey(String),
    A(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidOrderKey(s) => write!(f, "invalid order key: {}", s),
            Error::A(s) => write!(f, "{}", s),
        }
    }
}

impl std::error::Error for Error {}

fn get_integer_len(head: char) -> Result<usize, Error> {
    match head {
        'a'..='z' => Ok((head as usize) - ('a' as usize) + 2),
        'A'..='Z' => Ok(('Z' as usize) - (head as usize) + 2),
        _ => Err(Error::InvalidOrderKey(format!(
            "invalid order key head {:?}",
            head
        ))),
    }
}

fn validate_integer(x: &str) -> Result<(), Error> {
    let head = x
        .chars()
        .next()
        .ok_or_else(|| Error::InvalidOrderKey("empty integer part".into()))?;
    let expected_len = get_integer_len(head)?;
    if x.len() != expected_len {
        return Err(Error::InvalidOrderKey(format!(
            "invalid integer part of order key: {:?}",
            x
        )));
    }
    Ok(())
}

fn get_integer_part(key: &str) -> Result<&str, Error> {
    let head = key
        .chars()
        .next()
        .ok_or_else(|| Error::InvalidOrderKey("empty key".into()))?;
    let len = get_integer_len(head)?;
    if len > key.len() {
        return Err(Error::InvalidOrderKey(format!(
            "invalid order key {:?}",
            key
        )));
    }
    Ok(&key[..len])
}

pub fn validate_order_key(key: &str, digits: &str) -> Result<(), Error> {
    let first_digit = digits.chars().next().unwrap();
    let min_key: String = std::iter::once('A')
        .chain(std::iter::repeat_n(first_digit, 26))
        .collect();
    if key == min_key {
        return Err(Error::InvalidOrderKey(format!(
            "invalid order key: {:?}",
            key
        )));
    }
    let int_part = get_integer_part(key)?;
    validate_integer(int_part)?;
    let frac = &key[int_part.len()..];
    if frac.ends_with(first_digit) {
        return Err(Error::InvalidOrderKey(format!(
            "invalid order key: {:?}",
            key
        )));
    }
    Ok(())
}

/// `a` may be empty string, `b` is None or non-empty string.
/// `a < b` lexicographically if `b` is non-null.
/// No trailing zeros allowed.
fn midpoint(a: &str, b: Option<&str>, digits: &str) -> Result<String, Error> {
    let d: Vec<char> = digits.chars().collect();
    let zero = d[0];

    if let Some(b) = b {
        // Remove longest common prefix. Pad `a` with zeros as we go.
        let mut n = 0;
        let a_chars: Vec<char> = a.chars().collect();
        let b_chars: Vec<char> = b.chars().collect();
        while {
            let a_ch = if n < a_chars.len() { a_chars[n] } else { zero };
            a_ch == b_chars[n]
        } {
            n += 1;
        }
        if n > 0 {
            let rest = midpoint(
                &a.get(n..).unwrap_or(""),
                Some(&b[n..]),
                digits,
            )?;
            return Ok(format!("{}{}", &b[..n], rest));
        }
    }

    // First digits (or lack of digit) are different
    let digit_a: usize = if !a.is_empty() {
        a.chars()
            .next()
            .and_then(|c| d.iter().position(|&x| x == c))
            .unwrap_or(0)
    } else {
        0
    };

    let digit_b: usize = b
        .and_then(|b| b.chars().next())
        .and_then(|c| d.iter().position(|&x| x == c))
        .unwrap_or(d.len());

    if digit_b - digit_a > 1 {
        let mid = ((digit_a as f64 + digit_b as f64) * 0.5).round() as usize;
        return Ok(d[mid].to_string());
    }

    // First digits are consecutive
    if let Some(b) = b {
        if b.len() > 1 {
            return Ok(b[..1].to_string());
        }
    }

    // `b` is None or has length 1
    let a_rest = if a.len() > 1 { &a[1..] } else { "" };
    let rest = midpoint(a_rest, None, digits)?;
    Ok(format!("{}{}", d[digit_a], rest))
}

fn increment_integer(x: &str, digits: &str) -> Option<String> {
    validate_integer(x).ok()?;
    let d: Vec<char> = digits.chars().collect();
    let base = d.len();
    let chars: Vec<char> = x.chars().collect();
    let head = chars[0];
    let mut digs: Vec<char> = chars[1..].to_vec();

    let mut carry = true;
    for i in (0..digs.len()).rev() {
        if !carry {
            break;
        }
        let pos = d.iter().position(|&c| c == digs[i])? + 1;
        if pos == base {
            digs[i] = d[0];
        } else {
            digs[i] = d[pos];
            carry = false;
        }
    }

    if carry {
        if head == 'Z' {
            return Some(format!("a{}", d[0]));
        }
        if head == 'z' {
            return None;
        }
        let h = (head as u8 + 1) as char;
        if h > 'a' {
            digs.push(d[0]);
        } else {
            digs.pop();
        }
        let result: String = std::iter::once(h).chain(digs.into_iter()).collect();
        return Some(result);
    }

    let result: String = std::iter::once(head).chain(digs.into_iter()).collect();
    Some(result)
}

fn decrement_integer(x: &str, digits: &str) -> Option<String> {
    validate_integer(x).ok()?;
    let d: Vec<char> = digits.chars().collect();
    let base = d.len();
    let chars: Vec<char> = x.chars().collect();
    let head = chars[0];
    let mut digs: Vec<char> = chars[1..].to_vec();

    let mut borrow = true;
    for i in (0..digs.len()).rev() {
        if !borrow {
            break;
        }
        let pos = d.iter().position(|&c| c == digs[i])?;
        if pos == 0 {
            digs[i] = d[base - 1];
        } else {
            digs[i] = d[pos - 1];
            borrow = false;
        }
    }

    if borrow {
        if head == 'a' {
            return Some(format!("Z{}", d[base - 1]));
        }
        if head == 'A' {
            return None;
        }
        let h = (head as u8 - 1) as char;
        if h < 'Z' {
            digs.push(d[base - 1]);
        } else {
            digs.pop();
        }
        let result: String = std::iter::once(h).chain(digs.into_iter()).collect();
        return Some(result);
    }

    let result: String = std::iter::once(head).chain(digs.into_iter()).collect();
    Some(result)
}

/// Generate one key between `a` and `b`.
/// Does NOT validate input keys - used internally by jittered wrapper.
pub fn generate_key_between_unchecked(
    a: Option<&str>,
    b: Option<&str>,
    digits: &str,
) -> Result<String, Error> {
    if let (Some(a), Some(b)) = (a, b) {
        if a >= b {
            return Err(Error::A(format!("{:?} >= {:?}", a, b)));
        }
    }

    let first_digit = digits.chars().next().unwrap();

    if a.is_none() {
        if b.is_none() {
            return Ok(format!("a{}", first_digit));
        }
        let b = b.unwrap();
        let ib = get_integer_part(b)?;
        let fb = &b[ib.len()..];

        let min_key: String = std::iter::once('A')
            .chain(std::iter::repeat_n(first_digit, 26))
            .collect();
        if ib == min_key {
            let mid = midpoint("", Some(fb), digits)?;
            return Ok(format!("{}{}", ib, mid));
        }
        if ib < b {
            return Ok(ib.to_string());
        }
        let res = decrement_integer(ib, digits)
            .ok_or_else(|| Error::A("cannot decrement any more".into()))?;
        return Ok(res);
    }

    if b.is_none() {
        let a = a.unwrap();
        let ia = get_integer_part(a)?;
        let fa = &a[ia.len()..];
        if let Some(inc) = increment_integer(ia, digits) {
            return Ok(inc);
        }
        let mid = midpoint(fa, None, digits)?;
        return Ok(format!("{}{}", ia, mid));
    }

    let a = a.unwrap();
    let b = b.unwrap();
    let ia = get_integer_part(a)?;
    let fa = &a[ia.len()..];
    let ib = get_integer_part(b)?;
    let fb = &b[ib.len()..];

    if ia == ib {
        let mid = midpoint(fa, Some(fb), digits)?;
        return Ok(format!("{}{}", ia, mid));
    }

    let inc = increment_integer(ia, digits)
        .ok_or_else(|| Error::A("cannot increment any more".into()))?;
    if inc.as_str() < b {
        return Ok(inc);
    }
    let mid = midpoint(fa, None, digits)?;
    Ok(format!("{}{}", ia, mid))
}

/// Generate one key between `a` and `b`, with validation.
pub fn generate_key_between(
    a: Option<&str>,
    b: Option<&str>,
    digits: &str,
) -> Result<String, Error> {
    if let Some(a) = a {
        validate_order_key(a, digits)?;
    }
    if let Some(b) = b {
        validate_order_key(b, digits)?;
    }
    generate_key_between_unchecked(a, b, digits)
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_key_generation() {
        let first = generate_key_between(None, None, BASE_62_DIGITS).unwrap();
        let second = generate_key_between(Some(&first), None, BASE_62_DIGITS).unwrap();
        assert!(second > first);
    }

    #[test]
    fn key_between_null_lower() {
        let key = generate_key_between(None, Some("a1"), BASE_62_DIGITS).unwrap();
        assert!(key.as_str() < "a1");
    }

    #[test]
    fn key_between_null_upper() {
        let key = generate_key_between(Some("a0"), None, BASE_62_DIGITS).unwrap();
        assert!(key.as_str() > "a0");
    }

    #[test]
    fn key_between_null_both() {
        let key = generate_key_between(None, None, BASE_62_DIGITS).unwrap();
        assert!(!key.is_empty());
    }

    #[test]
    fn key_between_with_bounds() {
        let key = generate_key_between(Some("a0"), Some("a2"), BASE_62_DIGITS).unwrap();
        assert!(key.as_str() > "a0" && key.as_str() < "a2");
    }

    #[test]
    fn n_keys_ordered() {
        let keys = generate_n_keys_between(Some("a0"), Some("a2"), 3, BASE_62_DIGITS).unwrap();
        assert_eq!(keys.len(), 3);
        for i in 1..keys.len() {
            assert!(keys[i] > keys[i - 1]);
        }
    }

    #[test]
    fn n_keys_zero() {
        let keys = generate_n_keys_between(None, None, 0, BASE_62_DIGITS).unwrap();
        assert!(keys.is_empty());
    }

    #[test]
    fn validate_order_key_rejects_minimum() {
        let min_key: String = std::iter::once('A')
            .chain(std::iter::repeat_n('0', 26))
            .collect();
        let result = validate_order_key(&min_key, BASE_62_DIGITS);
        assert!(result.is_err());
    }

    #[test]
    fn validate_order_key_accepts_valid() {
        assert!(validate_order_key("a0", BASE_62_DIGITS).is_ok());
        assert!(validate_order_key("a1", BASE_62_DIGITS).is_ok());
        assert!(validate_order_key("b00", BASE_62_DIGITS).is_ok());
    }

    #[test]
    fn validate_order_key_rejects_trailing_zero() {
        assert!(validate_order_key("a00", BASE_62_DIGITS).is_err());
    }
}
