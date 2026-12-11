use std::cell::Cell;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::{SystemTime, UNIX_EPOCH};

thread_local! {
    /// State of this thread's SplitMix64 generator. Each thread (and each
    /// process) starts from a different, unpredictable seed.
    static GENERATOR_STATE: Cell<u64> = Cell::new(unpredictable_seed());
}

/// Mixes the OS-randomised keys behind `RandomState` with the current time and
/// the process ID.
fn unpredictable_seed() -> u64 {
    let nanoseconds_since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos() as u64);

    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u64(nanoseconds_since_epoch);
    hasher.write_u32(std::process::id());
    hasher.finish()
}

/// Advances the SplitMix64 generator and returns its next 64-bit output.
fn next_random_u64() -> u64 {
    const GOLDEN_RATIO_INCREMENT: u64 = 0x9e37_79b9_7f4a_7c15;

    let state = GENERATOR_STATE.get().wrapping_add(GOLDEN_RATIO_INCREMENT);
    GENERATOR_STATE.set(state);

    let mut output = state;
    output = (output ^ (output >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    output = (output ^ (output >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    output ^ (output >> 31)
}

/// Default random bit source: a SplitMix64 generator, randomly seeded per
/// thread.
///
/// Not cryptographically secure; supply your own via
/// [`Options::get_random_bit`](crate::Options::get_random_bit) if you need that.
pub fn default_random_bit() -> bool {
    let highest_bit = next_random_u64() >> 63;
    highest_bit == 1
}
