//! Upstream `compat/MiddleEarthCompat.java`: carries the custom-dimension key the cloud
//! logic tests. Horizon keys dimensions by (namespace, path); the engine seam
//! resolves the registry entry.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

/// Upstream `net.minecraft.core.registries.Registries` /
/// `net.minecraft.resources.ResourceKey` / `Identifier` surface.
pub struct ResourceKey {
    /// Upstream `Registries.DIMENSION_TYPE`.
    pub registry: &'static str,
    pub namespace: &'static str,
    pub path: &'static str,
}

/// Upstream `DIMENSION_KEY = ResourceKey.create(Registries.DIMENSION_TYPE,
/// Identifier.fromNamespaceAndPath("me", "middle_earth_type"))`.
pub const DIMENSION_KEY: ResourceKey = ResourceKey {
    registry: "dimension_type",
    namespace: "me",
    path: "middle_earth_type",
};
