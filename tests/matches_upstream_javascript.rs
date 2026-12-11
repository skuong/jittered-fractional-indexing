//! Output must match the upstream JavaScript package
//! (`jittered-fractional-indexing` on `fractional-indexing@3.2.0`) when both
//! are fed the same random bits. The expected keys below were produced by
//! running the upstream code with `upstream_test_random_bits`.

use jittered_fractional_indexing::{Options, generate_key_between, generate_n_keys_between};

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
