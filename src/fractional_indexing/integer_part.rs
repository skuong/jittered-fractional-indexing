use super::error::Error;

/// Number of characters (head included) in an integer part that starts with
/// `head`: "a" → 2, "b" → 3, … and "Z" → 2, "Y" → 3, …
pub fn integer_part_length(head: char) -> Result<usize, Error> {
    match head {
        'a'..='z' => Ok((head as usize) - ('a' as usize) + 2),
        'A'..='Z' => Ok(('Z' as usize) - (head as usize) + 2),
        _ => Err(Error::InvalidOrderKey(format!(
            "{head:?} is not a valid integer head"
        ))),
    }
}

/// Splits an order key into its integer part and its fraction part.
pub fn split_into_integer_and_fraction(key: &str) -> Result<(&str, &str), Error> {
    let head = key
        .chars()
        .next()
        .ok_or_else(|| Error::InvalidOrderKey("key is empty".into()))?;
    let integer_length_in_chars = integer_part_length(head)?;

    let fraction_start = match key.char_indices().nth(integer_length_in_chars) {
        Some((byte_offset, _)) => byte_offset,
        None if key.chars().count() == integer_length_in_chars => key.len(),
        None => {
            return Err(Error::InvalidOrderKey(format!(
                "{key:?} is shorter than its integer part"
            )));
        }
    };
    Ok(key.split_at(fraction_start))
}

/// The smallest integer part, "A" followed by 26 zero digits. Upstream
/// reserves it, so it can never be used as a key on its own.
pub fn smallest_integer_part(digits: &str) -> String {
    let zero_digit = first_digit(digits);
    std::iter::once('A')
        .chain(std::iter::repeat_n(zero_digit, 26))
        .collect()
}

/// The zero digit of the alphabet.
pub fn first_digit(digits: &str) -> char {
    digits.chars().next().expect("digit alphabet is empty")
}

/// The largest digit of the alphabet.
pub fn last_digit(digits: &str) -> char {
    digits.chars().last().expect("digit alphabet is empty")
}
