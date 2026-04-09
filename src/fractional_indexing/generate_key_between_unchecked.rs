use super::decrement_integer::decrement_integer;
use super::error::Error;
use super::get_integer_part::get_integer_part;
use super::increment_integer::increment_integer;
use super::midpoint::midpoint;

/// Generate one key between `a` and `b`.
/// Does NOT validate input keys — used internally by the jittered wrapper.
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
