//! The base fractional indexing logic, with jitter turned off.

mod test_options;

use jittered_fractional_indexing::{
    BASE_62_DIGITS, generate_key_between, generate_n_keys_between, validate_order_key,
};
use test_options::{assert_strictly_ascending, assert_strictly_between, without_jitter};

fn unjittered_key_between(lower_bound: Option<&str>, upper_bound: Option<&str>) -> String {
    generate_key_between(lower_bound, upper_bound, without_jitter()).unwrap()
}

#[test]
fn first_key_with_no_bounds_is_a0() {
    assert_eq!(unjittered_key_between(None, None), "a0");
}

#[test]
fn key_after_another_sorts_after_it() {
    let first_key = unjittered_key_between(None, None);
    let second_key = unjittered_key_between(Some(&first_key), None);
    assert!(second_key > first_key);
}

#[test]
fn key_with_only_upper_bound_sorts_below_it() {
    let key = unjittered_key_between(None, Some("a1"));
    assert_strictly_between(&key, None, Some("a1"));
}

#[test]
fn key_with_only_lower_bound_sorts_above_it() {
    let key = unjittered_key_between(Some("a0"), None);
    assert_strictly_between(&key, Some("a0"), None);
}

#[test]
fn key_with_both_bounds_sorts_between_them() {
    let key = unjittered_key_between(Some("a0"), Some("a2"));
    assert_strictly_between(&key, Some("a0"), Some("a2"));
}

#[test]
fn several_keys_come_out_ascending() {
    let keys = generate_n_keys_between(Some("a0"), Some("a2"), 3, without_jitter()).unwrap();
    assert_eq!(keys.len(), 3);
    assert_strictly_ascending(&keys);
}

#[test]
fn asking_for_zero_keys_returns_none() {
    let keys = generate_n_keys_between(None, None, 0, without_jitter()).unwrap();
    assert!(keys.is_empty());
}

#[test]
fn validation_rejects_the_reserved_smallest_integer_part() {
    let smallest_integer_part = format!("A{}", "0".repeat(26));
    assert!(validate_order_key(&smallest_integer_part, BASE_62_DIGITS).is_err());
}

#[test]
fn validation_accepts_well_formed_keys() {
    for well_formed_key in ["a0", "a1", "b00", "a0V"] {
        assert!(
            validate_order_key(well_formed_key, BASE_62_DIGITS).is_ok(),
            "{well_formed_key:?}"
        );
    }
}

#[test]
fn validation_rejects_a_trailing_zero_in_the_fraction() {
    assert!(validate_order_key("a00", BASE_62_DIGITS).is_err());
}
