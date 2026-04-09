use super::error::Error;
use super::get_integer_part::get_integer_part;
use super::validate_integer::validate_integer;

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
