use super::error::Error;
use super::generate_key_between_unchecked::generate_key_between_unchecked;
use super::validate_order_key::validate_order_key;

/// Generates one key between `lower_bound` and `upper_bound`, after checking
/// that both are valid order keys.
pub fn generate_key_between(
    lower_bound: Option<&str>,
    upper_bound: Option<&str>,
    digits: &str,
) -> Result<String, Error> {
    for bound in [lower_bound, upper_bound].into_iter().flatten() {
        validate_order_key(bound, digits)?;
    }
    generate_key_between_unchecked(lower_bound, upper_bound, digits)
}
