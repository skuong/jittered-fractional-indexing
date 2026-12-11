//! `Options` presets shared by the integration tests.
#![allow(dead_code)] // Not every test file uses every preset.

use jittered_fractional_indexing::Options;

/// Plain fractional indexing: no jitter, so the output is predictable.
pub fn without_jitter() -> Options {
    Options {
        jitter_bits: 0,
        ..Options::default()
    }
}

/// The default random bit source with `jitter_bits` bits of jitter.
pub fn with_jitter_bits(jitter_bits: u32) -> Options {
    Options {
        jitter_bits,
        ..Options::default()
    }
}

/// `jitter_bits` of jitter where every random bit is the same `fixed_bit`.
pub fn with_every_random_bit(fixed_bit: bool, jitter_bits: u32) -> Options<impl FnMut() -> bool> {
    Options {
        digits: None,
        jitter_bits,
        get_random_bit: move || fixed_bit,
    }
}

pub fn assert_strictly_ascending(keys: &[String]) {
    for (position, neighbours) in keys.windows(2).enumerate() {
        assert!(
            neighbours[0] < neighbours[1],
            "keys out of order at {position}: {neighbours:?}"
        );
    }
}

pub fn assert_strictly_between(key: &str, lower_bound: Option<&str>, upper_bound: Option<&str>) {
    if let Some(lower_bound) = lower_bound {
        assert!(key > lower_bound, "{key:?} is not above {lower_bound:?}");
    }
    if let Some(upper_bound) = upper_bound {
        assert!(key < upper_bound, "{key:?} is not below {upper_bound:?}");
    }
}
