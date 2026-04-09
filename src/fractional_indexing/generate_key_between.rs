use super::error::Error;
use super::generate_key_between_unchecked::generate_key_between_unchecked;
use super::validate::validate_order_key;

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
