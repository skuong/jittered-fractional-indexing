use super::error::Error;

pub fn get_integer_len(head: char) -> Result<usize, Error> {
    match head {
        'a'..='z' => Ok((head as usize) - ('a' as usize) + 2),
        'A'..='Z' => Ok(('Z' as usize) - (head as usize) + 2),
        _ => Err(Error::InvalidOrderKey(format!(
            "invalid order key head {:?}",
            head
        ))),
    }
}
