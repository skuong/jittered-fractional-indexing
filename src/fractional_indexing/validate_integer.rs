use super::error::Error;
use super::get_integer_len::get_integer_len;

pub fn validate_integer(x: &str) -> Result<(), Error> {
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
