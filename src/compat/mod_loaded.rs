//! Upstream `compat/ModLoaded.java`.
//!
//! Upstream resolves the constants at class-init through
//! `platform.ModLoader.isModLoaded(...)`; the port holds them as constants
//! supplied by the platform seam until the engine-integration stage wires
//! the real mod loader.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

/// Upstream `platform.ModLoader.isModLoaded(String)`.
/// Upstream `ModLoader.isClientEnvironment()`.
pub fn is_client_environment() -> bool {
    true
}

pub const fn is_mod_loaded(_id: &str) -> bool {
    false
}

/// These constants may be used by mixin plugins and are here to avoid
/// loading more classes than needed.
pub struct ModLoaded;

impl ModLoaded {
    pub const DISTANT_HORIZONS: bool = is_mod_loaded("distanthorizons");
    pub const IRIS: bool = is_mod_loaded("iris");
    pub const HEAD_IN_THE_CLOUDS: bool = is_mod_loaded("head_in_the_clouds");
    pub const SERENE_SEASONS: bool = is_mod_loaded("sereneseasons");
    pub const VOXY: bool = false;
}
