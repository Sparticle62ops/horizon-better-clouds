//! Upstream seam: `net.minecraft.world.phys.AABB` (vanilla, Mojang
//! mappings), the exact subset `ChunkedGenerator` and the render path use:
//! the 6-arg constructor (vanilla sorts each axis pair), `minmax`, `move`
//! and `inflate`.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min_x: f64,
    pub min_y: f64,
    pub min_z: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub max_z: f64,
}

impl Aabb {
    /// Upstream `new AABB(double x1, double y1, double z1, double x2, double
    /// y2, double z2)`; vanilla sorts each axis pair.
    pub fn new(x1: f64, y1: f64, z1: f64, x2: f64, y2: f64, z2: f64) -> Self {
        let (min_x, max_x) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
        let (min_y, max_y) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
        let (min_z, max_z) = if z1 < z2 { (z1, z2) } else { (z2, z1) };
        Aabb { min_x, min_y, min_z, max_x, max_y, max_z }
    }

    /// Upstream `AABB.minmax(AABB other)`: the union box.
    pub fn minmax(&self, other: &Aabb) -> Aabb {
        Aabb::new(
            self.min_x.min(other.min_x),
            self.min_y.min(other.min_y),
            self.min_z.min(other.min_z),
            self.max_x.max(other.max_x),
            self.max_y.max(other.max_y),
            self.max_z.max(other.max_z),
        )
    }

    /// Upstream `AABB.move(double x, double y, double z)`.
    pub fn move_(&self, x: f64, y: f64, z: f64) -> Aabb {
        Aabb::new(
            self.min_x + x,
            self.min_y + y,
            self.min_z + z,
            self.max_x + x,
            self.max_y + y,
            self.max_z + z,
        )
    }

    /// Upstream `AABB.inflate(double x, double y, double z)`.
    pub fn inflate(&self, x: f64, y: f64, z: f64) -> Aabb {
        Aabb::new(
            self.min_x - x,
            self.min_y - y,
            self.min_z - z,
            self.max_x + x,
            self.max_y + y,
            self.max_z + z,
        )
    }
}
