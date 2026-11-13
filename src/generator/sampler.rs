//! Upstream `com.qendolin.betterclouds.generator.Sampler` (exact 1:1).
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::config::Config;
use crate::generator_seams::gradient_noise::{NoiseStack, SimplexNoise};
use crate::generator_seams::minecraft_worldgen::{
    mth_clamp, mth_lerp, LegacyRandomSource, WorldgenRandom,
};

/// Upstream `Sampler.OCTAVE_OPTIONS`: octave presets the noise-preset config
/// seeds from.
/// -1, 0, 1, 2     - Default with frequent clumps of clouds
/// -3, -1, 0, 1, 2 - Pretty big, sparse fields of clouds and fields of clear
///                   sky, maybe too big for 32 Chunks of render distance
/// -2, 0, 1, 2     - Medium heaps of clouds with fields of clear sky, no
///                   problem for 32 Chunks
/// 0, 1, 2         - Many spots of small clouds with some medium holes of
///                   clear sky
///
/// Run SamplerTest.java (upstream) to visualize the noise function.
pub static OCTAVE_OPTIONS: &[&[i32]] =
    &[&[-1, 0, 1, 2], &[-3, -1, 0, 1, 2], &[-2, 0, 1, 2], &[0, 1, 2]];

/// Upstream `Sampler.REGION_SIZE`.
pub const REGION_SIZE: f32 = 2048.0;
/// Upstream `Sampler.BASE_FUZZINESS`.
pub const BASE_FUZZINESS: f32 = 0.9;

/// Upstream `Sampler` (instance; the upstream no-arg test constructor builds
/// a default `Config`, which the Rust tests do directly).
pub struct Sampler {
    seed: i64,
    region_noise: SimplexNoise,
    coverage_noise: SimplexNoise,
    detail_noises: Vec<NoiseStack>,
}

impl Sampler {
    /// Upstream `Sampler(long seed)`; `options` stands in for the
    /// `ConfigManager.instance()` read.
    pub fn new(seed: i64, options: &Config) -> Self {
        let mut random = WorldgenRandom::new(LegacyRandomSource::new(seed));
        let region_seed = random.next_int();
        let mut region_random = WorldgenRandom::new(LegacyRandomSource::new(region_seed as i64));

        let region_noise = SimplexNoise::new(&mut region_random);
        let coverage_noise = SimplexNoise::new(&mut random);
        let detail_noises = options
            .noise_preset()
            .octaves
            .iter()
            .map(|octave| Self::create_detail_noise(&mut random, octave))
            .collect();

        Sampler { seed, region_noise, coverage_noise, detail_noises }
    }

    /// Upstream `Sampler.createDetailNoise(WorldgenRandom, List<Integer>)`.
    /// Every octave from max down to min constructs a `SimplexNoise` (which
    /// consumes randomness) even when it is not added to the stack, exactly
    /// as upstream does.
    fn create_detail_noise(random: &mut WorldgenRandom, octaves: &[i32]) -> NoiseStack {
        let mut builder = NoiseStack::builder();
        let min = octaves.iter().copied().min().expect("octaves empty");
        let max = octaves.iter().copied().max().expect("octaves empty");
        let normalization = f64::powi(2.0, max - min + 1) - 1.0;
        let mut octave = max;
        while octave >= min {
            let noise = SimplexNoise::with_offset_flag(random, false);
            if octaves.contains(&octave) {
                builder.add(
                    noise,
                    f64::powi(2.0, octave),
                    (f64::powi(2.0, max - octave) / normalization) as f32,
                );
            }
            octave -= 1;
        }
        builder.build()
    }

    /// Upstream `Sampler.hash(long seed, int... values)`: Jenkins hash (the
    /// seed does not have to be prime).
    pub fn hash(seed: i64, values: &[i32]) -> i64 {
        let mut hash = seed;
        for &value in values {
            hash = hash.wrapping_add(value as i64);
            hash = hash.wrapping_add(hash << 10);
            hash ^= ((hash as u64) >> 6) as i64;
        }
        hash = hash.wrapping_add(hash << 3);
        hash ^= ((hash as u64) >> 11) as i64;
        hash = hash.wrapping_add(hash << 15);
        hash
    }

    /// Upstream `Sampler.hashToFloat(long seed, int... values)`
    /// (stackoverflow.com/a/17479300/7448536; very uniform in upstream's
    /// testing).
    pub fn hash_to_float(seed: i64, values: &[i32]) -> f32 {
        let full = Self::hash(seed, values);
        // Java `Long.hashCode(long)`: (int)(value ^ (value >>> 32)).
        let mut hash = (full ^ (((full as u64) >> 32) as i64)) as i32;

        const IEEE_MANTISSA: i32 = 0x007FFFFF;
        const IEEE_ONE: i32 = 0x3F800000;

        hash &= IEEE_MANTISSA;
        hash |= IEEE_ONE;
        let f = f32::from_bits(hash as u32);
        f - 1.0
    }

    /// Upstream `Sampler.getSeed()`.
    pub fn get_seed(&self) -> i64 {
        self.seed
    }

    /// Upstream `Sampler.randomOffsetX(int x, int z, int pass)`.
    pub fn random_offset_x(&self, x: i32, z: i32, pass: i32) -> f32 {
        Self::hash_to_float(self.seed, &[b'S' as i32, x, z, b'X' as i32, pass])
    }

    /// Upstream `Sampler.randomOffsetZ(int x, int z, int pass)`.
    pub fn random_offset_z(&self, x: i32, z: i32, pass: i32) -> f32 {
        Self::hash_to_float(self.seed, &[b'S' as i32, x, z, b'Z' as i32, pass])
    }

    /// Upstream `Sampler.sample(int x, int z, float cloudiness, float
    /// fuzziness, float scale)`.
    pub fn sample(&self, x: i32, z: i32, cloudiness: f32, fuzziness: f32, scale: f32) -> f32 {
        // Upstream TODO comment, kept verbatim in meaning: A vanilla like
        // cloud distribution is not possible with this function.
        let mut value: f64;

        if self.detail_noises.len() > 1 {
            let region_noise_value = (self.region_noise.get(
                (x as f32 / REGION_SIZE) as f64,
                (z as f32 / REGION_SIZE) as f64,
            ) as f64
                * 0.5
                + 0.5)
                * self.detail_noises.len() as f64;
            let noise_ind = region_noise_value as i32;
            let noise1 = &self.detail_noises[noise_ind as usize];
            let noise2 =
                &self.detail_noises[((noise_ind + 1) % self.detail_noises.len() as i32) as usize];

            let detail_x = ((x as f32 / scale) / 128.0) as f64;
            let detail_z = ((z as f32 / scale) / 128.0) as f64;
            value = mth_lerp(
                mth_clamp(region_noise_value - noise_ind as f64, 0.0, 1.0).powi(5),
                noise1.get(detail_x, detail_z) as f64,
                noise2.get(detail_x, detail_z) as f64,
            );
        } else {
            let detail_x = ((x as f32 / scale) / 128.0) as f64;
            let detail_z = ((z as f32 / scale) / 128.0) as f64;
            value = self.detail_noises[0].get(detail_x, detail_z) as f64;
        }

        value = value / 2.0 + 0.5;
        value = (value - (1.0f32 - cloudiness) as f64) / cloudiness as f64;
        value *= self.smoothstep(
            -0.6 * cloudiness as f64 - 0.5,
            -0.6 * cloudiness as f64,
            self.coverage_noise
                .get((x as f32 / 1024.0) as f64, (z as f32 / 1024.0) as f64)
                as f64,
        );

        let random = Self::hash_to_float(self.seed, &[b'B' as i32, x, z]);
        if (random as f64) > value + (BASE_FUZZINESS - fuzziness) as f64 {
            value = 0.0;
        }
        value as f32
    }

    /// Upstream `Sampler.smoothstep(double edge0, double edge1, double x)`
    /// (stackoverflow.com/a/50815919/7448536). Package-private in upstream;
    /// public here.
    pub fn smoothstep(&self, edge0: f64, edge1: f64, x: f64) -> f64 {
        // Scale, bias and saturate x to 0..1 range
        let x = mth_clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
        // Evaluate polynomial
        x * x * (3.0 - 2.0 * x)
    }
}
