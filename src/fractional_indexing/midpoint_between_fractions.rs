use super::error::Error;
use super::integer_part::first_digit;

/// Returns a fraction that sorts strictly between `lower` and `upper`.
///
/// * `lower` may be empty (meaning zero).
/// * `upper` of `None` means there is no upper limit.
/// * The caller guarantees `lower < upper` and that neither ends in the zero
///   digit.
pub fn midpoint_between_fractions(
    lower: &str,
    upper: Option<&str>,
    digits: &str,
) -> Result<String, Error> {
    let digit_alphabet: Vec<char> = digits.chars().collect();
    let zero_digit = first_digit(digits);
    let lower_chars: Vec<char> = lower.chars().collect();

    // Keep any shared prefix as is and find the midpoint of what follows.
    // A missing `lower` character counts as the zero digit.
    if let Some(upper) = upper {
        let upper_chars: Vec<char> = upper.chars().collect();
        let mut shared_prefix_length = 0;
        while upper_chars.get(shared_prefix_length)
            == Some(lower_chars.get(shared_prefix_length).unwrap_or(&zero_digit))
        {
            shared_prefix_length += 1;
        }
        if shared_prefix_length > 0 {
            let shared_prefix: String = upper_chars[..shared_prefix_length].iter().collect();
            let lower_rest: String = lower_chars.iter().skip(shared_prefix_length).collect();
            let upper_rest: String = upper_chars[shared_prefix_length..].iter().collect();
            let middle_of_rest =
                midpoint_between_fractions(&lower_rest, Some(&upper_rest), digits)?;
            return Ok(shared_prefix + &middle_of_rest);
        }
    }

    // The first digits now differ.
    let value_of = |digit: char| digit_alphabet.iter().position(|&each| each == digit);
    let lower_first_value = lower_chars
        .first()
        .and_then(|&digit| value_of(digit))
        .unwrap_or(0);
    let upper_first_value = upper
        .and_then(|upper| upper.chars().next())
        .and_then(value_of)
        .unwrap_or(digit_alphabet.len());

    // There is a digit strictly between them: use the middle one
    // (halves round up, like upstream's `Math.round`).
    if upper_first_value > lower_first_value + 1 {
        let middle_value = (lower_first_value + upper_first_value).div_ceil(2);
        return Ok(digit_alphabet[middle_value].to_string());
    }

    // The first digits are adjacent. If `upper` is longer than one digit, its
    // first digit alone already sorts between the two.
    if let Some(upper) = upper
        && upper.chars().count() > 1
    {
        return Ok(upper.chars().take(1).collect());
    }

    // Otherwise keep `lower`'s first digit and find a fraction above the rest
    // of `lower`.
    let lower_rest: String = lower_chars.iter().skip(1).collect();
    let above_lower_rest = midpoint_between_fractions(&lower_rest, None, digits)?;
    Ok(format!(
        "{}{}",
        digit_alphabet[lower_first_value], above_lower_rest
    ))
}
