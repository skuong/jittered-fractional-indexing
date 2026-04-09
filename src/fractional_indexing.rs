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
        'a'..='z' => Ok((head as usize) - ('a' as usize) + 1),
        'A'..='Z' => Ok(('Z' as usize) - (head as usize) + 26 + 1),
        _ => Err(Error::InvalidOrderKey(format!(
            "invalid order key head {:?}",
            head
        ))),
    }
}

fn validate_integer(x: &str, digits: &str) -> Result<(), Error> {
    let head = x
        .chars()
        .next()
        .ok_or_else(|| Error::InvalidOrderKey("empty integer part".into()))?;
    let expected_len = get_integer_len(head)?;
    if x.len() != expected_len {
        return Err(Error::InvalidOrderKey(format!(
            "invalid integer part {:?}",
            x
        )));
    }
    for ch in x.chars().skip(1) {
        if !digits.contains(ch) {
            return Err(Error::InvalidOrderKey(format!(
                "invalid digit {:?} in integer {:?}",
                ch, x
            )));
        }
    }
    Ok(())
}

fn get_integer_part(key: &str) -> Result<(&str, &str), Error> {
    let head = key
        .chars()
        .next()
        .ok_or_else(|| Error::InvalidOrderKey("empty key".into()))?;
    let len = get_integer_len(head)?;
    if len > key.len() {
        return Err(Error::InvalidOrderKey(format!(
            "truncated order key {:?}",
            key
        )));
    }
    Ok((&key[..len], &key[len..]))
}

pub fn validate_order_key(key: &str, digits: &str) -> Result<(), Error> {
    let first_digit = digits.chars().next().unwrap();
    let min_key: String = std::iter::once('A')
        .chain(std::iter::repeat_n(first_digit, 26))
        .collect();
    if key == min_key {
        return Err(Error::InvalidOrderKey(format!(
            "{:?} is the minimum key",
            key
        )));
    }
    let (int_part, _) = get_integer_part(key)?;
    validate_integer(int_part, digits)?;
    Ok(())
}

fn increment_integer(x: &str, digits: &str) -> Option<String> {
    validate_integer(x, digits).ok()?;
    let d: Vec<char> = digits.chars().collect();
    let base = d.len();
    let mut chars: Vec<char> = x.chars().collect();
    let n = chars.len();

    let mut carry = true;
    let mut i = n - 1;
    loop {
        if !carry {
            break;
        }
        if i == 0 {
            break;
        }
        let pos = d.iter().position(|&c| c == chars[i])?;
        if pos + 1 < base {
            chars[i] = d[pos + 1];
            carry = false;
        } else {
            chars[i] = d[0];
            if i == 1 {
                break;
            }
        }
        if i == 0 {
            break;
        }
        i -= 1;
    }

    if carry {
        let head = chars[0];
        if head == 'Z' {
            let new_head = 'a';
            let new_len = get_integer_len(new_head).ok()?;
            let result: String = std::iter::once(new_head)
                .chain(std::iter::repeat_n(d[0], new_len - 1))
                .collect();
            return Some(result);
        } else if head == 'z' {
            return None;
        }
        let new_head = (head as u8 + 1) as char;
        let new_len = get_integer_len(new_head).ok()?;
        let result: String = std::iter::once(new_head)
            .chain(std::iter::repeat_n(d[0], new_len - 1))
            .collect();
        return Some(result);
    }

    Some(chars.iter().collect())
}

fn decrement_integer(x: &str, digits: &str) -> Option<String> {
    validate_integer(x, digits).ok()?;
    let d: Vec<char> = digits.chars().collect();
    let base = d.len();
    let mut chars: Vec<char> = x.chars().collect();
    let n = chars.len();

    let mut borrow = true;
    let mut i = n - 1;
    loop {
        if !borrow {
            break;
        }
        if i == 0 {
            break;
        }
        let pos = d.iter().position(|&c| c == chars[i])?;
        if pos > 0 {
            chars[i] = d[pos - 1];
            borrow = false;
        } else {
            chars[i] = d[base - 1];
            if i == 1 {
                break;
            }
        }
        if i == 0 {
            break;
        }
        i -= 1;
    }

    if borrow {
        let head = chars[0];
        if head == 'A' {
            return None;
        } else if head == 'a' {
            let new_head = 'Z';
            let new_len = get_integer_len(new_head).ok()?;
            let result: String = std::iter::once(new_head)
                .chain(std::iter::repeat_n(d[base - 1], new_len - 1))
                .collect();
            return Some(result);
        }
        let new_head = (head as u8 - 1) as char;
        let new_len = get_integer_len(new_head).ok()?;
        let result: String = std::iter::once(new_head)
            .chain(std::iter::repeat_n(d[base - 1], new_len - 1))
            .collect();
        return Some(result);
    }

    while chars.len() > 1 && *chars.last().unwrap() == d[0] {
        chars.pop();
    }

    Some(chars.iter().collect())
}

fn midpoint(a: &str, b: Option<&str>, digits: &str) -> Result<String, Error> {
    let d: Vec<char> = digits.chars().collect();
    let base = d.len();

    if let Some(b) = b {
        let prefix_len = a
            .chars()
            .zip(b.chars())
            .take_while(|(ac, bc)| ac == bc)
            .count();
        if prefix_len > 0 {
            let prefix = &a[..prefix_len];
            let rest = midpoint(&a[prefix_len..], Some(&b[prefix_len..]), digits)?;
            return Ok(format!("{}{}", prefix, rest));
        }
    }

    let a_digit_idx = a
        .chars()
        .next()
        .and_then(|c| d.iter().position(|&x| x == c))
        .unwrap_or(0);

    let b_digit_idx: usize = b
        .and_then(|b| b.chars().next())
        .and_then(|c| d.iter().position(|&x| x == c))
        .unwrap_or(base);

    if b_digit_idx - a_digit_idx > 1 {
        let mid = (a_digit_idx + b_digit_idx) / 2;
        return Ok(d[mid].to_string());
    }

    if let Some(b) = b
        && b.len() > 1
    {
        return Ok(b[..1].to_string());
    }

    if b.is_none() && a == d[0].to_string() {
        let mid = (a_digit_idx + base) / 4;
        if mid < base {
            return Ok(d[mid].to_string());
        }
    }

    let a_rest = if a.len() > 1 { &a[1..] } else { "" };
    let rest = midpoint(a_rest, None, digits)?;
    Ok(format!("{}{}", d[a_digit_idx], rest))
}

/// Generate one key between `a` and `b`.
/// Does NOT validate input keys - used internally by jittered wrapper.
pub fn generate_key_between_unchecked(
    a: Option<&str>,
    b: Option<&str>,
    digits: &str,
) -> Result<String, Error> {
    if let (Some(a), Some(b)) = (a, b)
        && a >= b
    {
        return Err(Error::A(format!("a ({:?}) >= b ({:?})", a, b)));
    }

    match (a, b) {
        (None, None) => {
            let d: Vec<char> = digits.chars().collect();
            Ok(format!("a{}", d[0]))
        }
        (None, Some(b)) => {
            let (b_int, b_frac) = get_integer_part(b)?;
            if let Some(dec) = decrement_integer(b_int, digits) {
                return Ok(dec);
            }
            if b_frac.is_empty() {
                return Err(Error::A("cannot go below minimum key".into()));
            }
            let mid = midpoint("", Some(b_frac), digits)?;
            Ok(format!("{}{}", b_int, mid))
        }
        (Some(a), None) => {
            let (a_int, a_frac) = get_integer_part(a)?;
            if let Some(inc) = increment_integer(a_int, digits) {
                return Ok(inc);
            }
            let mid = midpoint(a_frac, None, digits)?;
            Ok(format!("{}{}", a_int, mid))
        }
        (Some(a), Some(b)) => {
            let (a_int, a_frac) = get_integer_part(a)?;
            let (b_int, b_frac) = get_integer_part(b)?;
            if a_int == b_int {
                let mid = midpoint(a_frac, Some(b_frac), digits)?;
                let result = format!("{}{}", a_int, mid);
                if result.as_str() > a && result.as_str() < b {
                    return Ok(result);
                }
                if let Some(inc) = increment_integer(a_int, digits)
                    && inc.as_str() < b
                {
                    let mid2 = midpoint("", None, digits)?;
                    return Ok(format!("{}{}", inc, mid2));
                }
                return Ok(result);
            }
            if let Some(inc) = increment_integer(a_int, digits)
                && (inc.as_str() < b_int || (inc == b_int && b_frac.is_empty()))
            {
                return Ok(inc);
            }
            let mid = midpoint(a_frac, None, digits)?;
            Ok(format!("{}{}", a_int, mid))
        }
    }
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
        assert!(validate_order_key("b0", BASE_62_DIGITS).is_ok());
    }
}
