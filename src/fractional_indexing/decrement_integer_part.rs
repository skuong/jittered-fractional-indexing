use super::integer_part::{first_digit, last_digit};
use super::validate_integer_part::validate_integer_part;

/// Returns the integer part that comes right before `integer_part`, or `None`
/// if `integer_part` is already the smallest one.
pub fn decrement_integer_part(integer_part: &str, digits: &str) -> Option<String> {
    validate_integer_part(integer_part).ok()?;
    let digit_alphabet: Vec<char> = digits.chars().collect();
    let mut characters = integer_part.chars();
    let head = characters.next()?;
    let mut integer_digits: Vec<char> = characters.collect();

    // Subtract one from the last digit, borrowing leftwards like ordinary
    // subtraction.
    let mut borrow = true;
    for digit in integer_digits.iter_mut().rev() {
        let current_value = digit_alphabet.iter().position(|&each| each == *digit)?;
        if *digit == first_digit(digits) {
            *digit = last_digit(digits);
        } else {
            *digit = digit_alphabet[current_value - 1];
            borrow = false;
            break;
        }
    }

    if !borrow {
        return Some(std::iter::once(head).chain(integer_digits).collect());
    }

    // Every digit rolled under, so move to the previous head.
    match head {
        'a' => Some(format!("Z{}", last_digit(digits))),
        'A' => None,
        _ => {
            let previous_head = (head as u8 - 1) as char;
            // Negative integers grow one digit longer with each head; positive
            // integers grow one digit shorter.
            if previous_head < 'Z' {
                integer_digits.push(last_digit(digits));
            } else {
                integer_digits.pop();
            }
            Some(
                std::iter::once(previous_head)
                    .chain(integer_digits)
                    .collect(),
            )
        }
    }
}
