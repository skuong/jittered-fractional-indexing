use super::error::Error;
use super::integer_part::integer_part_length;

/// Checks that `integer_part` has exactly as many characters as its head says.
pub fn validate_integer_part(integer_part: &str) -> Result<(), Error> {
    let head = integer_part
        .chars()
        .next()
        .ok_or_else(|| Error::InvalidOrderKey("integer part is empty".into()))?;
    if integer_part.chars().count() != integer_part_length(head)? {
        return Err(Error::InvalidOrderKey(format!(
            "integer part {integer_part:?} has the wrong length"
        )));
    }
    Ok(())
}
