use super::integer_part::{first_digit, last_digit};
use super::validate_integer_part::validate_integer_part;

/// Returns the integer part that comes right after `integer_part`, or `None`
/// if `integer_part` is already the largest one.
pub fn increment_integer_part(integer_part: &str, digits: &str) -> Option<String> {
    validate_integer_part(integer_part).ok()?;
    let digit_alphabet: Vec<char> = digits.chars().collect();
    let mut characters = integer_part.chars();
    let head = characters.next()?;
    let mut integer_digits: Vec<char> = characters.collect();

    // Add one to the last digit, carrying leftwards like ordinary addition.
    let mut carry = true;
    for digit in integer_digits.iter_mut().rev() {
        let current_value = digit_alphabet.iter().position(|&each| each == *digit)?;
        if *digit == last_digit(digits) {
            *digit = first_digit(digits);
        } else {
            *digit = digit_alphabet[current_value + 1];
            carry = false;
            break;
        }
    }

    if !carry {
        return Some(std::iter::once(head).chain(integer_digits).collect());
    }

    // Every digit rolled over, so move to the next head.
    match head {
        'Z' => Some(format!("a{}", first_digit(digits))),
        'z' => None,
        _ => {
            let next_head = (head as u8 + 1) as char;
            // Positive integers grow one digit longer with each head; negative
            // integers grow one digit shorter.
            if next_head > 'a' {
                integer_digits.push(first_digit(digits));
            } else {
                integer_digits.pop();
            }
            Some(std::iter::once(next_head).chain(integer_digits).collect())
        }
    }
}
