//! The joml matrix seam MathUtil uses (upstream Matrix4d/Vector4d): the same
//! 4x4 transform semantics over the port's host types.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

/// Upstream `org.joml.Matrix4d` read surface.
#[derive(Clone, Copy, Debug)]
pub struct Mat4(pub [[f32; 4]; 4]);

impl Mat4 {
    /// Upstream `matrix.transform(Vector4d)`: row-vector transform
    /// (v * M) as joml implements it.
    pub fn transform(&self, x: f32, y: f32, z: f32, w: f32) -> (f32, f32, f32, f32) {
        let mut out = [0.0f32; 4];
        let v = [x, y, z, w];
        for (r, o) in out.iter_mut().enumerate() {
            *o = self.0[r][0] * v[0]
                + self.0[r][1] * v[1]
                + self.0[r][2] * v[2]
                + self.0[r][3] * v[3];
        }
        (out[0], out[1], out[2], out[3])
    }
}

/// Upstream `org.joml.Vector4f` (float math), the fields isReverseZ reads.
#[derive(Clone, Copy, Debug)]
pub struct Vec4f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vec4f {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Vec4f {
        Vec4f { x, y, z, w }
    }

    /// Upstream `Vector4f.mul(Matrix4f)`: column-major `M * v`, joml semantics.
    pub fn mul(&self, m: &Mat4f) -> Vec4f {
        let v = [self.x, self.y, self.z, self.w];
        let mut out = [0.0f32; 4];
        for (r, o) in out.iter_mut().enumerate() {
            *o = m.0[r] * v[0] + m.0[4 + r] * v[1] + m.0[8 + r] * v[2] + m.0[12 + r] * v[3];
        }
        Vec4f { x: out[0], y: out[1], z: out[2], w: out[3] }
    }
}

/// Upstream `org.joml.Matrix4f` over the flat column-major storage joml's
/// `get(float[])` / `Matrix4f(float[])` use.
#[derive(Clone, Copy, Debug)]
pub struct Mat4f(pub [f32; 16]);

impl Mat4f {
    /// Upstream `Matrix4f(Vector4f col0, col1, col2, col3)`.
    pub fn from_columns(c0: Vec4f, c1: Vec4f, c2: Vec4f, c3: Vec4f) -> Mat4f {
        let mut m = [0.0f32; 16];
        for (i, c) in [c0, c1, c2, c3].iter().enumerate() {
            m[i * 4] = c.x;
            m[i * 4 + 1] = c.y;
            m[i * 4 + 2] = c.z;
            m[i * 4 + 3] = c.w;
        }
        Mat4f(m)
    }

    /// Upstream `get(float[])` (column-major 16 floats).
    pub fn get(&self, arr: &mut [f32; 16]) {
        *arr = self.0;
    }
}

impl Mat4f {
    /// Upstream `Matrix4f` identity.
    pub fn identity() -> Mat4f {
        Mat4f([
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ])
    }

    /// Upstream `mXY(float)` setters (row x, column y, column-major storage).
    pub fn set_m03(&mut self, v: f32) {
        self.0[12] = v;
    }
    pub fn set_m13(&mut self, v: f32) {
        self.0[13] = v;
    }
    pub fn set_m23(&mut self, v: f32) {
        self.0[14] = v;
    }
    pub fn set_m33(&mut self, v: f32) {
        self.0[15] = v;
    }

    /// Upstream `translate(float x, float y, float z)` (post-multiplication).
    pub fn translate(&mut self, x: f32, y: f32, z: f32) {
        // new column 3 = col0*x + col1*y + col2*z + col3
        let m = self.0;
        for r in 0..4 {
            let i = r;
            let _ = i;
        }
        for row in 0..4 {
            self.0[12 + row] = m[row] * x + m[4 + row] * y + m[8 + row] * z + m[12 + row];
        }
    }
}
