use super::error::Error;
use super::get_integer_len::get_integer_len;

pub fn get_integer_part(key: &str) -> Result<&str, Error> {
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
