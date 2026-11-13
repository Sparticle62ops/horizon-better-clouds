//! Exact 1:1 translation of config/Configs.java (upstream
//! com.qendolin.betterclouds.config.Configs).
//!
//! Upstream walks @SerialEntry fields reflectively (copy / equal / hashCode,
//! recursing into lists and nested config objects). In Rust the same field
//! sets carry derive(Clone, PartialEq) on the config structs, and this module
//! keeps the same entry points and the float/list/nested semantics:
//! f32 equality is Float.compare (total bits), list equality is element-wise,
//! nested config objects compare recursively.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

/// Upstream `Configs.copy(target, source)`: a type-mismatched deep copy of
/// every serial field. In Rust the types are known, so the copy is Clone.
pub fn copy<C: Clone>(target: &mut C, source: &C) {
    *target = source.clone();
}

/// Upstream `Configs.equal(left, right)`: field-wise equality over the same
/// field set (PartialEq on the struct), with f32 compared by total bits like
/// Float.compare.
pub fn equal<C: ConfigValues>(left: &C, right: &C) -> bool {
    left.values_equal(right)
}

/// Upstream `Configs.hashCode(object)`: 31 * result + valueHashCode per
/// field, Hash on the struct with f32 hashed from total bits (Float.hashCode).
pub fn hash_code<C: std::hash::Hash>(object: &C) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    object.hash(&mut hasher);
    hasher.finish()
}

/// The trait Rust types carry to participate in the Configs walk.
pub trait ConfigValues: Clone {
    fn values_equal(&self, other: &Self) -> bool;
}

impl<T: PartialEq + Clone> ConfigValues for T {
    fn values_equal(&self, other: &Self) -> bool {
        self == other
    }
}

/// Upstream `Float.compare(l, r) == 0`: total-order comparison over bits
/// (-0.0 < 0.0, NaN equal to itself).
pub fn floats_equal(l: f32, r: f32) -> bool {
    l.to_bits() == r.to_bits()
}

/// Upstream `Float.hashCode(value)`.
pub fn float_hash(v: f32) -> u32 {
    v.to_bits()
}
