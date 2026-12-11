//! Jittered key generation: keys stay in range and in order, and differ
//! between calls.

mod test_options;

use jittered_fractional_indexing::{
    Options, default_random_bit, generate_key_between, generate_n_keys_between,
};
use std::collections::HashSet;
use test_options::{
    assert_strictly_ascending, assert_strictly_between, with_every_random_bit, with_jitter_bits,
    without_jitter,
};

// --- Single key ---

#[test]
fn key_between_two_bounds_stays_between_them() {
    for jitter_bits in [0, 1, 5, 30, 100] {
        let key =
            generate_key_between(Some("a0"), Some("a1"), with_jitter_bits(jitter_bits)).unwrap();
        assert_strictly_between(&key, Some("a0"), Some("a1"));
    }
}

#[test]
fn key_with_open_bounds_stays_on_the_right_side() {
    let key_below = generate_key_between(None, Some("a1"), with_jitter_bits(5)).unwrap();
    assert_strictly_between(&key_below, None, Some("a1"));

    let key_above = generate_key_between(Some("a0"), None, with_jitter_bits(5)).unwrap();
    assert_strictly_between(&key_above, Some("a0"), None);

    let key_anywhere = generate_key_between(None, None, with_jitter_bits(5)).unwrap();
    assert!(!key_anywhere.is_empty());
}

#[test]
fn without_jitter_the_same_bounds_give_the_same_key() {
    let first_key = generate_key_between(Some("a0"), Some("a1"), without_jitter()).unwrap();
    let second_key = generate_key_between(Some("a0"), Some("a1"), without_jitter()).unwrap();
    assert_eq!(first_key, second_key);
}

#[test]
fn with_30_jitter_bits_the_same_bounds_give_different_keys() {
    let first_key = generate_key_between(Some("a0"), Some("a1"), with_jitter_bits(30)).unwrap();
    let second_key = generate_key_between(Some("a0"), Some("a1"), with_jitter_bits(30)).unwrap();
    assert_ne!(first_key, second_key);
}

#[test]
fn with_10_jitter_bits_repeated_calls_give_varied_keys() {
    let distinct_keys: HashSet<String> = (0..10)
        .map(|_| generate_key_between(Some("a0"), Some("a1"), with_jitter_bits(10)).unwrap())
        .collect();
    assert!(distinct_keys.len() > 1);
}

/// Regression: with an open bound the jitter steps used to be skipped, so
/// `(None, None)` always returned "a0".
#[test]
fn keys_with_open_bounds_are_jittered() {
    let open_bound_cases: &[(Option<&str>, Option<&str>)] =
        &[(None, None), (Some("a0"), None), (None, Some("a0"))];

    for &(lower_bound, upper_bound) in open_bound_cases {
        let distinct_keys: HashSet<String> = (0..200)
            .map(|_| generate_key_between(lower_bound, upper_bound, with_jitter_bits(16)).unwrap())
            .collect();
        assert!(
            distinct_keys.len() > 150,
            "only {} distinct keys between {lower_bound:?} and {upper_bound:?}",
            distinct_keys.len()
        );
        for key in &distinct_keys {
            assert_strictly_between(key, lower_bound, upper_bound);
        }
    }
}

/// With an open bound, jitter must be able to move the key outward past the
/// first unjittered key, as upstream does.
#[test]
fn jitter_can_move_a_key_outward_past_an_open_bound() {
    let always_keep_lower_half = with_every_random_bit(false, 8);
    let key_below_a0 = generate_key_between(None, Some("a0"), always_keep_lower_half).unwrap();
    assert!(key_below_a0.as_str() < "Zz", "{key_below_a0}");

    let always_keep_upper_half = with_every_random_bit(true, 8);
    let key_above_a0 = generate_key_between(Some("a0"), None, always_keep_upper_half).unwrap();
    assert!(key_above_a0.as_str() > "a1", "{key_above_a0}");
}

#[test]
fn random_bit_source_is_called_once_per_jitter_bit() {
    let mut random_bit_calls = 0;
    let options = Options {
        jitter_bits: 3,
        digits: None,
        get_random_bit: || {
            random_bit_calls += 1;
            true
        },
    };
    generate_key_between(Some("a0"), Some("a1"), options).unwrap();
    assert_eq!(random_bit_calls, 3);
}

#[test]
fn custom_digit_alphabet_is_supported() {
    let decimal_digits_only = Options {
        jitter_bits: 1,
        digits: Some("0123456789".into()),
        get_random_bit: default_random_bit,
    };
    let key = generate_key_between(Some("a0"), Some("a1"), decimal_digits_only).unwrap();
    assert_strictly_between(&key, Some("a0"), Some("a1"));
}

#[test]
fn same_random_bits_give_the_same_key() {
    let alternating_bits = || {
        let mut previous_bit = false;
        Options {
            jitter_bits: 5,
            digits: None,
            get_random_bit: move || {
                previous_bit = !previous_bit;
                previous_bit
            },
        }
    };
    let first_key = generate_key_between(Some("a0"), Some("a1"), alternating_bits()).unwrap();
    let second_key = generate_key_between(Some("a0"), Some("a1"), alternating_bits()).unwrap();
    assert_eq!(first_key, second_key);
}

#[test]
fn repeatedly_inserting_below_keeps_keys_short() {
    let mut upper_bound =
        generate_key_between(Some("a0"), Some("a1"), with_jitter_bits(30)).unwrap();
    for _ in 0..49 {
        upper_bound =
            generate_key_between(Some("a0"), Some(&upper_bound), with_jitter_bits(30)).unwrap();
    }
    assert!(
        upper_bound.len() <= 30,
        "key grew unexpectedly long: {upper_bound}"
    );
}

// --- Several keys ---

#[test]
fn several_keys_have_the_requested_count_and_stay_between_bounds() {
    let keys = generate_n_keys_between(Some("a0"), Some("a1"), 5, with_jitter_bits(5)).unwrap();
    assert_eq!(keys.len(), 5);
    for key in &keys {
        assert_strictly_between(key, Some("a0"), Some("a1"));
    }
}

#[test]
fn several_keys_come_out_ascending_with_or_without_jitter() {
    for jitter_bits in [0, 1, 5] {
        let keys =
            generate_n_keys_between(Some("a0"), Some("a1"), 100, with_jitter_bits(jitter_bits))
                .unwrap();
        assert_eq!(keys.len(), 100);
        assert_strictly_ascending(&keys);
    }
}

#[test]
fn several_keys_with_open_bounds_have_the_requested_count() {
    let open_bound_cases: &[(Option<&str>, Option<&str>)] =
        &[(None, Some("a1")), (Some("a0"), None), (None, None)];
    for &(lower_bound, upper_bound) in open_bound_cases {
        let keys =
            generate_n_keys_between(lower_bound, upper_bound, 3, with_jitter_bits(5)).unwrap();
        assert_eq!(keys.len(), 3, "between {lower_bound:?} and {upper_bound:?}");
        assert_strictly_ascending(&keys);
    }
}

#[test]
fn several_keys_without_jitter_are_the_same_every_time() {
    let first_batch = generate_n_keys_between(Some("a0"), Some("a1"), 3, without_jitter()).unwrap();
    let second_batch =
        generate_n_keys_between(Some("a0"), Some("a1"), 3, without_jitter()).unwrap();
    assert_eq!(first_batch, second_batch);
}

#[test]
fn asking_for_zero_keys_returns_none() {
    let keys = generate_n_keys_between(Some("a0"), Some("a1"), 0, with_jitter_bits(5)).unwrap();
    assert!(keys.is_empty());
}

#[test]
fn asking_for_one_key_returns_one_key_between_bounds() {
    let keys = generate_n_keys_between(Some("a0"), Some("a1"), 1, with_jitter_bits(5)).unwrap();
    assert_eq!(keys.len(), 1);
    assert_strictly_between(&keys[0], Some("a0"), Some("a1"));
}

#[test]
fn several_jittered_keys_are_all_distinct() {
    let keys = generate_n_keys_between(Some("a0"), Some("a1"), 10, with_jitter_bits(20)).unwrap();
    let distinct_keys: HashSet<&String> = keys.iter().collect();
    assert_eq!(distinct_keys.len(), keys.len());
}

#[test]
fn two_batches_with_30_jitter_bits_share_no_keys() {
    let first_batch: HashSet<String> =
        generate_n_keys_between(Some("a0"), Some("a1"), 3, with_jitter_bits(30))
            .unwrap()
            .into_iter()
            .collect();
    let second_batch: HashSet<String> =
        generate_n_keys_between(Some("a0"), Some("a1"), 3, with_jitter_bits(30))
            .unwrap()
            .into_iter()
            .collect();
    assert!(first_batch.is_disjoint(&second_batch));
}
