use crate::default_random_bit::default_random_bit;

/// Default number of jitter bits (matches the TS default of 30).
pub const DEFAULT_JITTER_BITS: u32 = 30;

/// Configuration options — mirrors the `opts` parameter of the TypeScript API.
///
/// All fields are optional; the defaults match the TypeScript defaults.
pub struct Options<RandomBitSource: FnMut() -> bool = fn() -> bool> {
    /// Digit alphabet. Defaults to [`BASE_62_DIGITS`].
    pub digits: Option<String>,
    /// Bits of jitter per key. Defaults to [`DEFAULT_JITTER_BITS`] (30).
    pub jitter_bits: u32,
    /// Random bit source. Must return `true`/`false` with equal probability.
    /// Defaults to a randomly seeded SplitMix64 PRNG. For cryptographic use, supply
    /// `crypto::getRandomValues`-backed logic here.
    pub get_random_bit: RandomBitSource,
}

impl Default for Options<fn() -> bool> {
    fn default() -> Self {
        Options {
            digits: None,
            jitter_bits: DEFAULT_JITTER_BITS,
            get_random_bit: default_random_bit,
        }
    }
}
