use jittered_fractional_indexing::{
    Options, default_random_bit, generate_key_between, generate_n_keys_between,
};
use std::collections::HashSet;

fn zero_jitter() -> Options<fn() -> bool> {
    Options {
        jitter_bits: 0,
        ..Options::default()
    }
}

fn jitter(bits: u32) -> Options<fn() -> bool> {
    Options {
        jitter_bits: bits,
        ..Options::default()
    }
}

#[test]
fn jitter_bits_zero_accepted() {
    generate_key_between(Some("a0"), Some("a1"), zero_jitter()).unwrap();
}

#[test]
fn jitter_bits_positive_accepted() {
    generate_key_between(Some("a0"), Some("a1"), jitter(5)).unwrap();
}

#[test]
fn key_between_basic() {
    let key = generate_key_between(Some("a0"), Some("a1"), jitter(5)).unwrap();
    assert!(key.as_str() > "a0");
    assert!(key.as_str() < "a1");
}

#[test]
fn key_between_null_lower() {
    let k = generate_key_between(None, Some("a1"), jitter(5)).unwrap();
    assert!(k.as_str() < "a1");
}

#[test]
fn key_between_null_upper() {
    let k = generate_key_between(Some("a0"), None, jitter(5)).unwrap();
    assert!(k.as_str() > "a0");
}

#[test]
fn key_between_null_both() {
    let k = generate_key_between(None, None, jitter(5)).unwrap();
    assert!(!k.is_empty());
}

#[test]
fn key_between_zero_jitter_is_deterministic() {
    let k1 = generate_key_between(Some("a0"), Some("a1"), zero_jitter()).unwrap();
    let k2 = generate_key_between(Some("a0"), Some("a1"), zero_jitter()).unwrap();
    assert_eq!(k1, k2);
}

#[test]
fn key_between_30_bit_jitter_differs() {
    let k1 = generate_key_between(Some("a0"), Some("a1"), jitter(30)).unwrap();
    let k2 = generate_key_between(Some("a0"), Some("a1"), jitter(30)).unwrap();
    assert_ne!(k1, k2);
}

#[test]
fn key_between_calls_get_random_bit_jitter_bits_times() {
    let mut calls = 0usize;
    let opts = Options {
        jitter_bits: 3,
        digits: None,
        get_random_bit: || {
            calls += 1;
            true
        },
    };
    generate_key_between(Some("a0"), Some("a1"), opts).unwrap();
    assert_eq!(calls, 3);
}

#[test]
fn key_between_custom_digits() {
    let opts = Options {
        jitter_bits: 1,
        digits: Some("0123456789".into()),
        get_random_bit: default_random_bit,
    };
    let k = generate_key_between(Some("a0"), Some("a1"), opts).unwrap();
    assert!(k.as_str() > "a0");
    assert!(k.as_str() < "a1");
}

#[test]
fn key_between_deterministic_rng_reproduces() {
    let make = || {
        let mut toggle = false;
        Options {
            jitter_bits: 5,
            digits: None,
            get_random_bit: move || {
                toggle = !toggle;
                toggle
            },
        }
    };
    let k1 = generate_key_between(Some("a0"), Some("a1"), make()).unwrap();
    let k2 = generate_key_between(Some("a0"), Some("a1"), make()).unwrap();
    assert_eq!(k1, k2);
}

#[test]
fn key_between_10_bit_jitter_produces_variety() {
    let keys: HashSet<String> = (0..10)
        .map(|_| generate_key_between(Some("a0"), Some("a1"), jitter(10)).unwrap())
        .collect();
    assert!(keys.len() > 1);
}

#[test]
fn key_between_large_jitter_bits() {
    let k = generate_key_between(Some("a0"), Some("a1"), jitter(100)).unwrap();
    assert!(k.as_str() > "a0");
    assert!(k.as_str() < "a1");
}

#[test]
fn n_keys_count_and_range() {
    let keys = generate_n_keys_between(Some("a0"), Some("a1"), 5, jitter(5)).unwrap();
    assert_eq!(keys.len(), 5);
    for k in &keys {
        assert!(k.as_str() > "a0");
        assert!(k.as_str() < "a1");
    }
}

#[test]
fn n_keys_sorted_order() {
    let keys = generate_n_keys_between(Some("a0"), Some("a1"), 5, zero_jitter()).unwrap();
    for i in 1..keys.len() {
        assert!(keys[i] > keys[i - 1], "out of order at index {}", i);
    }
}

#[test]
fn n_keys_null_bounds() {
    assert_eq!(
        generate_n_keys_between(None, Some("a1"), 3, jitter(5))
            .unwrap()
            .len(),
        3
    );
    assert_eq!(
        generate_n_keys_between(Some("a0"), None, 3, jitter(5))
            .unwrap()
            .len(),
        3
    );
    assert_eq!(
        generate_n_keys_between(None, None, 3, jitter(5))
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn n_keys_zero_jitter_deterministic() {
    let k1 = generate_n_keys_between(Some("a0"), Some("a1"), 3, zero_jitter()).unwrap();
    let k2 = generate_n_keys_between(Some("a0"), Some("a1"), 3, zero_jitter()).unwrap();
    assert_eq!(k1, k2);
}

#[test]
fn n_keys_zero_returns_empty() {
    let k = generate_n_keys_between(Some("a0"), Some("a1"), 0, jitter(5)).unwrap();
    assert!(k.is_empty());
}

#[test]
fn n_keys_one() {
    let k = generate_n_keys_between(Some("a0"), Some("a1"), 1, jitter(5)).unwrap();
    assert_eq!(k.len(), 1);
    assert!(k[0].as_str() > "a0");
    assert!(k[0].as_str() < "a1");
}

#[test]
fn n_keys_unique_with_jitter() {
    let keys = generate_n_keys_between(Some("a0"), Some("a1"), 10, jitter(20)).unwrap();
    let unique: HashSet<_> = keys.iter().collect();
    assert_eq!(unique.len(), keys.len());
}

#[test]
fn n_keys_30_bit_two_batches_no_intersection() {
    let s1: HashSet<_> = generate_n_keys_between(Some("a0"), Some("a1"), 3, jitter(30))
        .unwrap()
        .into_iter()
        .collect();
    let s2: HashSet<_> = generate_n_keys_between(Some("a0"), Some("a1"), 3, jitter(30))
        .unwrap()
        .into_iter()
        .collect();
    assert!(s1.is_disjoint(&s2));
}

#[test]
fn n_keys_large_n_ordered() {
    let keys = generate_n_keys_between(Some("a0"), Some("a1"), 100, jitter(1)).unwrap();
    assert_eq!(keys.len(), 100);
    for i in 1..keys.len() {
        assert!(keys[i] > keys[i - 1]);
    }
}

#[test]
fn n_keys_sorted_with_jitter() {
    let keys = generate_n_keys_between(Some("a0"), Some("a1"), 5, jitter(5)).unwrap();
    for i in 1..keys.len() {
        assert!(keys[i] > keys[i - 1]);
    }
}

#[test]
fn deep_keys_stay_short() {
    let mut high = generate_key_between(Some("a0"), Some("a1"), jitter(30)).unwrap();
    for _ in 0..49 {
        high = generate_key_between(Some("a0"), Some(&high), jitter(30)).unwrap();
    }
    assert!(high.len() <= 30, "key grew unexpectedly long: {}", high);
}

/// Regression: with an open bound the jitter steps used to be skipped, so
/// `(None, None)` always returned "a0".
#[test]
fn keys_with_open_bounds_are_jittered() {
    let open_bound_cases: &[(Option<&str>, Option<&str>)] =
        &[(None, None), (Some("a0"), None), (None, Some("a0"))];

    for &(lower_bound, upper_bound) in open_bound_cases {
        let distinct_keys: HashSet<String> = (0..200)
            .map(|_| generate_key_between(lower_bound, upper_bound, jitter(16)).unwrap())
            .collect();
        assert!(
            distinct_keys.len() > 150,
            "only {} distinct keys between {lower_bound:?} and {upper_bound:?}",
            distinct_keys.len()
        );
        for key in &distinct_keys {
            assert!(
                lower_bound.is_none_or(|lower| key.as_str() > lower),
                "{key} <= {lower_bound:?}"
            );
            assert!(
                upper_bound.is_none_or(|upper| key.as_str() < upper),
                "{key} >= {upper_bound:?}"
            );
        }
    }
}

/// With an open bound, jitter must be able to move the key outward past the
/// first unjittered key, as upstream does.
#[test]
fn jitter_can_move_a_key_outward_past_an_open_bound() {
    let always_keep_lower_half = Options {
        digits: None,
        jitter_bits: 8,
        get_random_bit: || false,
    };
    let key_below_a0 = generate_key_between(None, Some("a0"), always_keep_lower_half).unwrap();
    assert!(key_below_a0.as_str() < "Zz", "{key_below_a0}");

    let always_keep_upper_half = Options {
        digits: None,
        jitter_bits: 8,
        get_random_bit: || true,
    };
    let key_above_a0 = generate_key_between(Some("a0"), None, always_keep_upper_half).unwrap();
    assert!(key_above_a0.as_str() > "a1", "{key_above_a0}");
}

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

/// Regression: invalid bounds used to be accepted or to panic.
#[test]
fn invalid_bounds_are_rejected() {
    for (description, lower_bound, upper_bound) in invalid_bound_cases() {
        for jitter_bits in [0, 1, 30] {
            let single_key = generate_key_between(
                lower_bound.as_deref(),
                upper_bound.as_deref(),
                jitter(jitter_bits),
            );
            assert!(
                single_key.is_err(),
                "{description}, {jitter_bits} jitter bits: {single_key:?}"
            );

            let two_keys = generate_n_keys_between(
                lower_bound.as_deref(),
                upper_bound.as_deref(),
                2,
                jitter(jitter_bits),
            );
            assert!(
                two_keys.is_err(),
                "{description}, {jitter_bits} jitter bits: {two_keys:?}"
            );
        }
    }
}

/// Set when this test binary is re-run as a child by
/// `default_random_bit_differs_between_processes`.
const PRINT_KEY_FOR_PARENT_PROCESS: &str = "JFI_PRINT_KEY_FOR_PARENT_PROCESS";
const KEY_MARKER: &str = "GENERATED_KEY=";

fn key_from_default_random_bits() -> String {
    generate_key_between(Some("a0"), Some("a1"), Options::default()).unwrap()
}

/// Helper run in a child process; does nothing in a normal test run.
#[test]
fn print_key_for_parent_process() {
    if std::env::var_os(PRINT_KEY_FOR_PARENT_PROCESS).is_some() {
        println!("{KEY_MARKER}{}", key_from_default_random_bits());
    }
}

fn key_generated_in_a_new_process() -> String {
    let this_test_binary = std::env::current_exe().unwrap();
    let child_output = std::process::Command::new(this_test_binary)
        .args([
            "--exact",
            "print_key_for_parent_process",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(PRINT_KEY_FOR_PARENT_PROCESS, "1")
        .output()
        .unwrap();
    let child_stdout = String::from_utf8(child_output.stdout).unwrap();

    // libtest may print the key on the same line as its "test … " progress.
    child_stdout
        .lines()
        .find_map(|line| line.split_once(KEY_MARKER))
        .map(|(_, key)| key.trim().to_owned())
        .expect("child process printed no key")
}

/// Regression: the default generator had a fixed seed, so every process
/// produced the same keys.
#[test]
fn default_random_bit_differs_between_processes() {
    let keys_from_four_processes: HashSet<String> =
        (0..4).map(|_| key_generated_in_a_new_process()).collect();
    assert_eq!(
        keys_from_four_processes.len(),
        4,
        "{keys_from_four_processes:?}"
    );
}

#[test]
fn default_random_bit_differs_between_threads() {
    let threads: Vec<_> = (0..8)
        .map(|_| std::thread::spawn(key_from_default_random_bits))
        .collect();
    let keys_from_eight_threads: HashSet<String> = threads
        .into_iter()
        .map(|thread| thread.join().unwrap())
        .collect();
    assert_eq!(
        keys_from_eight_threads.len(),
        8,
        "{keys_from_eight_threads:?}"
    );
}

#[test]
fn default_random_bit_is_roughly_half_true() {
    let true_count = (0..100_000).filter(|_| default_random_bit()).count();
    assert!(
        (48_000..52_000).contains(&true_count),
        "{true_count} of 100000 were true"
    );
}

// --- Output must match the upstream JavaScript package ---
//
// The expected keys below were produced by running upstream
// `jittered-fractional-indexing` (on `fractional-indexing@3.2.0`) with the
// same bits as `upstream_test_random_bits`.

/// The bit sequence used to produce the expected keys: a 64-bit linear
/// congruential generator, taking bit 33 of its state. Mirrors the JS harness.
fn upstream_test_random_bits() -> impl FnMut() -> bool {
    let mut state: u64 = 12345;
    move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) & 1 == 1
    }
}

fn options_with_upstream_test_bits(jitter_bits: u32) -> Options<impl FnMut() -> bool> {
    Options {
        digits: None,
        jitter_bits,
        get_random_bit: upstream_test_random_bits(),
    }
}

struct SingleKeyCase {
    lower_bound: Option<&'static str>,
    upper_bound: Option<&'static str>,
    jitter_bits: u32,
    upstream_key: &'static str,
}

struct SeveralKeysCase {
    lower_bound: Option<&'static str>,
    upper_bound: Option<&'static str>,
    count: usize,
    jitter_bits: u32,
    upstream_keys: &'static str,
}

#[test]
fn single_key_matches_upstream() {
    let cases = [
        SingleKeyCase {
            lower_bound: None,
            upper_bound: None,
            jitter_bits: 30,
            upstream_key: "ZzIUMbs",
        },
        SingleKeyCase {
            lower_bound: None,
            upper_bound: None,
            jitter_bits: 8,
            upstream_key: "ZzIV",
        },
        SingleKeyCase {
            lower_bound: Some("a0"),
            upper_bound: None,
            jitter_bits: 8,
            upstream_key: "a0eG",
        },
        SingleKeyCase {
            lower_bound: Some("a0"),
            upper_bound: None,
            jitter_bits: 30,
            upstream_key: "a0eFMbs",
        },
        SingleKeyCase {
            lower_bound: None,
            upper_bound: Some("a0"),
            jitter_bits: 8,
            upstream_key: "ZyIV",
        },
        SingleKeyCase {
            lower_bound: None,
            upper_bound: Some("a0"),
            jitter_bits: 30,
            upstream_key: "ZyIUMbs",
        },
    ];

    for case in cases {
        let key = generate_key_between(
            case.lower_bound,
            case.upper_bound,
            options_with_upstream_test_bits(case.jitter_bits),
        )
        .unwrap();
        assert_eq!(
            key, case.upstream_key,
            "between {:?} and {:?} with {} jitter bits",
            case.lower_bound, case.upper_bound, case.jitter_bits
        );
    }
}

#[test]
fn several_keys_match_upstream() {
    let cases = [
        SeveralKeysCase {
            lower_bound: None,
            upper_bound: None,
            count: 5,
            jitter_bits: 6,
            upstream_keys: "a0KV,a1cV,a2gV,a3JV,a4RV",
        },
        SeveralKeysCase {
            lower_bound: Some("a0"),
            upper_bound: None,
            count: 5,
            jitter_bits: 6,
            upstream_keys: "a1KV,a2cV,a3gV,a4JV,a5RV",
        },
        SeveralKeysCase {
            lower_bound: None,
            upper_bound: Some("a0"),
            count: 5,
            jitter_bits: 6,
            upstream_keys: "ZuKV,ZvcV,ZwgV,ZxJV,ZyRV",
        },
        SeveralKeysCase {
            lower_bound: Some("a0"),
            upper_bound: Some("a5"),
            count: 7,
            jitter_bits: 10,
            upstream_keys: "a0AZl,a0UMl,a0YRV,a0rKV,a1PD,a1WW,a2xI",
        },
        SeveralKeysCase {
            lower_bound: Some("a0"),
            upper_bound: Some("a1"),
            count: 3,
            jitter_bits: 0,
            upstream_keys: "a0G,a0V,a0l",
        },
        SeveralKeysCase {
            lower_bound: Some("a0"),
            upper_bound: Some("a1"),
            count: 1,
            jitter_bits: 30,
            upstream_keys: "a0L9vprt",
        },
        SeveralKeysCase {
            lower_bound: Some("a0"),
            upper_bound: Some("a0V"),
            count: 1,
            jitter_bits: 12,
            upstream_keys: "a0AZx",
        },
        SeveralKeysCase {
            lower_bound: Some("Zz"),
            upper_bound: Some("a0"),
            count: 1,
            jitter_bits: 12,
            upstream_keys: "ZzL9t",
        },
    ];

    for case in cases {
        let keys = generate_n_keys_between(
            case.lower_bound,
            case.upper_bound,
            case.count,
            options_with_upstream_test_bits(case.jitter_bits),
        )
        .unwrap();
        assert_eq!(
            keys.join(","),
            case.upstream_keys,
            "{} keys between {:?} and {:?} with {} jitter bits",
            case.count,
            case.lower_bound,
            case.upper_bound,
            case.jitter_bits
        );
    }
}
