//! Draws from the generator the two engines share, in the same way as Python's `random`.

use num_bigint::{BigInt, BigUint};
use num_traits::{One, Zero};
use pyrt::builtins::with_random;

pub fn below(n: usize) -> usize {
    with_random(|r| r.below(n))
}

/// `random.choice`; the options are never empty.
pub fn choice<T>(options: &[T]) -> &T {
    &options[below(options.len())]
}

/// `random.randint(low, high)` for numbers of any size, with `low <= high`.
pub fn between(low: &BigInt, high: &BigInt) -> BigInt {
    let width = (high - low + BigInt::one()).to_biguint().unwrap_or_default();
    if width.is_zero() {
        return low.clone();
    }
    let bits = width.bits();
    loop {
        // CPython fills a long draw 32 bits at a time, the lowest first.
        let words = (0..bits.div_ceil(32)).map(|i| {
            let take = (bits - 32 * i).min(32) as u32;
            with_random(|r| r.getrandbits(take)) as u32
        });
        let drawn = BigUint::new(words.collect());
        if drawn < width {
            return low + BigInt::from(drawn);
        }
    }
}
