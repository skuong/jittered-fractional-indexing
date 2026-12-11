//! Invalid bounds are rejected with an error, never accepted or panicking.
//! Regression: they used to be accepted or to panic.

mod test_options;

use jittered_fractional_indexing::{generate_key_between, generate_n_keys_between};
use test_options::with_jitter_bits;

/// Each case is `(description, lower bound, upper bound)`.
fn invalid_bound_cases() -> Vec<(&'static str, Option<String>, Option<String>)> {
    let reserved_smallest_integer_part = format!("A{}", "0".repeat(26));
    let key = |text: &str| Some(text.to_owned());
    vec![
        ("lower bound with trailing zero", key("a00"), None),
        ("upper bound with trailing zero", None, key("a00")),
        (
            "upper bound with trailing zero above a valid lower bound",
            key("a0"),
            key("a00"),
        ),
        (
            "reserved smallest integer part",
            None,
            Some(reserved_smallest_integer_part),
        ),
        ("lower bound above upper bound", key("a1"), key("a0")),
        ("lower bound equal to upper bound", key("a0"), key("a0")),
        ("empty key", key(""), None),
        ("head that is not a letter", key("!0"), None),
        ("integer part too short for its head", key("b0"), None),
    ]
}

#[test]
fn single_key_generation_rejects_invalid_bounds() {
    for (description, lower_bound, upper_bound) in invalid_bound_cases() {
        for jitter_bits in [0, 1, 30] {
            let result = generate_key_between(
                lower_bound.as_deref(),
                upper_bound.as_deref(),
                with_jitter_bits(jitter_bits),
            );
            assert!(
                result.is_err(),
                "{description}, {jitter_bits} jitter bits: {result:?}"
            );
        }
    }
}

#[test]
fn several_key_generation_rejects_invalid_bounds() {
    for (description, lower_bound, upper_bound) in invalid_bound_cases() {
        for jitter_bits in [0, 1, 30] {
            let result = generate_n_keys_between(
                lower_bound.as_deref(),
                upper_bound.as_deref(),
                2,
                with_jitter_bits(jitter_bits),
            );
            assert!(
                result.is_err(),
                "{description}, {jitter_bits} jitter bits: {result:?}"
            );
        }
    }
}
