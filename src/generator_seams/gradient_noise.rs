//! Seams for the vanilla noise classes the Sampler composes:
//! `net.minecraft.world.level.levelgen.synth.GradientNoise` (the shared
//! permutation table and offsets), `synth.SimplexNoise` (2D and 3D simplex
//! fields) and `synth.NoiseStack` (frequency/amplitude layering). Translated
//! 1:1 from the vanilla 26.3 sources. Vanilla's `NoiseStack` also carries the
//! `Interval` range plumbing and the density-function API
//! (`addToVolume`, 3D sampling over `DensityBuffer`); the generator only
//! consumes the layer stack and the 2D `get`, so only those are ported.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use super::minecraft_worldgen::WorldgenRandom;

/// Upstream `GradientNoise.GRADIENT`.
const GRADIENT: [(i32, i32, i32); 16] = [
    (1, 1, 0),
    (-1, 1, 0),
    (1, -1, 0),
    (-1, -1, 0),
    (1, 0, 1),
    (-1, 0, 1),
    (1, 0, -1),
    (-1, 0, -1),
    (0, 1, 1),
    (0, -1, 1),
    (0, 1, -1),
    (0, -1, -1),
    (1, 1, 0),
    (0, -1, 1),
    (-1, 1, 0),
    (0, -1, -1),
];

/// Upstream `GradientNoise` (abstract in vanilla; concrete here).
pub struct GradientNoise {
    perms: [u8; 256],
    pub offset_x: f64,
    pub offset_y: f64,
    pub offset_z: f64,
}

impl GradientNoise {
    /// Upstream `GradientNoise(RandomSource random)`: noise offset scale 256.
    pub fn new(random: &mut WorldgenRandom) -> Self {
        Self::with_noise_offset_scale(random, 256.0)
    }

    /// Upstream `GradientNoise(RandomSource random, double noiseOffsetScale)`.
    pub fn with_noise_offset_scale(random: &mut WorldgenRandom, noise_offset_scale: f64) -> Self {
        let offset_x = random.next_double() * noise_offset_scale;
        let offset_y = random.next_double() * noise_offset_scale;
        let offset_z = random.next_double() * noise_offset_scale;
        let mut perms = [0u8; 256];
        for (i, slot) in perms.iter_mut().enumerate() {
            *slot = i as u8;
        }
        for i in 0..256 {
            let offset = random.next_int_bound((256 - i) as i32) as usize;
            perms.swap(i, offset + i);
        }
        GradientNoise { perms, offset_x, offset_y, offset_z }
    }

    /// Upstream `permute(int x)` (`perms[x & 0xFF] & 0xFF`).
    pub fn permute(&self, x: i32) -> i32 {
        self.perms[(x & 0xFF) as usize] as i32
    }
}

/// Upstream `SimplexNoise`.
pub struct SimplexNoise {
    base: GradientNoise,
}

/// Upstream `SimplexNoise.RANGE` / `STANDARD_DEVIATION` are interval/stat
/// metadata the generator does not read; see the module note above.

impl SimplexNoise {
    /// Upstream `SimplexNoise(RandomSource random)`.
    pub fn new(random: &mut WorldgenRandom) -> Self {
        Self::with_offset_flag(random, false)
    }

    /// Upstream `SimplexNoise(RandomSource random, boolean discardNoiseOffset)`
    /// (`discardNoiseOffset ? 0.0 : 256.0`).
    pub fn with_offset_flag(random: &mut WorldgenRandom, discard_noise_offset: bool) -> Self {
        SimplexNoise {
            base: GradientNoise::with_noise_offset_scale(
                random,
                if discard_noise_offset { 0.0 } else { 256.0 },
            ),
        }
    }

    fn corner_noise_3d(index: usize, x: f64, y: f64, z: f64, base: f64) -> f64 {
        let mut t0 = base - x * x - y * y - z * z;
        if t0 < 0.0 {
            0.0
        } else {
            t0 *= t0;
            t0 * t0 * gradient_dot(GRADIENT[index], x, y, z)
        }
    }

    /// Upstream `SimplexNoise.get(double xin, double yin)`.
    pub fn get(&self, xin: f64, yin: f64) -> f32 {
        let xin = xin + self.base.offset_x;
        let yin = yin + self.base.offset_y;
        let f2 = 0.5 * (SQRT_3 - 1.0);
        let g2 = (3.0 - SQRT_3) / 6.0;
        let s = (xin + yin) * f2;
        let i = xin.floor_saturating();
        let j = (yin + s).floor_saturating();
        let t = (i + j) as f64 * g2;
        let x0 = xin - ((i as f64) - t);
        let y0 = yin - ((j as f64) - t);
        let (i1, j1) = if x0 > y0 { (1, 0) } else { (0, 1) };
        let x1 = x0 - i1 as f64 + g2;
        let y1 = y0 - j1 as f64 + g2;
        let x2 = x0 - 1.0 + 2.0 * g2;
        let y2 = y0 - 1.0 + 2.0 * g2;
        let ii = i & 0xFF;
        let jj = j & 0xFF;
        let gi0 = (self.base.permute(ii + self.base.permute(jj)) % 12) as usize;
        let gi1 = (self
            .base
            .permute(ii + i1 + self.base.permute(jj + j1))
            % 12) as usize;
        let gi2 = (self
            .base
            .permute(ii + 1 + self.base.permute(jj + 1))
            % 12) as usize;
        let n0 = Self::corner_noise_3d(gi0, x0, y0, 0.0, 0.5);
        let n1 = Self::corner_noise_3d(gi1, x1, y1, 0.0, 0.5);
        let n2 = Self::corner_noise_3d(gi2, x2, y2, 0.0, 0.5);
        (70.0 * (n0 + n1 + n2)) as f32
    }

    /// Upstream `SimplexNoise.get(double xin, double yin, double zin)`.
    pub fn get_3d(&self, xin: f64, yin: f64, zin: f64) -> f32 {
        let xin = xin + self.base.offset_x;
        let yin = yin + self.base.offset_y;
        let zin = zin + self.base.offset_z;
        let s = (xin + yin + zin) * 0.3333333333333333;
        let i = (xin + s).floor_saturating();
        let j = (yin + s).floor_saturating();
        let k = (zin + s).floor_saturating();
        let t = (i + j + k) as f64 * 0.16666666666666666;
        let x0 = xin - ((i as f64) - t);
        let y0 = yin - ((j as f64) - t);
        let z0 = zin - ((k as f64) - t);
        let (i1, j1, k1, i2, j2, k2) = if x0 >= y0 {
            if y0 >= z0 {
                (1, 0, 0, 1, 1, 0)
            } else if x0 >= z0 {
                (1, 0, 0, 1, 0, 1)
            } else {
                (0, 0, 1, 1, 0, 1)
            }
        } else if y0 < z0 {
            (0, 0, 1, 0, 1, 1)
        } else if x0 < z0 {
            (0, 1, 0, 0, 1, 1)
        } else {
            (0, 1, 0, 1, 1, 0)
        };
        let x1 = x0 - i1 as f64 + 0.16666666666666666;
        let y1 = y0 - j1 as f64 + 0.16666666666666666;
        let z1 = z0 - k1 as f64 + 0.16666666666666666;
        let x2 = x0 - i2 as f64 + 0.3333333333333333;
        let y2 = y0 - j2 as f64 + 0.3333333333333333;
        let z2 = z0 - k2 as f64 + 0.3333333333333333;
        let x3 = x0 - 1.0 + 0.5;
        let y3 = y0 - 1.0 + 0.5;
        let z3 = z0 - 1.0 + 0.5;
        let ii = i & 0xFF;
        let jj = j & 0xFF;
        let kk = k & 0xFF;
        let gi0 = (self.base.permute(ii + self.base.permute(jj + self.base.permute(kk))) % 12) as usize;
        let gi1 = (self
            .base
            .permute(ii + i1 + self.base.permute(jj + j1 + self.base.permute(kk + k1)))
            % 12) as usize;
        let gi2 = (self
            .base
            .permute(ii + i2 + self.base.permute(jj + j2 + self.base.permute(kk + k2)))
            % 12) as usize;
        let gi3 = (self
            .base
            .permute(ii + 1 + self.base.permute(jj + 1 + self.base.permute(kk + 1)))
            % 12) as usize;
        let n0 = Self::corner_noise_3d(gi0, x0, y0, z0, 0.6);
        let n1 = Self::corner_noise_3d(gi1, x1, y1, z1, 0.6);
        let n2 = Self::corner_noise_3d(gi2, x2, y2, z2, 0.6);
        let n3 = Self::corner_noise_3d(gi3, x3, y3, z3, 0.6);
        (32.0 * (n0 + n1 + n2 + n3)) as f32
    }
}

/// Vanilla `Mth.floor(double)` is `(int) Math.floor(v)`.
trait FloorSaturating {
    fn floor_saturating(self) -> i32;
}

impl FloorSaturating for f64 {
    fn floor_saturating(self) -> i32 {
        self.floor() as i32
    }
}

/// Upstream `SimplexNoise.SQRT_3`.
const SQRT_3: f64 = 1.7320508075688772;

fn gradient_dot(g: (i32, i32, i32), x: f64, y: f64, z: f64) -> f64 {
    (g.0 as f64) * x + (g.1 as f64) * y + (g.2 as f64) * z
}

/// Upstream `NoiseStack`: frequency/amplitude layers over 2D gradient noise.
pub struct NoiseStack {
    layers: Vec<Layer>,
}

struct Layer {
    noise: SimplexNoise,
    frequency: f64,
    amplitude: f32,
}

impl NoiseStack {
    pub fn builder() -> NoiseStackBuilder {
        NoiseStackBuilder(Vec::new())
    }

    /// Upstream `NoiseStack.get(double x, double y)`.
    pub fn get(&self, x: f64, y: f64) -> f32 {
        let mut value = 0.0f32;
        for layer in &self.layers {
            let frequency = layer.frequency;
            value += layer.amplitude * layer.noise.get(x * frequency, y * frequency);
        }
        value
    }

    /// Upstream `NoiseStack.get(double x, double y, double z)` (3D over the
    /// same layers).
    pub fn get_3d(&self, x: f64, y: f64, z: f64) -> f32 {
        let mut value = 0.0f32;
        for layer in &self.layers {
            let frequency = layer.frequency;
            value += layer
                .amplitude
                * layer.noise.get_3d(x * frequency, y * frequency, z * frequency);
        }
        value
    }
}

/// Upstream `NoiseStack.Builder` (no `addStack`, which flattens nested
/// stacks; add it when a caller needs it).
pub struct NoiseStackBuilder(Vec<Layer>);

impl NoiseStackBuilder {
    pub fn add(&mut self, noise: SimplexNoise, frequency: f64, amplitude: f32) -> &mut Self {
        self.0.push(Layer { noise, frequency, amplitude });
        self
    }

    pub fn build(self) -> NoiseStack {
        NoiseStack { layers: self.0 }
    }
}
