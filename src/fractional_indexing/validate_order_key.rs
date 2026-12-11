use super::error::Error;
use super::integer_part::{first_digit, smallest_integer_part, split_into_integer_and_fraction};
use super::validate_integer_part::validate_integer_part;

/// Checks that `key` is a well-formed order key for the `digits` alphabet.
pub fn validate_order_key(key: &str, digits: &str) -> Result<(), Error> {
    if key == smallest_integer_part(digits) {
        return Err(Error::InvalidOrderKey(format!(
            "{key:?} is reserved as the smallest integer part"
        )));
    }

    let (integer_part, fraction_part) = split_into_integer_and_fraction(key)?;
    validate_integer_part(integer_part)?;

    let fraction_ends_in_zero = fraction_part.ends_with(first_digit(digits));
    if fraction_ends_in_zero {
        return Err(Error::InvalidOrderKey(format!(
            "{key:?} ends with a trailing zero digit"
        )));
    }
    Ok(())
}
