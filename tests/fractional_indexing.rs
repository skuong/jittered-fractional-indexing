// These tests exercise the base fractional indexing logic without jitter.

fn gen_one(a: Option<&str>, b: Option<&str>) -> String {
    use jittered_fractional_indexing::{generate_key_between, Options};
    generate_key_between(
        a,
        b,
        Options {
            jitter_bits: 0,
            ..Options::default()
        },
    )
    .unwrap()
}

fn gen_n(a: Option<&str>, b: Option<&str>, n: usize) -> Vec<String> {
    use jittered_fractional_indexing::{generate_n_keys_between, Options};
    generate_n_keys_between(
        a,
        b,
        n,
        Options {
            jitter_bits: 0,
            ..Options::default()
        },
    )
    .unwrap()
}

#[test]
fn basic_key_generation() {
    let first = gen_one(None, None);
    let second = gen_one(Some(&first), None);
    assert!(second > first);
}

#[test]
fn key_between_null_lower() {
    let key = gen_one(None, Some("a1"));
    assert!(key.as_str() < "a1");
}

#[test]
fn key_between_null_upper() {
    let key = gen_one(Some("a0"), None);
    assert!(key.as_str() > "a0");
}

#[test]
fn key_between_null_both() {
    let key = gen_one(None, None);
    assert!(!key.is_empty());
}

#[test]
fn key_between_with_bounds() {
    let key = gen_one(Some("a0"), Some("a2"));
    assert!(key.as_str() > "a0" && key.as_str() < "a2");
}

#[test]
fn n_keys_ordered() {
    let keys = gen_n(Some("a0"), Some("a2"), 3);
    assert_eq!(keys.len(), 3);
    for i in 1..keys.len() {
        assert!(keys[i] > keys[i - 1]);
    }
}

#[test]
fn n_keys_zero() {
    let keys = gen_n(None, None, 0);
    assert!(keys.is_empty());
}

#[test]
fn validate_order_key_rejects_minimum() {
    use jittered_fractional_indexing::{validate_order_key, BASE_62_DIGITS};
    let min_key: String = std::iter::once('A')
        .chain(std::iter::repeat_n('0', 26))
        .collect();
    assert!(validate_order_key(&min_key, BASE_62_DIGITS).is_err());
}

#[test]
fn validate_order_key_accepts_valid() {
    use jittered_fractional_indexing::{validate_order_key, BASE_62_DIGITS};
    assert!(validate_order_key("a0", BASE_62_DIGITS).is_ok());
    assert!(validate_order_key("a1", BASE_62_DIGITS).is_ok());
    assert!(validate_order_key("b00", BASE_62_DIGITS).is_ok());
}

#[test]
fn validate_order_key_rejects_trailing_zero() {
    use jittered_fractional_indexing::{validate_order_key, BASE_62_DIGITS};
    assert!(validate_order_key("a00", BASE_62_DIGITS).is_err());
}
