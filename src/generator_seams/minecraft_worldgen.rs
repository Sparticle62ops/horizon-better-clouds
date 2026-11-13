//! Seams for the vanilla world-generation RNG stack the Sampler uses:
//! `net.minecraft.world.level.levelgen.LegacyRandomSource`,
//! `net.minecraft.world.level.levelgen.WorldgenRandom` and the `Mth` helpers
//! the generator math touches. Translated 1:1 from the vanilla 26.3 sources
//! (LCG `setSeed`/`next(bits)`, the `BitRandomSource` defaults for
//! `nextInt`/`nextLong`/`nextDouble`, and WorldgenRandom's counting
//! delegation and decoration-seed helpers). The vanilla sources are atomic
//! across threads (`AtomicLong` compare-and-set, ThreadingDetector); the
//! generator samples single-threaded per `Sampler`, so the CAS bookkeeping
//! collapses to plain state here. Vanilla's `nextGaussian` (Marsaglia polar)
//! and the positional-random factories are not on the sample path and stay
//! unported until something needs them.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use std::cell::Cell;

/// `LegacyRandomSource.MODULUS_MASK` etc. (48-bit LCG, java.util.Random
/// compatible): MULTIPLIER 25214903917, INCREMENT 11.
const MODULUS_MASK: u64 = 0xFFFFFFFFFFFF;
const MULTIPLIER: u64 = 25214903917;
const INCREMENT: u64 = 11;
/// Vanilla seeds are xored with java.util.Random's SCRAMBLE_VALUE.
const SCRAMBLE_VALUE: u64 = 0x5DEECE66D;

/// Upstream `LegacyRandomSource`.
pub struct LegacyRandomSource {
    seed: u64,
}

impl LegacyRandomSource {
    pub fn new(seed: i64) -> Self {
        let mut rng = LegacyRandomSource { seed: 0 };
        rng.set_seed(seed);
        rng
    }

    pub fn set_seed(&mut self, seed: i64) {
        self.seed = ((seed as u64) ^ SCRAMBLE_VALUE) & MODULUS_MASK;
    }

    /// Upstream `next(int bits)`; `newSeed >> (48 - bits)` cast to `int`.
    pub fn next(&mut self, bits: u32) -> i32 {
        let new_seed = (self.seed.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT)) & MODULUS_MASK;
        self.seed = new_seed;
        // Vanilla longs are signed; the masked seed keeps the top bit inside
        // 48 bits, so the shift result fits in 48 bits and the `int` cast
        // truncates to the low 32, signed.
        (((new_seed >> (48 - bits)) as u64) as i64) as i32
    }

    /// Upstream `BitRandomSource.nextInt()`.
    pub fn next_int(&mut self) -> i32 {
        self.next(32)
    }

    /// Upstream `BitRandomSource.nextInt(int bound)` (java.util.Random's
    /// algorithm, including the power-of-two fast path and the rejection
    /// loop).
    pub fn next_int_bound(&mut self, bound: i32) -> i32 {
        if bound <= 0 {
            panic!("Bound must be positive");
        }
        if (bound & (bound - 1)) == 0 {
            return (((bound as i64) * (self.next(31) as i64)) >> 31) as i32;
        }
        let (mut sample, mut modulo);
        loop {
            sample = self.next(31);
            modulo = sample % bound;
            if sample.wrapping_sub(modulo).wrapping_add(bound - 1) >= 0 {
                break;
            }
        }
        modulo
    }

    /// Upstream `BitRandomSource.nextLong()`.
    pub fn next_long(&mut self) -> i64 {
        let upper = self.next(32) as i64;
        let lower = self.next(32) as i64;
        (upper << 32).wrapping_add(lower)
    }

    /// Upstream `BitRandomSource.nextDouble()` (java.util.Random's
    /// `((next(26) << 27) + next(27)) * 2^-53`).
    pub fn next_double(&mut self) -> f64 {
        let upper = self.next(26) as i64;
        let lower = self.next(27) as i64;
        let combined = (upper << 27).wrapping_add(lower);
        (combined as f64) * f64::powi(2.0, -53)
    }
}

/// Upstream `WorldgenRandom` over a legacy source: counts `next` calls and
/// delegates. The vanilla class also implements the Xoroshiro delegation
/// branch and the static slime-chunk helper; only the legacy branch is on
/// the generator's sample path, so only it is ported.
pub struct WorldgenRandom {
    random_source: LegacyRandomSource,
    count: Cell<i32>,
}

impl WorldgenRandom {
    pub fn new(random_source: LegacyRandomSource) -> Self {
        WorldgenRandom { random_source, count: Cell::new(0) }
    }

    pub fn count(&self) -> i32 {
        self.count.get()
    }

    pub fn next(&mut self, bits: u32) -> i32 {
        self.count.set(self.count.get() + 1);
        self.random_source.next(bits)
    }

    pub fn next_int(&mut self) -> i32 {
        self.next(32)
    }

    pub fn next_int_bound(&mut self, bound: i32) -> i32 {
        self.next(31);
        self.random_source.next_int_bound(bound)
    }

    pub fn next_long(&mut self) -> i64 {
        // Vanilla WorldgenRandom does not override nextLong; it inherits
        // BitRandomSource.nextLong(), which is two next(32) calls on the
        // delegate and does not bump `count`.
        self.random_source.next_long()
    }

    pub fn next_double(&mut self) -> f64 {
        self.random_source.next_double()
    }

    pub fn set_seed(&mut self, seed: i64) {
        self.random_source.set_seed(seed);
    }

    /// Upstream `WorldgenRandom.setDecorationSeed`.
    pub fn set_decoration_seed(&mut self, seed: i64, chunk_x: i32, chunk_z: i32) -> i64 {
        self.set_seed(seed);
        let x_scale = self.next_long() | 1;
        let z_scale = self.next_long() | 1;
        let result = ((chunk_x as i64).wrapping_mul(x_scale)
            .wrapping_add((chunk_z as i64).wrapping_mul(z_scale)))
            ^ seed;
        self.set_seed(result);
        result
    }

    /// Upstream `WorldgenRandom.setFeatureSeed`.
    pub fn set_feature_seed(&mut self, seed: i64, index: i32, step: i32) {
        let result = seed
            .wrapping_add(index as i64)
            .wrapping_add(10000i64.wrapping_mul(step as i64));
        self.set_seed(result);
    }

    /// Upstream `WorldgenRandom.setLargeFeatureSeed`.
    pub fn set_large_feature_seed(&mut self, seed: i64, chunk_x: i32, chunk_z: i32) {
        self.set_seed(seed);
        let x_scale = self.next_long();
        let z_scale = self.next_long();
        let result = ((chunk_x as i64).wrapping_mul(x_scale)
            ^ (chunk_z as i64).wrapping_mul(z_scale))
            ^ seed;
        self.set_seed(result);
    }

    /// Upstream `WorldgenRandom.setLargeFeatureWithSalt`.
    pub fn set_large_feature_with_salt(&mut self, seed: i64, x: i32, z: i32, blend: i32) {
        let result = (x as i64)
            .wrapping_mul(341873128712)
            .wrapping_add((z as i64).wrapping_mul(132897987541))
            .wrapping_add(seed)
            .wrapping_add(blend as i64);
        self.set_seed(result);
    }
}

/// Upstream `Mth.floor(double)`.
pub fn mth_floor(v: f64) -> i32 {
    v.floor() as i32
}

/// Upstream `Mth.frac(double)` (`num - lfloor(num)`, `lfloor` is the long
/// floor; identical to the double floor here).
pub fn mth_frac(num: f64) -> f64 {
    num - num.floor()
}

/// Upstream `Mth.lerp(double alpha, double start, double end)`.
pub fn mth_lerp(alpha: f64, start: f64, end: f64) -> f64 {
    start + alpha * (end - start)
}

/// Upstream `Mth.clamp(double value, float min, float max)` (bounds widened
/// to double; identical to the double overload for these bounds).
pub fn mth_clamp(value: f64, min: f64, max: f64) -> f64 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// Upstream `Mth.getSeed(int x, int y, int z)`.
pub fn mth_get_seed(x: i32, y: i32, z: i32) -> i64 {
    let mut seed = ((x as i64).wrapping_mul(3129871))
        ^ ((z as i64).wrapping_mul(116129781))
        ^ (y as i64);
    seed = seed
        .wrapping_mul(seed)
        .wrapping_mul(42317861)
        .wrapping_add(seed.wrapping_mul(11));
    seed >> 16
}
