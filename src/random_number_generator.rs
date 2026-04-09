use std::sync::atomic::{AtomicU64, Ordering};

static RNG: AtomicU64 = AtomicU64::new(0x9e3779b97f4a7c15);

pub fn default_random_bit() -> bool {
    let mut x = RNG.load(Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    RNG.store(x, Ordering::Relaxed);
    x & 1 == 1
}
